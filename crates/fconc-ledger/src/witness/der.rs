//! The part of DER (ITU-T X.690) that certificates and timestamps use.

pub(super) const BOOLEAN: u8 = 0x01;
pub(super) const INTEGER: u8 = 0x02;
pub(super) const BIT_STRING: u8 = 0x03;
pub(super) const OCTET_STRING: u8 = 0x04;
pub(super) const NULL: u8 = 0x05;
pub(super) const OID: u8 = 0x06;
pub(super) const UTC_TIME: u8 = 0x17;
pub(super) const GENERALIZED_TIME: u8 = 0x18;
pub(super) const SEQUENCE: u8 = 0x30;
pub(super) const SET: u8 = 0x31;
/// The constructed context tags `[0]`, `[1]` and `[3]`.
pub(super) const CONTEXT_0: u8 = 0xA0;
pub(super) const CONTEXT_1: u8 = 0xA1;
pub(super) const CONTEXT_3: u8 = 0xA3;

/// One element: its tag, its content and its whole encoding.
#[derive(Clone, Copy, Debug)]
pub(super) struct Node<'a> {
    pub(super) tag: u8,
    pub(super) body: &'a [u8],
    pub(super) whole: &'a [u8],
}

impl<'a> Node<'a> {
    /// The content, if the tag is the one expected.
    pub(super) fn expect(self, tag: u8, what: &str) -> Result<&'a [u8], String> {
        if self.tag == tag {
            Ok(self.body)
        } else {
            Err(format!("{what} has the DER tag {:#04x} and not {tag:#04x}", self.tag))
        }
    }
}

/// The first element of `bytes` and what follows it.
fn split(bytes: &[u8]) -> Result<(Node<'_>, &[u8]), String> {
    let cut = || "a DER element is cut off".to_owned();
    let [tag, first, rest @ ..] = bytes else { return Err(cut()) };
    if tag & 0x1F == 0x1F {
        return Err("a DER tag has more than one byte".to_owned());
    }
    let (length, rest) = if *first < 0x80 {
        (usize::from(*first), rest)
    } else {
        let octets = usize::from(first & 0x7F);
        if !(1..=4).contains(&octets) || rest.len() < octets {
            return Err("a DER length is malformed".to_owned());
        }
        let (size, rest) = rest.split_at(octets);
        let length = size.iter().fold(0, |sum, byte| (sum << 8) | usize::from(*byte));
        if length < 0x80 || size[0] == 0 {
            return Err("a DER length is not in its shortest form".to_owned());
        }
        (length, rest)
    };
    if rest.len() < length {
        return Err(cut());
    }
    let (body, rest) = rest.split_at(length);
    Ok((Node { tag: *tag, body, whole: &bytes[..bytes.len() - rest.len()] }, rest))
}

/// The single element that `bytes` encode, with nothing after it.
pub(super) fn one(bytes: &[u8]) -> Result<Node<'_>, String> {
    match split(bytes)? {
        (node, []) => Ok(node),
        _ => Err("bytes follow a DER element that should stand alone".to_owned()),
    }
}

/// The elements of a content, read in order.
pub(super) struct Parts<'a> {
    rest: &'a [u8],
}

impl<'a> Parts<'a> {
    pub(super) fn of(body: &'a [u8]) -> Self {
        Self { rest: body }
    }

    /// The next element of any kind, or `None` at the end.
    pub(super) fn any(&mut self) -> Result<Option<Node<'a>>, String> {
        if self.rest.is_empty() {
            return Ok(None);
        }
        let (node, rest) = split(self.rest)?;
        self.rest = rest;
        Ok(Some(node))
    }

    /// The next element, which must be there and have this tag.
    pub(super) fn next(&mut self, tag: u8, what: &str) -> Result<Node<'a>, String> {
        let node = self.any()?.ok_or_else(|| format!("{what} is missing"))?;
        node.expect(tag, what)?;
        Ok(node)
    }

    /// The next element if it has this tag; otherwise it stays where it is.
    pub(super) fn maybe(&mut self, tag: u8) -> Result<Option<Node<'a>>, String> {
        if self.rest.first() == Some(&tag) { self.any() } else { Ok(None) }
    }

    /// Nothing may be left.
    pub(super) fn end(self, what: &str) -> Result<(), String> {
        if self.rest.is_empty() { Ok(()) } else { Err(format!("{what} has more parts than expected")) }
    }
}

/// The value of a DER INTEGER that is not negative and fits in 64 bits.
pub(super) fn unsigned(body: &[u8]) -> Option<u64> {
    let digits = match body {
        [] => return None,
        [0, rest @ ..] => rest,
        [first, ..] if *first >= 0x80 => return None,
        all => all,
    };
    (digits.len() <= 8).then(|| digits.iter().fold(0, |sum, byte| (sum << 8) | u64::from(*byte)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elements_are_read_whole_or_refused() {
        let node = one(&[0x04, 0x02, 0xAB, 0xCD]).unwrap();
        assert_eq!((node.tag, node.body, node.whole.len()), (OCTET_STRING, &[0xAB, 0xCD][..], 4));
        // Cut off, followed by a byte, a long length for a short element, a leading zero in it, and no length at all.
        let bad: [&[u8]; 7] = [
            &[0x04],
            &[0x04, 0x02, 0xAB],
            &[0x04, 0x01, 0xAB, 0x00],
            &[0x04, 0x81, 0x01, 0xAB],
            &[0x04, 0x82, 0x00, 0x80],
            &[0x04, 0x80, 0x00, 0x00],
            &[0x1F, 0x01, 0x00],
        ];
        for bytes in bad {
            assert!(one(bytes).is_err(), "{bytes:02x?}");
        }
        let long = [&[0x04, 0x81, 0x80][..], &[7; 128]].concat();
        assert_eq!(one(&long).unwrap().body, [7; 128]);
    }

    #[test]
    fn parts_come_in_order_and_optional_ones_stay_until_asked_for() {
        let mut parts = Parts::of(&[0x02, 0x01, 0x05, 0x01, 0x01, 0xFF]);
        assert!(parts.maybe(BOOLEAN).unwrap().is_none());
        assert_eq!(unsigned(parts.next(INTEGER, "number").unwrap().body), Some(5));
        assert!(parts.maybe(BOOLEAN).unwrap().is_some());
        assert!(parts.next(INTEGER, "number").unwrap_err().contains("missing"));
        assert!(parts.end("list").is_ok());
        assert!(Parts::of(&[0x05, 0x00]).end("list").is_err());
    }

    #[test]
    fn integers_are_nonnegative_and_fit() {
        assert_eq!(unsigned(&[0x00]), Some(0));
        assert_eq!(unsigned(&[0x00, 0xFF]), Some(255));
        assert_eq!(unsigned(&[0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]), Some(u64::MAX));
        for bad in [&[][..], &[0x80], &[0x01; 9]] {
            assert_eq!(unsigned(bad), None);
        }
    }
}
