//! Timestamps that show when a registration existed (RFC 3161; plan §10.7, ADR-FCST-01).
//!
//! A timestamp authority signs a digest and the time. [`Verifier::check`] accepts such a token only if:
//! - it is made for this digest and carries the nonce of the request;
//! - its signed attributes name the content's type and digest;
//! - the RSA signature is that of a certificate for timestamping;
//! - that certificate leads to the pinned root, through certificates that may issue others;
//! - every certificate on the way was valid at the time stated.
//!
//! `tools/week1/witness.py` checks the same things with other code; the two must agree on every token of the project.
//! Neither asks whether a certificate was revoked. Only RSA with SHA-256 is supported, which is what the project's
//! authority uses.

mod der;
mod rsa;

use der::{
    BIT_STRING, BOOLEAN, CONTEXT_0, CONTEXT_1, CONTEXT_3, GENERALIZED_TIME, INTEGER, NULL, Node, OCTET_STRING, OID,
    Parts, SEQUENCE, SET, UTC_TIME, one, unsigned,
};
use fconc_core::sha256::sha256;
use fconc_core::source_registry::micros;
use std::collections::BTreeMap;

/// DigiCert's root, copied from its own site and equal to the copy in macOS's system store.
const DIGICERT: &str = include_str!("../../../tools/week1/tsa/digicert-trusted-root-g4.pem");
/// SHA-256 of that root's DER.
const DIGICERT_PIN: [u8; 32] = [
    0x55, 0x2F, 0x7B, 0xDC, 0xF1, 0xA7, 0xAF, 0x9E, 0x6C, 0xE6, 0x72, 0x01, 0x7F, 0x4F, 0x12, 0xAB, 0xF7, 0x72, 0x40,
    0xC7, 0x8E, 0x76, 0x1A, 0xC2, 0x03, 0xD1, 0xD9, 0xD2, 0x0A, 0xC8, 0x99, 0x88,
];

// Object identifiers, as DER writes them.
const SHA256: &[u8] = &[0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x01];
const RSA: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x01];
const RSA_WITH_SHA256: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x0B];
const SIGNED_DATA: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x07, 0x02];
const TIMESTAMP_INFO: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x09, 0x10, 0x01, 0x04];
const CONTENT_TYPE: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x09, 0x03];
const MESSAGE_DIGEST: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x09, 0x04];
const KEY_USES: &[u8] = &[0x55, 0x1D, 0x25];
const BASIC_CONSTRAINTS: &[u8] = &[0x55, 0x1D, 0x13];
const TIMESTAMPING: &[u8] = &[0x2B, 0x06, 0x01, 0x05, 0x05, 0x07, 0x03, 0x08];

/// The most certificates between a signer and the root.
const LONGEST_CHAIN: usize = 5;

/// What a token says. Times are microseconds since 1970.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stamp {
    /// The time the authority states.
    pub made: i64,
    /// That time plus the accuracy the authority states.
    pub latest: i64,
    /// The token's serial number in hexadecimal digits.
    pub serial: String,
}

/// A certificate, as far as checking a chain needs it.
#[derive(Debug)]
struct Cert {
    der: Vec<u8>,
    /// The part that the issuer signed.
    signed: Vec<u8>,
    /// Whether it was signed with RSA and SHA-256.
    supported: bool,
    signature: Vec<u8>,
    serial: Vec<u8>,
    issuer: Vec<u8>,
    subject: Vec<u8>,
    valid: (i64, i64),
    key: rsa::Key,
    /// May sign timestamps.
    stamps: bool,
    /// May issue certificates.
    issues: bool,
}

/// Checks tokens against one pinned root. It remembers the certificates it has seen, since an authority signs many
/// tokens with the same one.
#[derive(Debug)]
pub struct Verifier {
    authority: String,
    /// The root is the first.
    certs: Vec<Cert>,
    /// When each checked chain is valid, by its signer's place in `certs`.
    chains: BTreeMap<usize, (i64, i64)>,
}

fn same(found: &[u8], wanted: &[u8], problem: &str) -> Result<(), String> {
    if found == wanted { Ok(()) } else { Err(problem.to_owned()) }
}

/// The object identifier in an AlgorithmIdentifier.
fn algorithm<'a>(node: Node<'a>, what: &str) -> Result<&'a [u8], String> {
    Ok(Parts::of(node.expect(SEQUENCE, what)?).next(OID, what)?.body)
}

