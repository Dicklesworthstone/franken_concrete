//! RSA signatures with PKCS #1 v1.5 padding and SHA-256 (RFC 8017 §8.2.2). Only checking, with public keys.

use super::der::unsigned;
use fconc_core::sha256::sha256;

/// What stands before a SHA-256 digest in a signature (RFC 8017 §9.2, note 1).
const DIGEST_INFO: [u8; 19] =
    [0x30, 0x31, 0x30, 0x0D, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x01, 0x05, 0x00, 0x04, 0x20];

/// A public key, prepared for Montgomery multiplication. Numbers are 64-bit limbs, the lowest first.
#[derive(Clone, Debug)]
pub(super) struct Key {
    modulus: Vec<u64>,
    /// The modulus's length in bytes, which is a signature's length.
    bytes: usize,
    exponent: u64,
    /// `-1 / modulus` modulo 2^64.
    inverse: u64,
    /// `R^2` modulo the modulus, where `R` is 2 to the power of the limbs' bits.
    square: Vec<u64>,
}

fn limbs(big_endian: &[u8]) -> Vec<u64> {
    big_endian.rchunks(8).map(|part| part.iter().fold(0, |sum, byte| (sum << 8) | u64::from(*byte))).collect()
}

/// Compares two numbers of the same length.
fn less(a: &[u64], b: &[u64]) -> bool {
    a.iter().rev().lt(b.iter().rev())
}

/// `value - by`, modulo the size of `value`.
fn subtract(value: &mut [u64], by: &[u64]) {
    let mut borrow = false;
    for (limb, by) in value.iter_mut().zip(by) {
        let (once, first) = limb.overflowing_sub(*by);
        let (twice, second) = once.overflowing_sub(u64::from(borrow));
        *limb = twice;
        borrow = first || second;
    }
}

/// `place + limb * factor + carry` as its low and its high half; it always fits.
fn step(place: u64, limb: u64, factor: u64, carry: u64) -> (u64, u64) {
    let sum = u128::from(limb) * u128::from(factor) + u128::from(place) + u128::from(carry);
    (sum as u64, (sum >> 64) as u64)
}

impl Key {
    /// A key from the contents of its two DER integers.
    pub(super) fn new(modulus: &[u8], exponent: &[u8]) -> Result<Self, String> {
        let digits = match modulus {
            [0, rest @ ..] => rest,
            all => all,
        };
        // A first byte of 0x80 or more makes the length a whole number of bytes; every real key has one.
        if !(256..=1024).contains(&digits.len()) || digits[0] < 0x80 || digits[digits.len() - 1].is_multiple_of(2) {
            return Err("an RSA key must be odd and have 2048 to 8192 bits".to_owned());
        }
        let exponent = unsigned(exponent)
            .filter(|exponent| *exponent > 2 && !exponent.is_multiple_of(2))
            .ok_or("an RSA exponent must be odd and larger than 2")?;
        let modulus = limbs(digits);
        // Newton's method doubles the number of correct bits each time, starting from one.
        let mut inverse = 1_u64;
        for _ in 0..6 {
            inverse = inverse.wrapping_mul(2_u64.wrapping_sub(modulus[0].wrapping_mul(inverse)));
        }
        let mut square = vec![0; modulus.len()];
        square[0] = 1;
        for _ in 0..128 * modulus.len() {
            let mut carry = 0;
            for limb in &mut square {
                let top = *limb >> 63;
                *limb = (*limb << 1) | carry;
                carry = top;
            }
            if carry == 1 || !less(&square, &modulus) {
                subtract(&mut square, &modulus);
            }
        }
        Ok(Self { modulus, bytes: digits.len(), exponent, inverse: inverse.wrapping_neg(), square })
    }

