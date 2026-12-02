"""A seeded RSA test PKI that mints RFC 3161 TimeStampTokens at any genTime: fixtures only, never evidence.

The tests of witness.py (chain rules, validity at genTime) and the GATE-ANCHOR-01 plants (anchor_gate.py: a token a
real TSA would issue only after a cutoff) both need tokens nobody can obtain from a TSA. The keys are 1024-bit RSA
from a caller's seeded `random.Random`, so a run is reproducible and the private keys are worthless.
"""

import datetime as dt
import hashlib
import importlib.util
from pathlib import Path

_spec = importlib.util.spec_from_file_location("witness", Path(__file__).with_name("witness.py"))
w = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(w)

SHA256_RSA = "1.2.840.113549.1.1.11"
GEN = dt.datetime(2026, 12, 1, 12, 0, tzinfo=dt.timezone.utc)


def seq(*xs):
    return w.enc(0x30, b"".join(xs))


def alg(o):
    return seq(w.enc_oid(o), b"\x05\x00")


def name(cn):
    return seq(w.enc(0x31, seq(w.enc_oid("2.5.4.3"), w.enc(0x0C, cn.encode()))))


def prime(bits, rng):
    while True:
        n = rng.getrandbits(bits) | (1 << (bits - 1)) | 1
        if any(n % p == 0 for p in (3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37)):
            continue
        d, s = n - 1, 0
        while d % 2 == 0:
            d, s = d // 2, s + 1
        for _ in range(16):
            x = pow(rng.randrange(2, n - 1), d, n)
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
    def __init__(self, rng):
        while True:
            p, q = prime(512, rng), prime(512, rng)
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
