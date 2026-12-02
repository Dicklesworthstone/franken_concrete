#!/usr/bin/env python3
"""RFC 3161 witnesses for the pre-ledger tape (plan §10.7 ADR-FCST-01, GATE-ANCHOR-01; owner ruling OPEN-FCST-1).

`stamp` sends each registration's SHA-256 (the digest preledger.py writes) to a timestamp authority (TSA) as the
message imprint. Nothing else leaves the machine. The signed token is checked at once and appended, with its request
nonce, to `<tape stem>.witness.jsonl` beside the tape. The tape's own bytes are never rewritten.

`verify` needs only the standard library. It parses each token's DER and requires five things:
- the TSTInfo carries the registration's digest and the request nonce;
- the CMS signed attributes bind the TSTInfo (contentType, messageDigest);
- the RSA PKCS #1 v1.5 signature verifies under the signer certificate;
- the signer certificate is a timestamping certificate whose chain ends at the pinned root for that TSA (ANCHORS);
- every certificate on the path is valid at genTime.
Each record stores t_hi = genTime + accuracy. RFC 3161 states genTime to whole seconds or finer, and a TSA may
truncate it (DigiCert does), so the token was made before t_hi + 1 s. A registration is witnessed when
recorded_at < t_hi + 1 s <= information_cutoff. A witness is necessary for a registration to count, not sufficient: the
skill count stays 0 until a size receipt is sealed with the registration (GATE-FCST-SIZE-01; IR-28 G09).
"""

import argparse
import base64
import datetime as dt
import fcntl
import functools
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import secrets
import sys
import tempfile
import urllib.request

HERE = Path(__file__).resolve().parent
SCHEMA = "preledger-witness/1"
GEN_RESOLUTION = dt.timedelta(seconds=1)  # the coarsest genTime RFC 3161 allows; the token predates t_hi + this
UA = "Mozilla/5.0 (compatible; preledger-witness/0.1)"

# name: (endpoint, pinned root file under tools/week1/tsa/, SHA-256 of the root's DER)
TSAS = {
    # Pinned on 2026-12-01: the copy from cacerts.digicert.com equals macOS's system root store copy.
    "digicert": ("http://timestamp.digicert.com", "digicert-trusted-root-g4.pem",
                 "552f7bdcf1a7af9e6ce672017f4f12abf77240c78e761ac203d1d9d20ac89988"),
    # Not used: FreeTSA's 2026 signer key is ECDSA P-384, which this RSA-only verifier does not check.
}

SHA256, SHA384, SHA512 = "2.16.840.1.101.3.4.2.1", "2.16.840.1.101.3.4.2.2", "2.16.840.1.101.3.4.2.3"
HASHES = {SHA256: "sha256", SHA384: "sha384", SHA512: "sha512"}
RSA = "1.2.840.113549.1.1.1"
RSA_WITH = {"1.2.840.113549.1.1.11": "sha256", "1.2.840.113549.1.1.12": "sha384", "1.2.840.113549.1.1.13": "sha512"}
SIGNED_DATA, TSTINFO = "1.2.840.113549.1.7.2", "1.2.840.113549.1.9.16.1.4"
CONTENT_TYPE, MESSAGE_DIGEST = "1.2.840.113549.1.9.3", "1.2.840.113549.1.9.4"
EKU, SKI, BASIC_CONSTRAINTS, TIMESTAMPING = "2.5.29.37", "2.5.29.14", "2.5.29.19", "1.3.6.1.5.5.7.3.8"
DIGEST_INFO = {  # DER prefix of DigestInfo for PKCS #1 v1.5 (RFC 8017 §9.2 note 1)
    "sha256": bytes.fromhex("3031300d060960864801650304020105000420"),
    "sha384": bytes.fromhex("3041300d060960864801650304020205000430"),
    "sha512": bytes.fromhex("3051300d060960864801650304020305000440"),
}


class WitnessError(ValueError):
    """A token, record or witness file that does not verify."""


# --- DER -------------------------------------------------------------------------------------------------------