/// The bytes of a BIT STRING that has whole bytes only.
fn whole_bytes<'a>(node: Node<'a>, what: &str) -> Result<&'a [u8], String> {
    match node.body {
        [0, rest @ ..] => Ok(rest),
        _ => Err(format!("{what} doesn't have whole bytes")),
    }
}

/// A certificate's or a token's time.
fn time(node: Node<'_>) -> Result<i64, String> {
    let bad = || format!("a time cannot be read: {:?}", String::from_utf8_lossy(node.body));
    let text = std::str::from_utf8(node.body).ok().and_then(|text| text.strip_suffix('Z')).ok_or_else(bad)?;
    let (digits, fraction) = text.split_once('.').map_or((text, None), |(digits, part)| (digits, Some(part)));
    let numeric = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    let full = match (node.tag, digits.len(), fraction) {
        (UTC_TIME, 12, None) => format!("{}{digits}", if digits >= "5" { "19" } else { "20" }),
        (GENERALIZED_TIME, 14, _) => digits.to_owned(),
        _ => return Err(bad()),
    };
    if !numeric(&full) || fraction.is_some_and(|part| !numeric(part)) {
        return Err(bad());
    }
    let (day, clock) = full.split_at(8);
    let part = fraction.map_or(String::new(), |part| format!(".{part}"));
    let stamp =
        format!("{}-{}-{}T{}:{}:{}{part}Z", &day[..4], &day[4..6], &day[6..], &clock[..2], &clock[2..4], &clock[4..]);
    micros(&stamp).ok_or_else(bad)
}

impl Cert {
    fn read(der: &[u8]) -> Result<Self, String> {
        let mut outer = Parts::of(one(der)?.expect(SEQUENCE, "a certificate")?);
        let signed = outer.next(SEQUENCE, "a certificate's content")?;
        let supported = algorithm(outer.next(SEQUENCE, "a certificate's algorithm")?, "a certificate's algorithm")?
            == RSA_WITH_SHA256;
        let signature = whole_bytes(outer.next(BIT_STRING, "a certificate's signature")?, "a certificate's signature")?;
        outer.end("a certificate")?;

        let mut parts = Parts::of(signed.body);
        parts.maybe(CONTEXT_0)?; // the version
        let serial = parts.next(INTEGER, "a certificate's serial number")?.body;
        parts.next(SEQUENCE, "a certificate's inner algorithm")?;
        let issuer = parts.next(SEQUENCE, "a certificate's issuer")?.whole;
        let mut validity = Parts::of(parts.next(SEQUENCE, "a certificate's validity")?.body);
        let mut limit =
            || validity.any()?.ok_or_else(|| "a certificate's validity is cut off".to_owned()).and_then(time);
        let valid = (limit()?, limit()?);
        let subject = parts.next(SEQUENCE, "a certificate's subject")?.whole;
        let mut key = Parts::of(parts.next(SEQUENCE, "a certificate's key")?.body);
        same(algorithm(key.next(SEQUENCE, "a key's kind")?, "a key's kind")?, RSA, "a certificate's key is not RSA")?;
        let numbers = whole_bytes(key.next(BIT_STRING, "a certificate's key")?, "a certificate's key")?;
        let mut numbers = Parts::of(one(numbers)?.expect(SEQUENCE, "an RSA key")?);
        let (modulus, exponent) = (numbers.next(INTEGER, "a modulus")?, numbers.next(INTEGER, "an exponent")?);
        let key = rsa::Key::new(modulus.body, exponent.body)?;

        let (mut stamps, mut issues) = (false, false);
        while let Some(node) = parts.any()? {
            if node.tag != CONTEXT_3 {
                continue;
            }
            let mut extensions = Parts::of(one(node.body)?.expect(SEQUENCE, "the extensions")?);
            while let Some(extension) = extensions.any()? {
                let mut extension = Parts::of(extension.expect(SEQUENCE, "an extension")?);
                let name = extension.next(OID, "an extension's name")?.body;
                extension.maybe(BOOLEAN)?; // whether it is critical
                let value = extension.next(OCTET_STRING, "an extension's value")?.body;
                if name == KEY_USES {
                    let mut uses = Parts::of(one(value)?.expect(SEQUENCE, "the key's uses")?);
                    while let Some(purpose) = uses.any()? {
                        stamps |= purpose.expect(OID, "a key's use")? == TIMESTAMPING;
                    }
                } else if name == BASIC_CONSTRAINTS {
                    let mut limits = Parts::of(one(value)?.expect(SEQUENCE, "the basic constraints")?);
                    issues = limits.maybe(BOOLEAN)?.is_some_and(|flag| flag.body == [0xFF]);
                }
            }
        }
        Ok(Self {
            der: der.to_vec(),
            signed: signed.whole.to_vec(),
            supported,
            signature: signature.to_vec(),
            serial: serial.to_vec(),
            issuer: issuer.to_vec(),
            subject: subject.to_vec(),
            valid,
            key,
            stamps,
            issues,
        })
    }

