"""Tests for the RFC 3161 witness of the pre-ledger tape. Run with python3 -I; no test touches the network.

Two sources of tokens:
- archive/forecasts/rl-con-03.witness.jsonl holds real DigiCert tokens (2026-12-01). They are the evidence for the
  12 registrations; the tests here check them and plant tampering into copies.
- TestPKI builds a root, an intermediate and a TSA certificate with seeded RSA keys, so chain rules (CA flag,
  timestamping EKU, validity at genTime, pinned root) are tested on both sides without a TSA's private key.
"""

import base64
import copy
import datetime as dt
import hashlib
import importlib.util
import json
from pathlib import Path
import random
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("witness", Path(__file__).with_name("witness.py"))
w = importlib.util.module_from_spec(spec)
spec.loader.exec_module(w)
TAPE = w.HERE.parents[1] / "archive/forecasts/rl-con-03.jsonl"


class CommittedTokenTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rows = w.tape_rows(TAPE)
        cls.records = w.read_records(w.witness_path(TAPE))
        cls.r = cls.records[0]
        cls.token = base64.b64decode(cls.r["token"])
        cls.digest = bytes.fromhex(cls.r["registration_sha256"])
        cls.nonce = int(cls.r["nonce"])

    def setUp(self):
        w.anchor.cache_clear()
        self.addCleanup(w.anchor.cache_clear)

    def check(self, token=None, digest=None, nonce=None):
        return w.check_token(self.token if token is None else token, digest or self.digest,
                             self.nonce if nonce is None else nonce, "digicert")

    def test_request_known_answer(self):
        want = "303c020101" "3031300d060960864801650304020105000420" + "00" * 32 + "020101" "0101ff"
        self.assertEqual(w.request(bytes(32), 1).hex(), want)

    def test_committed_tokens_witness_every_registration_before_its_cutoff(self):
        self.assertEqual(len(self.rows), 12)
        self.assertEqual(len(self.records), 12)
        result = w.status(TAPE)
        self.assertEqual(sorted(result), sorted(row["sha256"] for row in self.rows.values()))
        for row in self.rows.values():
            state, t_hi = result[row["sha256"]]
            self.assertEqual(state, "Witnessed")
            reg = row["registration"]
            end = w.utc(t_hi) + w.GEN_RESOLUTION
            self.assertTrue(w.utc(reg["recorded_at"]) < end <= w.utc(reg["information_cutoff"]))

    def test_the_other_lane_tapes_are_witnessed_before_their_cutoffs(self):
        for lane, n in (("rl-con-01", 76), ("rl-con-02", 118), ("rl-con-04", 14), ("rl-con-07-rmx", 6),
                        ("rl-con-08", 166), ("day1", 7)):  # day1: the Day-1 TestSpecs, replayed by their schema
            result = w.status(TAPE.with_name(f"{lane}.jsonl"))
            self.assertEqual(len(result), n)
            self.assertEqual({s for s, _ in result.values()}, {"Witnessed"})

    def test_token_bound_to_another_digest_or_nonce_is_refused(self):
        other = bytes.fromhex(self.records[1]["registration_sha256"])
        with self.assertRaisesRegex(w.WitnessError, "message imprint"):
            self.check(digest=other)
        with self.assertRaisesRegex(w.WitnessError, "nonce"):
            self.check(nonce=self.nonce + 1)

    def test_tampered_signature_and_content_are_refused(self):
        info = w.items(w.one(self.token)[1])
        sd = w.items(w.one(info[1][1])[1])
        si = w.items(w.items(sd[-1][1])[0][1])
        sig = si[5][1]
        flipped = self.token.replace(sig, sig[:-1] + bytes([sig[-1] ^ 1]))
        with self.assertRaisesRegex(w.WitnessError, "signature does not verify"):
            self.check(token=flipped)
        # A backdated genTime in the TSTInfo no longer matches the signed messageDigest.
        g = self.r["gen_time"]
        when = (g[:4] + g[5:7] + g[8:10] + g[11:13] + g[14:16] + g[17:19] + "Z").encode()
        self.assertEqual(self.token.count(when), 1)
        earlier = when[:-2] + bytes([when[-2] ^ 1]) + b"Z"
        with self.assertRaisesRegex(w.WitnessError, "messageDigest"):
            self.check(token=self.token.replace(when, earlier))
        with self.assertRaisesRegex(w.WitnessError, "truncated DER"):
            self.check(token=self.token[:-7])

    def test_every_byte_the_decision_reads_is_authenticated(self):
        # One flipped byte, at a stride, through the TSTInfo, the two certificates on the path, and the SignerInfo's
        # sid, signed attributes and signature: each is refused. Unsigned metadata the verifier does not read (the
        # SignedData and SignerInfo versions, digestAlgorithms, the unused cross-signed copy of the root) is excluded.
        sd = w.items(w.one(w.items(w.one(self.token)[1])[1][1])[1])
        root = w.anchor("digicert")
        certs = [c[2] for node in sd if node[0] == 0xA0 for c in w.items(node[1])]
        path = [c for c in certs if w.Cert(c).subject != root.subject]
        si = w.items(w.items(sd[-1][1])[0][1])
        flips = 0
        for span in [sd[2][2], *path, si[1][2], si[3][2], si[5][2]]:
            self.assertEqual(self.token.count(span), 1)
            start = self.token.index(span)
            for i in range(start, start + len(span), 61):
                bad = self.token[:i] + bytes([self.token[i] ^ 0x5A]) + self.token[i + 1:]
                with self.assertRaises(w.WitnessError, msg=f"byte {i} accepted"):
                    self.check(token=bad)
                flips += 1
        self.assertEqual(len(path), 2)
        self.assertGreater(flips, 60)

    def test_a_root_that_differs_from_its_pin_is_refused(self):
        url, name, _ = w.TSAS["digicert"]
        with patch.dict(w.TSAS, {"digicert": (url, name, "0" * 64)}):
            with self.assertRaisesRegex(w.WitnessError, "pinned SHA-256"):
                self.check()

    def test_a_witness_after_the_cutoff_leaves_the_registration_unwitnessed(self):
        # A backdated registration can only be witnessed after the fact, so it stays uncounted (GATE-ANCHOR-01).
        rows = copy.deepcopy(self.rows)
        for row in rows.values():
            row["registration"]["information_cutoff"] = self.r["t_hi"]
        result = w.status(TAPE, rows=rows, records=self.records)
        self.assertEqual({s for s, _ in result.values()}, {"Unwitnessed"})

    def test_a_whole_second_gen_time_bounds_the_token_by_the_end_of_that_second(self):
        # DigiCert truncates genTime to the second. In archive/forecasts/rl-con-07-rmx a token requested 0.25 s after
        # its registration was recorded states an earlier genTime, so the bound is t_hi + 1 s, on both sides.
        sha, t_hi = self.r["registration_sha256"], w.utc(self.r["t_hi"])
        end, tick = t_hi + dt.timedelta(seconds=1), dt.timedelta(microseconds=1)

        def state(recorded, cutoff):
            rows = copy.deepcopy(self.rows)
            reg = next(row["registration"] for row in rows.values() if row["sha256"] == sha)
            reg["recorded_at"], reg["information_cutoff"] = w.stamp(recorded), w.stamp(cutoff)
            return w.status(TAPE, rows=rows, records=[self.r])[sha][0]

        self.assertEqual(state(t_hi + dt.timedelta(milliseconds=262), end), "Witnessed")
        self.assertEqual(state(end - tick, end), "Witnessed")
        self.assertEqual(state(end - tick, end - tick), "Unwitnessed")
        with self.assertRaisesRegex(w.WitnessError, "before its recorded_at"):
            state(end, end + tick)

    def test_a_witness_before_recorded_at_or_for_an_unknown_registration_is_an_error(self):
        rows = copy.deepcopy(self.rows)
        for row in rows.values():
            row["registration"]["recorded_at"] = "2026-12-31T00:00:00.000000Z"
        with self.assertRaisesRegex(w.WitnessError, "before its recorded_at"):
            w.status(TAPE, rows=rows, records=self.records)
        stray = dict(self.r, registration_sha256="ab" * 32)
        with self.assertRaisesRegex(w.WitnessError, "not on the tape"):
            w.status(TAPE, rows=self.rows, records=self.records + [stray])

    def test_witness_file_lines_must_be_canonical_objects_that_match_their_tokens(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "t.witness.jsonl"
            for line, error in [
                (w.canonical(dict(self.r, t_hi="2026-11-30T00:00:00.000000Z")), "recorded times differ"),
                (json.dumps(self.r).encode(), "noncanonical"),
                (b"[]", "noncanonical"),
                (w.canonical(dict(self.r, schema="preledger-witness/0")), "unknown schema"),
            ]:
                path.write_bytes(line + b"\n")
                with self.assertRaisesRegex(w.WitnessError, error):
                    w.read_records(path)

    def test_the_cli_verifies_the_committed_witness_and_refuses_a_missing_tape(self):
        script = str(w.HERE / "witness.py")
        out = subprocess.run([sys.executable, "-I", script, "verify", str(TAPE)], capture_output=True, text=True)
        self.assertEqual(out.returncode, 0, out.stderr)
        self.assertEqual(json.loads(out.stdout)["witnessed_before_cutoff"], 12)
        missing = subprocess.run([sys.executable, "-I", script, "verify", str(TAPE.with_name("absent.jsonl"))],
                                 capture_output=True, text=True)
        self.assertEqual((missing.returncode, missing.stdout), (1, ""))
        self.assertIn("is not a tape file", missing.stderr)

    def test_stamp_appends_verified_tokens_once(self):
        by_digest = {r["registration_sha256"]: r for r in self.records}
        sent = []

        def send(url, body):
            digest = w.items(w.items(w.one(body)[1])[1][1])[1][1]
            sent.append((url, digest.hex()))
            token = base64.b64decode(by_digest[digest.hex()]["token"])
            return w.enc(0x30, w.enc(0x30, w.enc_int(0)) + token)

        with tempfile.TemporaryDirectory() as tmp:
            tape = Path(tmp) / TAPE.name
            shutil.copyfile(TAPE, tape)
            nonces = iter(int(r["nonce"]) for r in self.records)
            with patch.object(w.secrets, "randbits", lambda bits: next(nonces)):
                self.assertEqual(w.stamp_tape(tape, "digicert", send=send), 12)
            self.assertEqual(sent, [(w.TSAS["digicert"][0], r["registration_sha256"]) for r in self.records])
            self.assertEqual(w.stamp_tape(tape, "digicert", send=send), 0)
            self.assertEqual(len(w.read_records(w.witness_path(tape))), 12)
            # A response carrying another request's nonce is refused, and nothing is appended.
            other = Path(tmp) / "other.jsonl"
            shutil.copyfile(TAPE, other)
            with patch.object(w.secrets, "randbits", lambda bits: 7):
                with self.assertRaisesRegex(w.WitnessError, "nonce"):
                    w.stamp_tape(other, "digicert", send=send)
            self.assertFalse(w.witness_path(other).exists())
            # A refused request (PKIStatus 2) is an error, not an empty witness.
            with self.assertRaisesRegex(w.WitnessError, "PKIStatus 2"):
                w.token_from_response(w.enc(0x30, w.enc(0x30, w.enc_int(2))))


# --- a seeded test PKI ------------------------------------------------------------------------------------------

RNG = random.Random(3161)
SHA256_RSA = "1.2.840.113549.1.1.11"
GEN = dt.datetime(2026, 12, 1, 12, 0, tzinfo=dt.timezone.utc)


def seq(*xs):
    return w.enc(0x30, b"".join(xs))


def alg(o):
    return seq(w.enc_oid(o), b"\x05\x00")


def name(cn):
    return seq(w.enc(0x31, seq(w.enc_oid("2.5.4.3"), w.enc(0x0C, cn.encode()))))


def prime(bits):
    while True:
        n = RNG.getrandbits(bits) | (1 << (bits - 1)) | 1
        if any(n % p == 0 for p in (3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37)):
            continue
        d, s = n - 1, 0
        while d % 2 == 0:
            d, s = d // 2, s + 1
        for _ in range(16):
            x = pow(RNG.randrange(2, n - 1), d, n)
            if x in (1, n - 1):
                continue
            for _ in range(s - 1):
                x = pow(x, 2, n)
                if x == n - 1:
                    break
            else:
                break
        else:
            return n


class Key:
    def __init__(self):
        while True:
            p, q = prime(512), prime(512)
            phi = (p - 1) * (q - 1)
            if p != q and phi % 65537:
                break
        self.n, self.e, self.d = p * q, 65537, pow(65537, -1, phi)

    def spki(self):
        return seq(alg(w.RSA), w.enc(0x03, b"\x00" + seq(w.enc_int(self.n), w.enc_int(self.e))))

    def sign(self, message):
        k = (self.n.bit_length() + 7) // 8
        t = w.DIGEST_INFO["sha256"] + hashlib.sha256(message).digest()
        em = b"\x00\x01" + b"\xff" * (k - len(t) - 3) + b"\x00" + t
        return pow(int.from_bytes(em, "big"), self.d, self.n).to_bytes(k, "big")


def cert(subject, key, issuer, issuer_key, serial, *, ca=False, eku=(), years=(2026, 2027)):
    exts = []
    if ca:
        exts.append(seq(w.enc_oid(w.BASIC_CONSTRAINTS), b"\x01\x01\xff", w.enc(0x04, seq(b"\x01\x01\xff"))))
    if eku:
        exts.append(seq(w.enc_oid(w.EKU), b"\x01\x01\xff", w.enc(0x04, seq(*map(w.enc_oid, eku)))))
    validity = seq(*(w.enc(0x17, f"{y % 100:02d}0101000000Z".encode()) for y in years))
    tbs = seq(w.enc(0xA0, w.enc_int(2)), w.enc_int(serial), alg(SHA256_RSA), name(issuer), validity, name(subject),
              key.spki(), w.enc(0xA3, seq(*exts)) if exts else b"")
    return seq(tbs, alg(SHA256_RSA), w.enc(0x03, b"\x00" + issuer_key.sign(tbs)))


def token(digest, nonce, signer_key, issuer, serial, certs, *, gen=GEN, accuracy=b""):
    tst = seq(w.enc_int(1), w.enc_oid("1.2.3.4"), seq(alg(w.SHA256), w.enc(0x04, digest)), w.enc_int(99),
              w.enc(0x18, gen.strftime("%Y%m%d%H%M%SZ").encode()), accuracy, w.enc_int(nonce))
    attrs = (seq(w.enc_oid(w.CONTENT_TYPE), w.enc(0x31, w.enc_oid(w.TSTINFO)))
             + seq(w.enc_oid(w.MESSAGE_DIGEST), w.enc(0x31, w.enc(0x04, hashlib.sha256(tst).digest()))))
    si = seq(w.enc_int(1), seq(name(issuer), w.enc_int(serial)), alg(w.SHA256), w.enc(0xA0, attrs), alg(w.RSA),
             w.enc(0x04, signer_key.sign(w.enc(0x31, attrs))))
    sd = seq(w.enc_int(3), w.enc(0x31, alg(w.SHA256)), seq(w.enc_oid(w.TSTINFO), w.enc(0xA0, w.enc(0x04, tst))),
             w.enc(0xA0, b"".join(certs)), w.enc(0x31, si))
    return seq(w.enc_oid(w.SIGNED_DATA), w.enc(0xA0, sd))


class TestPKI(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        root_key, ica_key, cls.tsa_key, leaf_key, other_key = (Key() for _ in range(5))
        cls.root = w.Cert(cert("Test Root", root_key, "Test Root", root_key, 1, ca=True, years=(2020, 2040)))
        cls.other_root = w.Cert(cert("Other Root", other_key, "Other Root", other_key, 1, ca=True, years=(2020, 2040)))
        cls.ica = cert("Test TSA CA", ica_key, "Test Root", root_key, 2, ca=True, years=(2020, 2040))
        cls.tsa = cert("Test TSA", cls.tsa_key, "Test TSA CA", ica_key, 3, eku=[w.TIMESTAMPING])
        cls.no_eku = cert("Test TSA", cls.tsa_key, "Test TSA CA", ica_key, 4)
        cls.expired = cert("Test TSA", cls.tsa_key, "Test TSA CA", ica_key, 5, eku=[w.TIMESTAMPING], years=(2024, 2025))
        # An end-entity certificate under the root (no CA flag) and a "TSA" certificate its holder issued.
        cls.leaf = cert("Some Server", leaf_key, "Test Root", root_key, 6, years=(2020, 2040))
        cls.forged = cert("Forged TSA", cls.tsa_key, "Some Server", leaf_key, 7, eku=[w.TIMESTAMPING])
        cls.digest = hashlib.sha256(b"registration").digest()

    def check(self, tok, root=None):
        return w.check_token(tok, self.digest, 42, "test", root=root or self.root)

    def test_a_valid_chain_verifies_and_accuracy_widens_t_hi(self):
        accuracy = seq(w.enc_int(1), w.enc(0x80, (500).to_bytes(2, "big")))
        tok = token(self.digest, 42, self.tsa_key, "Test TSA CA", 3, [self.tsa, self.ica], accuracy=accuracy)
        self.assertEqual(self.check(tok), {"gen_time": "2026-12-01T12:00:00.000000Z",
                                           "t_hi": "2026-12-01T12:00:01.500000Z", "serial": "63"})

    def test_a_tsa_certificate_issued_by_a_non_ca_certificate_is_refused(self):
        tok = token(self.digest, 42, self.tsa_key, "Some Server", 7, [self.forged, self.leaf])
        with self.assertRaisesRegex(w.WitnessError, "not a CA"):
            self.check(tok)

    def test_a_signer_without_the_timestamping_eku_is_refused(self):
        tok = token(self.digest, 42, self.tsa_key, "Test TSA CA", 4, [self.no_eku, self.ica])
        with self.assertRaisesRegex(w.WitnessError, "not a timestamping certificate"):
            self.check(tok)

    def test_a_signer_certificate_not_valid_at_gen_time_is_refused(self):
        tok = token(self.digest, 42, self.tsa_key, "Test TSA CA", 5, [self.expired, self.ica])
        with self.assertRaisesRegex(w.WitnessError, "not valid at genTime"):
            self.check(tok)

    def test_a_chain_to_another_root_or_without_the_signer_certificate_is_refused(self):
        tok = token(self.digest, 42, self.tsa_key, "Test TSA CA", 3, [self.tsa, self.ica])
        with self.assertRaisesRegex(w.WitnessError, "does not reach the pinned"):
            self.check(tok, root=self.other_root)
        bare = token(self.digest, 42, self.tsa_key, "Test TSA CA", 3, [self.ica])
        with self.assertRaisesRegex(w.WitnessError, "signature does not verify"):
            self.check(bare)


if __name__ == "__main__":
    unittest.main()