def _tlv(b, i):
    if i + 2 > len(b):
        raise WitnessError("truncated DER")
    tag, n = b[i], b[i + 1]
    i += 2
    if tag & 0x1F == 0x1F:
        raise WitnessError("high-tag-number DER")
    if n & 0x80:
        k = n & 0x7F
        if not 1 <= k <= 4 or i + k > len(b):
            raise WitnessError("bad DER length")
        n = int.from_bytes(b[i:i + k], "big")
        i += k
    if i + n > len(b):
        raise WitnessError("truncated DER")
    return tag, i, i + n


def items(b):
    """The elements of a DER body as (tag, value, full encoding)."""
    out, i = [], 0
    while i < len(b):
        tag, s, e = _tlv(b, i)
        out.append((tag, b[s:e], b[i:e]))
        i = e
    return out


def one(b):
    """The single element encoded by b, with nothing after it."""
    tag, s, e = _tlv(b, 0)
    if e != len(b):
        raise WitnessError("trailing bytes after a DER element")
    return tag, b[s:e], b


def expect(node, tag, what):
    if node[0] != tag:
        raise WitnessError(f"{what}: DER tag {node[0]:#04x}, expected {tag:#04x}")
    return node[1]


def oid(v):
    if not v or v[-1] & 0x80:
        raise WitnessError("bad OID")
    subs, n = [], 0
    for c in v:
        n = (n << 7) | (c & 0x7F)
        if not c & 0x80:
            subs.append(n)
            n = 0
    first = min(subs[0] // 40, 2)
    return ".".join(map(str, [first, subs[0] - 40 * first] + subs[1:]))


def enc(tag, v):
    n = len(v)
    if n < 0x80:
        return bytes([tag, n]) + v
    size = n.to_bytes((n.bit_length() + 7) // 8, "big")
    return bytes([tag, 0x80 | len(size)]) + size + v


def enc_int(x):
    return enc(0x02, x.to_bytes(x.bit_length() // 8 + 1, "big"))


def enc_oid(dotted):
    a = [int(x) for x in dotted.split(".")]
    out = bytearray()
    for x in [a[0] * 40 + a[1]] + a[2:]:
        chunk = [x & 0x7F]
        x >>= 7
        while x:
            chunk.append(0x80 | (x & 0x7F))
            x >>= 7
        out += bytes(reversed(chunk))
    return enc(0x06, bytes(out))


def der_int(node, what):
    return int.from_bytes(expect(node, 0x02, what), "big", signed=True)


def der_time(node):
    tag, v = node[0], node[1].decode("ascii", "replace")
    if tag == 0x17:
        m = re.fullmatch(r"(\d\d)(\d\d)(\d\d)(\d\d)(\d\d)(\d\d)Z", v)
        if m:
            yy = int(m[1])
            return dt.datetime(1900 + yy if yy >= 50 else 2000 + yy, *map(int, m.groups()[1:]), tzinfo=dt.timezone.utc)
    elif tag == 0x18:
        m = re.fullmatch(r"(\d{4})(\d\d)(\d\d)(\d\d)(\d\d)(\d\d)(?:\.(\d{1,6}))?Z", v)
        if m:
            *parts, frac = m.groups()
            return dt.datetime(*map(int, parts), int((frac or "").ljust(6, "0")), tzinfo=dt.timezone.utc)
    raise WitnessError(f"unsupported DER time {v!r}")


def alg_oid(node, what):
    return oid(expect(items(expect(node, 0x30, what))[0], 0x06, what))


# --- certificates and signatures -------------------------------------------------------------------------------


class Cert:
    """The parts of an X.509 certificate that chain verification reads."""

    def __init__(self, der):
        self.der = der
        tbs, alg, sig = items(expect(one(der), 0x30, "certificate"))
        self.tbs = tbs[2]
        self.sig_hash = RSA_WITH.get(alg_oid(alg, "certificate signatureAlgorithm"))
        bits = expect(sig, 0x03, "certificate signature")
        if not bits or bits[0] != 0:
            raise WitnessError("certificate signature has unused bits")
        self.sig = bits[1:]
        t = items(expect(tbs, 0x30, "tbsCertificate"))
        k = 1 if t[0][0] == 0xA0 else 0
        self.serial = der_int(t[k], "serialNumber")
        self.issuer, self.subject = t[k + 2][2], t[k + 4][2]
        validity = items(expect(t[k + 3], 0x30, "validity"))
        self.not_before, self.not_after = der_time(validity[0]), der_time(validity[1])
        spki = items(expect(t[k + 5], 0x30, "subjectPublicKeyInfo"))
        if alg_oid(spki[0], "subjectPublicKeyInfo") != RSA:
            raise WitnessError("only RSA keys are supported")
        key = expect(spki[1], 0x03, "subjectPublicKey")
        if not key or key[0] != 0:
            raise WitnessError("public key has unused bits")
        n, e = items(expect(one(key[1:]), 0x30, "RSAPublicKey"))
        self.n, self.e = der_int(n, "modulus"), der_int(e, "exponent")
        self.eku, self.ski, self.ca = (), None, False
        for node in t[k + 6:]:
            if node[0] != 0xA3:
                continue
            for ext in items(expect(one(node[1]), 0x30, "extensions")):
                parts = items(ext[1])
                name, value = oid(expect(parts[0], 0x06, "extnID")), expect(parts[-1], 0x04, "extnValue")
                if name == EKU:
                    purposes = items(expect(one(value), 0x30, "EKU"))
                    self.eku = tuple(oid(expect(x, 0x06, "KeyPurposeId")) for x in purposes)
                elif name == SKI:
                    self.ski = expect(one(value), 0x04, "subjectKeyIdentifier")
                elif name == BASIC_CONSTRAINTS:
                    fields = items(expect(one(value), 0x30, "basicConstraints"))
                    self.ca = bool(fields) and fields[0][0] == 0x01 and fields[0][1] == b"\xff"

    def verifies(self, signature, hash_name, message):
        """RSA PKCS #1 v1.5 verification of `message` hashed with `hash_name`."""
        k = (self.n.bit_length() + 7) // 8
        if hash_name not in DIGEST_INFO or len(signature) != k:
            return False
        m = pow(int.from_bytes(signature, "big"), self.e, self.n).to_bytes(k, "big")
        t = DIGEST_INFO[hash_name] + hashlib.new(hash_name, message).digest()
        return m == b"\x00\x01" + b"\xff" * (k - len(t) - 3) + b"\x00" + t


def pem_der(text):
    body = re.search(r"-----BEGIN CERTIFICATE-----(.+?)-----END CERTIFICATE-----", text, re.S)
    if not body:
        raise WitnessError("no PEM certificate")
    return base64.b64decode("".join(body[1].split()), validate=True)


@functools.lru_cache(maxsize=None)
def anchor(tsa, directory=HERE / "tsa"):
    """The pinned root for a TSA; a file that does not match its pin is refused."""
    if tsa not in TSAS:
        raise WitnessError(f"unknown TSA {tsa!r}")
    _, name, pin = TSAS[tsa]
    der = pem_der((Path(directory) / name).read_text(encoding="ascii"))
    if hashlib.sha256(der).hexdigest() != pin:
        raise WitnessError(f"{name} does not match its pinned SHA-256")
    return Cert(der)


# --- tokens ----------------------------------------------------------------------------------------------------


def request(digest, nonce):
    """A DER TimeStampReq (RFC 3161 §2.4.1) for a SHA-256 digest, asking for the TSA certificate."""
    if len(digest) != 32:
        raise WitnessError("expected a 32-byte SHA-256 digest")
    imprint = enc(0x30, enc(0x30, enc_oid(SHA256) + b"\x05\x00") + enc(0x04, digest))
    return enc(0x30, enc_int(1) + imprint + enc_int(nonce) + b"\x01\x01\xff")


def token_from_response(resp):
    """The TimeStampToken in a granted TimeStampResp (RFC 3161 §2.4.2)."""
    parts = items(expect(one(resp), 0x30, "TimeStampResp"))
    status = der_int(items(expect(parts[0], 0x30, "PKIStatusInfo"))[0], "PKIStatus")
    if status not in (0, 1) or len(parts) != 2:
        raise WitnessError(f"TSA did not grant the request (PKIStatus {status})")
    return parts[1][2]


def check_token(token, digest, nonce, tsa, root=None):
    """Verify a TimeStampToken for `digest` and `nonce` against the pinned root for `tsa` (or `root`, a Cert, in
    tests); return its times. Revocation is not checked: the pinned root and the validity windows at genTime are the
    whole trust decision."""
    try:
        return _check_token(token, digest, nonce, tsa, root)
    except IndexError as err:
        raise WitnessError("malformed token: a DER structure has too few fields") from err


def _check_token(token, digest, nonce, tsa, root):
    info = items(expect(one(token), 0x30, "ContentInfo"))
    if oid(expect(info[0], 0x06, "contentType")) != SIGNED_DATA:
        raise WitnessError("token is not CMS SignedData")
    sd = items(expect(one(expect(info[1], 0xA0, "content")), 0x30, "SignedData"))
    eci = items(expect(sd[2], 0x30, "EncapsulatedContentInfo"))
    if oid(expect(eci[0], 0x06, "eContentType")) != TSTINFO:
        raise WitnessError("token does not encapsulate a TSTInfo")
    tst = expect(one(expect(eci[1], 0xA0, "eContent")), 0x04, "eContent")
    certs = []
    for node in sd[3:-1]:
        if node[0] == 0xA0:
            certs = [Cert(c[2]) for c in items(node[1]) if c[0] == 0x30]
        elif node[0] != 0xA1:
            raise WitnessError("unexpected SignedData field")
    signers = items(expect(sd[-1], 0x31, "signerInfos"))
    if len(signers) != 1:
        raise WitnessError("expected exactly one signer")
    si = items(expect(signers[0], 0x30, "SignerInfo"))
    hash_name = HASHES.get(alg_oid(si[2], "digestAlgorithm"))
    if hash_name is None or si[3][0] != 0xA0:
        raise WitnessError("unsupported digest algorithm or no signed attributes")
    attrs = {}
    for a in items(si[3][1]):
        parts = items(expect(a, 0x30, "Attribute"))
        attrs[oid(expect(parts[0], 0x06, "attrType"))] = items(expect(parts[1], 0x31, "attrValues"))
    if [oid(expect(v, 0x06, "contentType")) for v in attrs.get(CONTENT_TYPE, [])] != [TSTINFO]:
        raise WitnessError("signed contentType is not TSTInfo")
    digests = [expect(v, 0x04, "messageDigest") for v in attrs.get(MESSAGE_DIGEST, [])]
    if digests != [hashlib.new(hash_name, tst).digest()]:
        raise WitnessError("signed messageDigest does not match the TSTInfo")
    sig_alg = alg_oid(si[4], "signatureAlgorithm")
    sig_hash = hash_name if sig_alg == RSA else RSA_WITH.get(sig_alg)
    signature = expect(si[5], 0x04, "signature")
    sid = si[1]
    if sid[0] == 0x30:
        issuer, serial = items(sid[1])
        match = lambda c: c.issuer == issuer[2] and c.serial == der_int(serial, "serial")
    elif sid[0] == 0x80:
        match = lambda c: c.ski == sid[1]
    else:
        raise WitnessError("unsupported signer identifier")
    signer = next((c for c in certs if match(c)), None)
    signed_attrs = b"\x31" + si[3][2][1:]  # [0] IMPLICIT SET OF is signed as a SET OF (RFC 5652 §5.4)
    if signer is None or not signer.verifies(signature, sig_hash, signed_attrs):
        raise WitnessError("the token signature does not verify")
    if TIMESTAMPING not in signer.eku:
        raise WitnessError("the signer certificate is not a timestamping certificate")

    t = items(expect(one(tst), 0x30, "TSTInfo"))
    imprint = items(expect(t[2], 0x30, "messageImprint"))
    if alg_oid(imprint[0], "hashAlgorithm") != SHA256 or expect(imprint[1], 0x04, "hashedMessage") != digest:
        raise WitnessError("the token's message imprint is not this registration's SHA-256")
    gen, accuracy, token_nonce = der_time(t[4]), dt.timedelta(0), None
    for node in t[5:]:
        if node[0] == 0x30:
            for f in items(node[1]):
                unit = {0x02: 1_000_000, 0x80: 1_000, 0x81: 1}.get(f[0])
                if unit is None:
                    raise WitnessError("bad accuracy field")
                accuracy += dt.timedelta(microseconds=unit * int.from_bytes(f[1], "big"))
        elif node[0] == 0x02:
            token_nonce = der_int(node, "nonce")
    if token_nonce != nonce:
        raise WitnessError("the token's nonce is not the request's")

    root = anchor(tsa) if root is None else root
    path, cur = [signer], signer
    while cur.der != root.der:
        if len(path) > 5:
            raise WitnessError("certificate chain too long")
        # The pinned root is tried first: a token may also carry a cross-signed copy of it under an older root.
        issuers = (c for c in [root] + certs if c.subject == cur.issuer)
        nxt = next((c for c in issuers if c.verifies(cur.sig, cur.sig_hash, cur.tbs)), None)
        if nxt is None:
            raise WitnessError(f"the certificate chain does not reach the pinned {tsa} root")
        if nxt.der != root.der and not nxt.ca:
            # Without this, the holder of any end-entity certificate under the root could issue a TSA certificate.
            raise WitnessError("a certificate on the path is signed by a certificate that is not a CA")
        path.append(nxt)
        cur = nxt
    if any(not c.not_before <= gen <= c.not_after for c in path):
        raise WitnessError("a certificate on the path is not valid at genTime")
    return {"gen_time": stamp(gen), "t_hi": stamp(gen + accuracy), "serial": format(der_int(t[3], "serialNumber"), "x")}


# --- the witness file ------------------------------------------------------------------------------------------


def stamp(d):
    return d.astimezone(dt.timezone.utc).isoformat(timespec="microseconds").replace("+00:00", "Z")


# The script that reads and replays each lane's tape.
READERS = {"RL-CON-03": "preledger.py", "RL-CON-01": "mis_preledger.py", "RL-CON-02": "mis_preledger.py",
           "RL-CON-04": "c30_preledger.py", "RL-CON-07": "statcan_preledger.py", "RL-CON-08": "msha_preledger.py"}
SCHEMAS = {"FCST-DAY1-1": "day1_testspec.py"}  # tapes whose rows are not forecast registrations


def reader(lane, schema=None):
    """The module that replays a tape: by its rows' schema when SCHEMAS names it, otherwise by lane."""
    if schema in SCHEMAS:
        name = SCHEMAS[schema]
    elif lane in READERS:
        name = READERS[lane]
    else:
        raise WitnessError(f"no tape reader for lane {lane!r}")
    spec = importlib.util.spec_from_file_location(name.removesuffix(".py"), HERE / name)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def canonical(obj):
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), allow_nan=False).encode("ascii")


def witness_path(tape):
    return tape.with_name(tape.stem + ".witness.jsonl")


def read_records(path):
    """Canonical witness lines, each checked again from its token bytes."""
    records = []
    if not path.exists():
        return records
    with path.open("rb") as stream:
        for n, line in enumerate(stream, 1):
            try:
                r = json.loads(line)
                if not isinstance(r, dict) or canonical(r) + b"\n" != line or r.get("schema") != SCHEMA:
                    raise WitnessError("noncanonical line or unknown schema")
                token = base64.b64decode(r["token"], validate=True)
                times = check_token(token, bytes.fromhex(r["registration_sha256"]), int(r["nonce"]), r["tsa"])
                if {k: r[k] for k in times} != times:
                    raise WitnessError("recorded times differ from the token's")
                records.append(r)
            except (ValueError, KeyError, TypeError) as err:
                raise WitnessError(f"{path.name} line {n}: {err}") from err
    return records


def utc(s):
    return dt.datetime.fromisoformat(s.removesuffix("Z") + "+00:00")


def tape_rows(tape):
    """The tape's verified rows, replayed by the reader for the lane its first row names."""
    with tape.open("rb") as stream:
        first = stream.readline()
    if not first:
        return {}
    registration = json.loads(first)["registration"]
    module = reader(registration["lane"], registration.get("schema"))
    return module.read_tape(tape, functools.lru_cache(maxsize=16)(module.load_snapshot))


def status(tape, *, records=None, rows=None):
    """Per registration: ("Witnessed", t_hi) or ("Unwitnessed", None). A record for no registration on the tape, or
    one whose token bounds the registration before its own recorded_at, is an error."""
    rows = tape_rows(tape) if rows is None else rows
    by_sha = {row["sha256"]: row["registration"] for row in rows.values()}
    records = read_records(witness_path(tape)) if records is None else records
    out = {sha: ("Unwitnessed", None) for sha in by_sha}
    for r in records:
        sha = r["registration_sha256"]
        reg = by_sha.get(sha)
        if reg is None:
            raise WitnessError(f"witness for a registration not on the tape: {sha}")
        end = utc(r["t_hi"]) + GEN_RESOLUTION  # the token was made before this instant
        if end <= utc(reg["recorded_at"]):
            raise WitnessError(f"{sha}: witnessed at {r['t_hi']}, before its recorded_at")
        if end <= utc(reg["information_cutoff"]) and out[sha][0] != "Witnessed":
            out[sha] = ("Witnessed", r["t_hi"])
    return out


def append_records(path, new):
    """Atomically append records; the existing bytes are kept as the file's prefix."""
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.with_name(path.name + ".lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        old = path.read_bytes() if path.exists() else b""
        tmp = None
        try:
            with tempfile.NamedTemporaryFile(dir=path.parent, prefix=".witness-", delete=False) as stream:
                tmp = Path(stream.name)
                stream.write(old + b"".join(canonical(r) + b"\n" for r in new))
                stream.flush()
                os.fsync(stream.fileno())
            os.replace(tmp, path)
            directory = os.open(path.parent, os.O_RDONLY | os.O_DIRECTORY)
            try:
                os.fsync(directory)
            finally:
                os.close(directory)
        finally:
            if tmp is not None:
                tmp.unlink(missing_ok=True)


def post(url, body):
    req = urllib.request.Request(url, data=body, headers={
        "Content-Type": "application/timestamp-query", "Accept": "application/timestamp-reply", "User-Agent": UA})
    with urllib.request.urlopen(req, timeout=30) as resp:
        return resp.read()


def stamp_tape(tape, tsa, *, send=post, clock=lambda: dt.datetime.now(dt.timezone.utc)):
    """Request a token from `tsa` for every registration on the tape that has no token from it yet."""
    if tsa not in TSAS:
        raise WitnessError(f"unknown TSA {tsa!r}")
    path = witness_path(tape)
    rows = tape_rows(tape)
    have = {(r["registration_sha256"], r["tsa"]) for r in read_records(path)}
    new = []
    for row in rows.values():
        sha = row["sha256"]
        if (sha, tsa) in have:
            continue
        nonce = secrets.randbits(63)
        requested = clock()
        token = token_from_response(send(TSAS[tsa][0], request(bytes.fromhex(sha), nonce)))
        times = check_token(token, bytes.fromhex(sha), nonce, tsa)
        new.append({"schema": SCHEMA, "registration_sha256": sha, "tsa": tsa, "tsa_url": TSAS[tsa][0],
                    "nonce": str(nonce), "requested_at": stamp(requested), "token": base64.b64encode(token).decode(),
                    **times})
    if new:
        append_records(path, new)
    return len(new)


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = parser.add_subparsers(dest="cmd", required=True)
    s = sub.add_parser("stamp", help="witness every registration that has no token from this TSA")
    s.add_argument("--tsa", required=True, choices=sorted(TSAS))
    s.add_argument("tape", type=Path)
    v = sub.add_parser("verify", help="verify every token and report witnessed registrations")
    v.add_argument("tape", type=Path)
    args = parser.parse_args()
    if not args.tape.is_file():
        raise WitnessError(f"{args.tape} is not a tape file")
    if args.cmd == "stamp":
        print(json.dumps({"added_witnesses": stamp_tape(args.tape, args.tsa)}))
    else:
        rows = tape_rows(args.tape)
        tokens = read_records(witness_path(args.tape))
        result = status(args.tape, rows=rows, records=tokens)
        witnessed = sum(1 for s, _ in result.values() if s == "Witnessed")
        # Day-1 rows carry a receipt only for a tested lane's record; a covariate lane and an amendment have none.
        bound = sum(row["registration"].get("size_receipt") is not None for row in rows.values())
        print(json.dumps({"registrations": len(result), "witnessed_before_cutoff": witnessed, "tokens": len(tokens),
                          "size_bound_registrations": bound, "skill_count": 0,
                          "skill_count_reason": "skill requires prospective resolution and a registered assessment"}))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, TypeError) as exc:
        sys.exit(f"witness: {exc}")