    fn signed_by(&self, issuer: &Self) -> bool {
        self.supported && self.issuer == issuer.subject && issuer.key.signed(&self.signed, &self.signature)
    }
}

/// The value of an attribute that stands once among the signed ones, with one value.
fn attribute<'a>(attributes: &'a [u8], wanted: &[u8], what: &str) -> Result<Node<'a>, String> {
    let mut found = None;
    let mut list = Parts::of(attributes);
    while let Some(item) = list.any()? {
        let mut item = Parts::of(item.expect(SEQUENCE, "a signed attribute")?);
        if item.next(OID, "a signed attribute's name")?.body == wanted
            && found.replace(one(item.next(SET, what)?.body)?).is_some()
        {
            return Err(format!("{what} is signed twice"));
        }
    }
    found.ok_or_else(|| format!("{what} is not signed"))
}

/// Reads base64 with its padding and nothing else.
#[must_use]
pub fn base64(text: &str) -> Option<Vec<u8>> {
    let text = text.as_bytes();
    if !text.len().is_multiple_of(4) {
        return None;
    }
    let digits = text.strip_suffix(b"==").or_else(|| text.strip_suffix(b"=")).unwrap_or(text);
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    for group in digits.chunks(4) {
        let mut bits = 0_u32;
        for byte in group {
            let digit = match byte {
                b'A'..=b'Z' => byte - b'A',
                b'a'..=b'z' => byte - b'a' + 26,
                b'0'..=b'9' => byte - b'0' + 52,
                b'+' => 62,
                b'/' => 63,
                _ => return None,
            };
            bits = (bits << 6) | u32::from(digit);
        }
        // Four digits hold three bytes, three hold two, two hold one; the bits left over are zero.
        let bytes = group.len() * 6 / 8;
        let spare = group.len() * 6 - bytes * 8;
        if bytes == 0 || bits & ((1 << spare) - 1) != 0 {
            return None;
        }
        out.extend_from_slice(&(bits >> spare).to_be_bytes()[4 - bytes..]);
    }
    Some(out)
}

/// Writes base64 with its padding, as [`base64`] reads it.
#[must_use]
pub fn to_base64(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for group in bytes.chunks(3) {
        let mut bits = [0; 4];
        bits[1..=group.len()].copy_from_slice(group);
        let bits = u32::from_be_bytes(bits);
        for place in 0..4 {
            let digit = DIGITS[((bits >> (18 - 6 * place)) & 63) as usize];
            out.push(if place <= group.len() { char::from(digit) } else { '=' });
        }
    }
    out
}

/// A DER element of fewer than 128 bytes.
fn element(tag: u8, parts: &[&[u8]]) -> Vec<u8> {
    let body = parts.concat();
    let length = u8::try_from(body.len()).ok().filter(|length| *length < 0x80).expect("a request has short parts");
    [&[tag, length][..], &body].concat()
}

/// The request for a timestamp of a SHA-256 digest (RFC 3161 §2.4.1). It asks for the authority's certificate too.
#[must_use]
pub fn request(digest: &[u8; 32], nonce: u64) -> Vec<u8> {
    // A DER number has no needless zero in front, and one where its first bit would make it negative.
    let number = [&[0], &nonce.to_be_bytes()[..]].concat();
    let spare = number.windows(2).take_while(|pair| pair[0] == 0 && pair[1] < 0x80).count();
    let hash = element(SEQUENCE, &[&element(OID, &[SHA256]), &element(NULL, &[])]);
    let imprint = element(SEQUENCE, &[&hash, &element(OCTET_STRING, &[digest])]);
    let (version, number) = (element(INTEGER, &[&[1]]), element(INTEGER, &[&number[spare..]]));
    element(SEQUENCE, &[&version, &imprint, &number, &element(BOOLEAN, &[&[0xFF]])])
}