    /// `a * b / R` modulo the modulus, for `a` and `b` below it.
    fn multiply(&self, a: &[u64], b: &[u64]) -> Vec<u64> {
        let size = self.modulus.len();
        let mut sum = vec![0_u64; size + 2];
        for factor in b {
            // Add a multiple of `a`, then the multiple of the modulus that makes the lowest limb zero, and drop it.
            let cancel = |sum: &[u64]| sum[0].wrapping_mul(self.inverse);
            for (row, given) in [(a, Some(*factor)), (self.modulus.as_slice(), None)] {
                let factor = given.unwrap_or_else(|| cancel(&sum));
                let mut carry = 0;
                for (place, limb) in sum.iter_mut().zip(row) {
                    (*place, carry) = step(*place, *limb, factor, carry);
                }
                let (top, over) = sum[size].overflowing_add(carry);
                sum[size] = top;
                sum[size + 1] += u64::from(over);
            }
            sum.rotate_left(1);
        }
        let over = sum[size];
        sum.truncate(size);
        if over != 0 || !less(&sum, &self.modulus) {
            subtract(&mut sum, &self.modulus);
        }
        sum
    }

    /// The padded digest inside a signature.
    fn open(&self, signature: &[u8]) -> Option<Vec<u8>> {
        let value = limbs(signature);
        if signature.len() != self.bytes || !less(&value, &self.modulus) {
            return None;
        }
        let base = self.multiply(&value, &self.square);
        let mut power = base.clone();
        for bit in (0..self.exponent.ilog2()).rev() {
            power = self.multiply(&power, &power);
            if (self.exponent >> bit) & 1 == 1 {
                power = self.multiply(&power, &base);
            }
        }
        let mut unit = vec![0; self.modulus.len()];
        unit[0] = 1;
        let plain = self.multiply(&power, &unit);
        let all: Vec<u8> = plain.iter().rev().flat_map(|limb| limb.to_be_bytes()).collect();
        Some(all[all.len() - self.bytes..].to_vec())
    }

    /// Whether `signature` is this key's signature of `message`.
    pub(super) fn signed(&self, message: &[u8], signature: &[u8]) -> bool {
        let digest = sha256(message);
        let mut expected = vec![0x00, 0x01];
        expected.resize(self.bytes - DIGEST_INFO.len() - digest.len() - 1, 0xFF);
        expected.push(0x00);
        expected.extend_from_slice(&DIGEST_INFO);
        expected.extend_from_slice(&digest);
        self.open(signature).is_some_and(|block| block == expected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2^2048 - 1 is odd and has the right length; the arithmetic doesn't ask whether it is a product of primes.
    fn key(exponent: u8) -> Key {
        Key::new(&[0xFF; 256], &[exponent]).unwrap()
    }

    fn number(low: u64) -> Vec<u8> {
        [&[0; 248][..], &low.to_be_bytes()].concat()
    }

    #[test]
    fn powers_agree_with_plain_arithmetic() {
        // Below the modulus nothing wraps: 3^5 and (2^32)^3.
        assert_eq!(key(5).open(&number(3)).unwrap(), number(243));
        let mut cube = vec![0; 256];
        cube[256 - 13] = 1;
        assert_eq!(key(3).open(&number(1 << 32)).unwrap(), cube);
        // Modulo 2^2048 - 1, 2^2048 is 1, so the cube of 2^1024 is 2^3072 = 2^1024, and that of -1 is -1.
        let mut half = vec![0; 256];
        half[256 - 129] = 1;
        assert_eq!(key(3).open(&half).unwrap(), half);
        let mut minus_one = vec![0xFF; 256];
        minus_one[255] = 0xFE;
        assert_eq!(key(3).open(&minus_one).unwrap(), minus_one);
    }

    #[test]
    fn a_signature_has_the_key_s_length_and_lies_below_the_modulus() {
        assert!(key(3).open(&[0xFF; 256]).is_none());
        assert!(key(3).open(&number(3)[1..]).is_none());
        assert!(!key(3).signed(b"message", &number(3)));
    }

    #[test]
    fn weak_or_malformed_keys_are_refused() {
        assert!(Key::new(&[0xFF; 128], &[3]).is_err());
        assert!(Key::new(&[0x7F; 256], &[3]).is_err());
        let mut even = [0xFF; 256];
        even[255] = 0xFE;
        assert!(Key::new(&even, &[3]).is_err());
        assert!(Key::new(&[0xFF; 256], &[1]).is_err());
        assert!(Key::new(&[0xFF; 256], &[4]).is_err());
    }
}