/// The token in a timestamp authority's answer (RFC 3161 §2.4.2).
///
/// # Errors
/// If the bytes are no answer, or the authority did not grant the request.
pub fn token(answer: &[u8]) -> Result<Vec<u8>, String> {
    let mut parts = Parts::of(one(answer)?.expect(SEQUENCE, "the authority's answer")?);
    let status = Parts::of(parts.next(SEQUENCE, "the answer's status")?.body).next(INTEGER, "the answer's status")?;
    // 0 is granted, 1 granted with changes; the caller checks the token itself in either case.
    if !matches!(status.body, [0 | 1]) {
        return Err("the authority did not grant the request".to_owned());
    }
    let token = parts.next(SEQUENCE, "the token")?.whole.to_vec();
    parts.end("the authority's answer")?;
    Ok(token)
}

/// The certificate in a PEM file.
fn pem(text: &str) -> Option<Vec<u8>> {
    let (_, rest) = text.split_once("-----BEGIN CERTIFICATE-----")?;
    let (body, _) = rest.split_once("-----END CERTIFICATE-----")?;
    base64(&body.split_whitespace().collect::<String>())
}

impl Verifier {
    /// The authority whose tokens the project counts, with its pinned root.
    ///
    /// # Panics
    /// If the root compiled into this program is not the pinned one, so that no build can trust another.
    #[must_use]
    pub fn digicert() -> Self {
        let root = pem(DIGICERT).expect("the root compiled into this program is a PEM certificate");
        assert_eq!(sha256(&root), DIGICERT_PIN, "the root compiled into this program is not the pinned one");
        Self::new("digicert", &root).expect("the pinned root can be read")
    }

    /// Another authority and its root, as DER.
    ///
    /// # Errors
    /// Why the root cannot be read.
    pub fn new(authority: &str, root: &[u8]) -> Result<Self, String> {
        Ok(Self { authority: authority.to_owned(), certs: vec![Cert::read(root)?], chains: BTreeMap::new() })
    }

    /// The name under which witness files mention this authority.
    #[must_use]
    pub fn authority(&self) -> &str {
        &self.authority
    }

    /// The place of a certificate in the list, where it is put if it is new.
    fn place(&mut self, der: &[u8]) -> Result<usize, String> {
        if let Some(place) = self.certs.iter().position(|cert| cert.der == der) {
            return Ok(place);
        }
        self.certs.push(Cert::read(der)?);
        Ok(self.certs.len() - 1)
    }

    /// When every certificate from this signer to the root is valid.
    fn chain(&mut self, signer: usize, offered: &[usize]) -> Result<(i64, i64), String> {
        if let Some(valid) = self.chains.get(&signer) {
            return Ok(*valid);
        }
        let mut current = &self.certs[signer];
        let (mut from, mut to) = current.valid;
        for _ in 0..LONGEST_CHAIN {
            // The root comes first: a token may also bring a copy of it that an older root has signed.
            let root = &self.certs[0];
            let next = if current.signed_by(root) {
                root
            } else {
                let mut others = offered.iter().map(|place| &self.certs[*place]);
                others
                    .find(|cert| cert.issues && current.signed_by(cert))
                    .ok_or("its certificate does not lead to the pinned root")?
            };
            (from, to) = (from.max(next.valid.0), to.min(next.valid.1));
            if std::ptr::eq(next, root) {
                self.chains.insert(signer, (from, to));
                return Ok((from, to));
            }
            current = next;
        }
        Err("its chain of certificates is too long".to_owned())
    }

    /// Checks a token for a SHA-256 digest and the nonce that was sent with it.
    ///
    /// # Errors
    /// The first thing that is wrong with the token.
    pub fn check(&mut self, token: &[u8], digest: &[u8; 32], nonce: u64) -> Result<Stamp, String> {
        let mut outer = Parts::of(one(token)?.expect(SEQUENCE, "the token")?);
        same(outer.next(OID, "the token's type")?.body, SIGNED_DATA, "the token is not signed data")?;
        let content = one(outer.next(CONTEXT_0, "the token's content")?.body)?;
        outer.end("the token")?;

        let mut parts = Parts::of(content.expect(SEQUENCE, "the signed data")?);
        parts.next(INTEGER, "the signed data's version")?;
        parts.next(SET, "the digest algorithms")?;
        let mut wrapped = Parts::of(parts.next(SEQUENCE, "the timestamp's wrapping")?.body);
        same(wrapped.next(OID, "the content's type")?.body, TIMESTAMP_INFO, "the token holds no timestamp")?;
        let info = one(wrapped.next(CONTEXT_0, "the timestamp")?.body)?.expect(OCTET_STRING, "the timestamp")?;
        let mut offered = Vec::new();
        if let Some(set) = parts.maybe(CONTEXT_0)? {
            let mut set = Parts::of(set.body);
            while let Some(cert) = set.any()? {
                if cert.tag == SEQUENCE {
                    offered.push(self.place(cert.whole)?);
                }
            }
        }
        parts.maybe(CONTEXT_1)?; // revocation lists
        let mut signers = Parts::of(parts.next(SET, "the signers")?.body);
        parts.end("the signed data")?;
        let mut signer = Parts::of(signers.next(SEQUENCE, "the signer")?.body);
        signers.end("the list of signers, which should name one,")?;

        signer.next(INTEGER, "the signer's version")?;
        let mut name = Parts::of(signer.next(SEQUENCE, "the signer's name and serial number")?.body);
        let (issuer, serial) =
            (name.next(SEQUENCE, "the signer's issuer")?, name.next(INTEGER, "the signer's serial")?);
        let hash = algorithm(signer.next(SEQUENCE, "the signer's digest algorithm")?, "the digest algorithm")?;
        same(hash, SHA256, "the signer's digest is not SHA-256")?;
        let attributes = signer.next(CONTEXT_0, "the list of signed attributes")?;
        let scheme = algorithm(signer.next(SEQUENCE, "the signature's algorithm")?, "the signature's algorithm")?;
        if scheme != RSA && scheme != RSA_WITH_SHA256 {
            return Err("the token is not signed with RSA and SHA-256".to_owned());
        }
        let signature = signer.next(OCTET_STRING, "the signature")?.body;

        let kind = attribute(attributes.body, CONTENT_TYPE, "the content's type")?.expect(OID, "the signed type")?;
        same(kind, TIMESTAMP_INFO, "the signature is not for a timestamp")?;
        let signed = attribute(attributes.body, MESSAGE_DIGEST, "the content's digest")?;
        same(signed.expect(OCTET_STRING, "the signed digest")?, &sha256(info), "the signature is for other content")?;
        // The attributes travel as `[0]` and are signed as the SET they are (RFC 5652 §5.4).
        let message = [&[SET], &attributes.whole[1..]].concat();
        let place = offered
            .iter()
            .copied()
            .find(|place| self.certs[*place].issuer == issuer.whole && self.certs[*place].serial == serial.body)
            .ok_or("the token doesn't bring its signer's certificate")?;
        if !self.certs[place].key.signed(&message, signature) {
            return Err("the token's signature is wrong".to_owned());
        }
        if !self.certs[place].stamps {
            return Err("the token's certificate is not for timestamping".to_owned());
        }

        let mut fields = Parts::of(one(info)?.expect(SEQUENCE, "the timestamp")?);
        fields.next(INTEGER, "the timestamp's version")?;
        fields.next(OID, "the timestamp's policy")?;
        let mut imprint = Parts::of(fields.next(SEQUENCE, "the stamped digest")?.body);
        let hash =
            algorithm(imprint.next(SEQUENCE, "the stamped digest's algorithm")?, "the stamped digest's algorithm")?;
        same(hash, SHA256, "the stamped digest is not SHA-256")?;
        same(imprint.next(OCTET_STRING, "the stamped digest")?.body, digest, "the token is for another registration")?;
        let serial = fields.next(INTEGER, "the timestamp's serial number")?.body;
        let made = time(fields.next(GENERALIZED_TIME, "the timestamp's time")?)?;
        let mut latest = Some(made);
        if let Some(accuracy) = fields.maybe(SEQUENCE)? {
            let mut accuracy = Parts::of(accuracy.body);
            for (tag, unit) in [(INTEGER, 1_000_000), (0x80, 1_000), (0x81, 1)] {
                if let Some(part) = accuracy.maybe(tag)? {
                    let more =
                        unsigned(part.body).and_then(|n| i64::try_from(n).ok()).and_then(|n| n.checked_mul(unit));
                    latest = latest.zip(more).and_then(|(time, more)| time.checked_add(more));
                }
            }
            accuracy.end("the timestamp's accuracy")?;
        }
        let latest = latest.ok_or("the timestamp's accuracy cannot be read")?;
        fields.maybe(BOOLEAN)?; // whether the authority orders its tokens
        let echoed = fields.maybe(INTEGER)?.and_then(|node| unsigned(node.body));
        if echoed != Some(nonce) {
            return Err("the token answers another request".to_owned());
        }

        let (from, to) = self.chain(place, &offered)?;
        if made < from || made > to {
            return Err("a certificate was not valid when the token was made".to_owned());
        }
        let digits: String = serial.iter().map(|byte| format!("{byte:02x}")).collect();
        Ok(Stamp { made, latest, serial: digits.trim_start_matches('0').to_owned() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pinned_root_is_an_authority_and_no_timestamp_signer() {
        let verifier = Verifier::digicert();
        let root = &verifier.certs[0];
        assert!(root.issues && !root.stamps && root.issuer == root.subject);
        assert!(root.valid.0 < root.valid.1);
    }

    #[test]
    fn base64_has_one_spelling() {
        assert_eq!(base64("").unwrap(), b"");
        assert_eq!(base64("Zm9vYmFy").unwrap(), b"foobar");
        assert_eq!(base64("Zm9vYg==").unwrap(), b"foob");
        assert_eq!(base64("Zm9vYmE=").unwrap(), b"fooba");
        for bad in ["Zg=", "Zh==", "Zm9=", "Zm 9", "Z===", "Zg==Zg=="] {
            assert_eq!(base64(bad), None, "{bad}");
        }
    }

    #[test]
    fn base64_is_written_as_it_is_read() {
        let bytes: Vec<u8> = (0..=255).rev().collect();
        for length in 0..bytes.len() {
            assert_eq!(base64(&to_base64(&bytes[..length])).as_deref(), Some(&bytes[..length]));
        }
        assert_eq!(to_base64(b"fooba"), "Zm9vYmE=");
        assert_eq!(to_base64(&[0xFB, 0xFF]), "+/8=");
    }

    #[test]
    fn requests_are_those_of_the_python_script() {
        // tools/week1/witness.py `request` for the bytes 0 to 31 and these numbers.
        let digest: [u8; 32] = std::array::from_fn(|place| place as u8);
        let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        for (nonce, length, number) in [
            (0, "3c", "020100"),
            (0x7F, "3c", "02017f"),
            (0x80, "3d", "02020080"),
            (50_917_834_779_754_201, "43", "020800b4e5803ec77ed9"),
            (u64::MAX, "44", "020900ffffffffffffffff"),
        ] {
            let made: String = request(&digest, nonce).iter().map(|byte| format!("{byte:02x}")).collect();
            let wanted = format!("30{length}0201013031300d060960864801650304020105000420{hex}{number}0101ff");
            assert_eq!(made, wanted, "{nonce}");
        }
    }

    #[test]
    fn an_answer_gives_its_token_only_if_the_request_was_granted() {
        let answer = |status: u8, rest: &[u8]| {
            let status = element(SEQUENCE, &[&element(INTEGER, &[&[status]])]);
            element(SEQUENCE, &[&status, rest])
        };
        let body = element(SEQUENCE, &[&element(OID, &[SIGNED_DATA])]);
        assert_eq!(token(&answer(0, &body)), Ok(body.clone()));
        assert_eq!(token(&answer(1, &body)), Ok(body.clone()));
        assert_eq!(token(&answer(2, &body)), Err("the authority did not grant the request".to_owned()));
        for bad in [answer(0, &[]), answer(0, &[&body[..], &body].concat()), body, b"<html>".to_vec(), Vec::new()] {
            assert!(token(&bad).is_err(), "{bad:02x?}");
        }
    }

    #[test]
    fn times_are_read_in_both_forms() {
        let read = |tag, text: &str| {
            let body = text.as_bytes();
            time(Node { tag, body, whole: body })
        };
        assert_eq!(read(UTC_TIME, "700101000001Z"), Ok(1_000_000));
        assert_eq!(read(UTC_TIME, "261201193316Z"), read(GENERALIZED_TIME, "20261201193316Z"));
        assert_eq!(read(GENERALIZED_TIME, "19700101000000.25Z"), Ok(250_000));
        for (tag, bad) in [
            (UTC_TIME, "7001010000Z"),
            (UTC_TIME, "700101000001"),
            (GENERALIZED_TIME, "19701301000000Z"),
            (GENERALIZED_TIME, "197001010000+1Z"),
            (GENERALIZED_TIME, "19700101000000.Z"),
        ] {
            assert!(read(tag, bad).is_err(), "{bad}");
        }
    }
}
