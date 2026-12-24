//! Minisign signatures, checked offline (`GATE-REL-DSR-01` part e; ADR-SUB-13: `dsr` signs releases with Minisign).
//!
//! Only checking, with public keys, so nothing here has to hide how long it takes. It takes the kind of signature that
//! `minisign` has made by default since 0.10: Ed25519 (RFC 8032) over the BLAKE2b-512 digest (RFC 7693) of the file,
//! and a second one over the first and the trusted comment. The older kind signs the file itself and is refused, as
//! `minisign -V -H` does. Refused too is what has two spellings (a scalar or a point that is not reduced), and a public
//! key or a commitment of small order; with such a key one signature would fit many files.

use fconc_ledger::witness::base64;

/// A public key and its number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PublicKey {
    number: [u8; 8],
    point: [u8; 32],
}

/// The number as `minisign` prints it.
fn shown(number: [u8; 8]) -> String {
    format!("{:016X}", u64::from_le_bytes(number))
}

impl PublicKey {
    /// Reads a key file, or its second line alone.
    ///
    /// # Errors
    /// What is wrong with the text.
    pub fn read(text: &str) -> Result<Self, String> {
        let lines: Vec<&str> = text.lines().collect();
        let key = match lines.as_slice() {
            [key] => key,
            [comment, key] if comment.starts_with("untrusted comment: ") => key,
            _ => return Err("a public key is one line, or a comment and one line".to_owned()),
        };
        let bytes = base64(key).ok_or("the public key is not base64")?;
        let Some((b"Ed", rest)) = bytes.split_at_checked(2) else {
            return Err("this is not an Ed25519 key of minisign".to_owned());
        };
        let (Some(number), Some(point)): (_, Option<[u8; 32]>) =
            (rest.first_chunk::<8>(), rest.get(8..).and_then(|point| point.try_into().ok()))
        else {
            return Err("the public key has another length than minisign's".to_owned());
        };
        Ok(Self { number: *number, point })
    }

    /// The key's number, in the sixteen hexadecimal digits of its comment.
    #[must_use]
    pub fn number(&self) -> String {
        shown(self.number)
    }

    /// Checks the text of a `.minisig` file against the file it signs, and returns the trusted comment.
    ///
    /// # Errors
    /// Why this is no signature of the file by this key.
    pub fn verify(&self, signature: &str, file: &[u8]) -> Result<String, String> {
        let lines: Vec<&str> = signature.lines().collect();
        let [comment, first, trusted, second] = lines.as_slice() else {
            return Err("a signature file has four lines".to_owned());
        };
        if !comment.starts_with("untrusted comment: ") {
            return Err("the signature file does not begin with its comment".to_owned());
        }
        let trusted = trusted.strip_prefix("trusted comment: ").ok_or("the signature file has no trusted comment")?;
        let first = base64(first).ok_or("the signature is not base64")?;
        let second = base64(second).ok_or("the signature of the comment is not base64")?;
        let (Ok(first), Ok(second)) = (<[u8; 74]>::try_from(first), <[u8; 64]>::try_from(second)) else {
            return Err("a signature has another length than minisign's".to_owned());
        };
        let (kind, rest) = first.split_at(2);
        let (number, signed) = rest.split_at(8);
        match kind {
            b"ED" => {}
            b"Ed" => return Err("the older kind of signature, over the file itself, is not taken".to_owned()),
            _ => return Err("this is not a signature of minisign".to_owned()),
        }
        if number != self.number {
            let theirs = number.try_into().map_or_else(|_| "another".to_owned(), shown);
            return Err(format!("signed with key {theirs}, not with {}", self.number()));
        }
        let signed: [u8; 64] = signed.try_into().map_err(|_| "a signature has 64 bytes")?;
        if !ed25519(&self.point, &blake2b(file), &signed) {
            return Err("the signature does not fit this file".to_owned());
        }
        if !ed25519(&self.point, &[signed.as_slice(), trusted.as_bytes()].concat(), &second) {
            return Err("the trusted comment is not the one that was signed".to_owned());
        }
        Ok(trusted.to_owned())
    }
}

/// The square roots' first 64 fractional bits of the first 8 primes, from which SHA-512 and BLAKE2b start.
const START: [u64; 8] = [
    0x6a09_e667_f3bc_c908,
    0xbb67_ae85_84ca_a73b,
    0x3c6e_f372_fe94_f82b,
    0xa54f_f53a_5f1d_36f1,
    0x510e_527f_ade6_82d1,
    0x9b05_688c_2b3e_6c1f,
    0x1f83_d9ab_fb41_bd6b,
    0x5be0_cd19_137e_2179,
];
/// The cube roots' first 64 fractional bits of the first 80 primes.
#[rustfmt::skip]
const ROUNDS: [u64; 80] = [
    0x428a_2f98_d728_ae22, 0x7137_4491_23ef_65cd, 0xb5c0_fbcf_ec4d_3b2f, 0xe9b5_dba5_8189_dbbc,
    0x3956_c25b_f348_b538, 0x59f1_11f1_b605_d019, 0x923f_82a4_af19_4f9b, 0xab1c_5ed5_da6d_8118,
    0xd807_aa98_a303_0242, 0x1283_5b01_4570_6fbe, 0x2431_85be_4ee4_b28c, 0x550c_7dc3_d5ff_b4e2,
    0x72be_5d74_f27b_896f, 0x80de_b1fe_3b16_96b1, 0x9bdc_06a7_25c7_1235, 0xc19b_f174_cf69_2694,
    0xe49b_69c1_9ef1_4ad2, 0xefbe_4786_384f_25e3, 0x0fc1_9dc6_8b8c_d5b5, 0x240c_a1cc_77ac_9c65,
    0x2de9_2c6f_592b_0275, 0x4a74_84aa_6ea6_e483, 0x5cb0_a9dc_bd41_fbd4, 0x76f9_88da_8311_53b5,
    0x983e_5152_ee66_dfab, 0xa831_c66d_2db4_3210, 0xb003_27c8_98fb_213f, 0xbf59_7fc7_beef_0ee4,
    0xc6e0_0bf3_3da8_8fc2, 0xd5a7_9147_930a_a725, 0x06ca_6351_e003_826f, 0x1429_2967_0a0e_6e70,
    0x27b7_0a85_46d2_2ffc, 0x2e1b_2138_5c26_c926, 0x4d2c_6dfc_5ac4_2aed, 0x5338_0d13_9d95_b3df,
    0x650a_7354_8baf_63de, 0x766a_0abb_3c77_b2a8, 0x81c2_c92e_47ed_aee6, 0x9272_2c85_1482_353b,
    0xa2bf_e8a1_4cf1_0364, 0xa81a_664b_bc42_3001, 0xc24b_8b70_d0f8_9791, 0xc76c_51a3_0654_be30,
    0xd192_e819_d6ef_5218, 0xd699_0624_5565_a910, 0xf40e_3585_5771_202a, 0x106a_a070_32bb_d1b8,
    0x19a4_c116_b8d2_d0c8, 0x1e37_6c08_5141_ab53, 0x2748_774c_df8e_eb99, 0x34b0_bcb5_e19b_48a8,
    0x391c_0cb3_c5c9_5a63, 0x4ed8_aa4a_e341_8acb, 0x5b9c_ca4f_7763_e373, 0x682e_6ff3_d6b2_b8a3,
    0x748f_82ee_5def_b2fc, 0x78a5_636f_4317_2f60, 0x84c8_7814_a1f0_ab72, 0x8cc7_0208_1a64_39ec,
    0x90be_fffa_2363_1e28, 0xa450_6ceb_de82_bde9, 0xbef9_a3f7_b2c6_7915, 0xc671_78f2_e372_532b,
    0xca27_3ece_ea26_619c, 0xd186_b8c7_21c0_c207, 0xeada_7dd6_cde0_eb1e, 0xf57d_4f7f_ee6e_d178,
    0x06f0_67aa_7217_6fba, 0x0a63_7dc5_a2c8_98a6, 0x113f_9804_bef9_0dae, 0x1b71_0b35_131c_471b,
    0x28db_77f5_2304_7d84, 0x32ca_ab7b_40c7_2493, 0x3c9e_be0a_15c9_bebc, 0x431d_67c4_9c10_0d4c,
    0x4cc5_d4be_cb3e_42b6, 0x597f_299c_fc65_7e2a, 0x5fcb_6fab_3ad6_faec, 0x6c44_198c_4a47_5817,
];

/// SHA-512 (FIPS 180-4).
fn sha512(input: &[u8]) -> [u8; 64] {
    let mut padded = input.to_vec();
    padded.push(0x80);
    padded.resize((input.len() + 17).next_multiple_of(128) - 16, 0);
    padded.extend_from_slice(&(input.len() as u128 * 8).to_be_bytes());

    let mut state = START;
    for block in padded.chunks_exact(128) {
        let mut words = [0_u64; 80];
        for (word, bytes) in words.iter_mut().zip(block.chunks_exact(8)) {
            *word = bytes.iter().fold(0, |sum, byte| (sum << 8) | u64::from(*byte));
        }
        for at in 16..80 {
            let (near, far) = (words[at - 2], words[at - 15]);
            words[at] = words[at - 16]
                .wrapping_add(far.rotate_right(1) ^ far.rotate_right(8) ^ (far >> 7))
                .wrapping_add(words[at - 7])
                .wrapping_add(near.rotate_right(19) ^ near.rotate_right(61) ^ (near >> 6));
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = state;
        for (word, round) in words.iter().zip(ROUNDS) {
            let first = h
                .wrapping_add(e.rotate_right(14) ^ e.rotate_right(18) ^ e.rotate_right(41))
                .wrapping_add((e & f) ^ (!e & g))
                .wrapping_add(round)
                .wrapping_add(*word);
            let second = (a.rotate_right(28) ^ a.rotate_right(34) ^ a.rotate_right(39))
                .wrapping_add((a & b) ^ (a & c) ^ (b & c));
            (h, g, f, e) = (g, f, e, d.wrapping_add(first));
            (d, c, b, a) = (c, b, a, first.wrapping_add(second));
        }
        for (old, new) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *old = old.wrapping_add(new);
        }
    }
    let mut out = [0; 64];
    for (bytes, word) in out.chunks_exact_mut(8).zip(state) {
        bytes.copy_from_slice(&word.to_be_bytes());
    }
    out
}

/// In which order each round of BLAKE2b takes the words of a block; rounds 10 and 11 repeat the first two.
const ORDERS: [[usize; 16]; 10] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
    [14, 10, 4, 8, 9, 15, 13, 6, 1, 12, 0, 2, 11, 7, 5, 3],
    [11, 8, 12, 0, 5, 2, 15, 13, 10, 14, 3, 6, 7, 1, 9, 4],
    [7, 9, 3, 1, 13, 12, 11, 14, 2, 6, 5, 10, 4, 0, 15, 8],
    [9, 0, 5, 7, 2, 4, 10, 15, 14, 1, 11, 12, 6, 8, 3, 13],
    [2, 12, 6, 10, 0, 11, 8, 3, 4, 13, 7, 5, 15, 14, 1, 9],
    [12, 5, 1, 15, 14, 13, 4, 10, 0, 7, 6, 3, 9, 2, 8, 11],
    [13, 11, 7, 14, 12, 1, 3, 9, 5, 0, 15, 4, 8, 6, 2, 10],
    [6, 15, 14, 9, 11, 3, 0, 8, 12, 2, 13, 7, 1, 4, 10, 5],
    [10, 2, 8, 4, 7, 6, 1, 5, 15, 11, 9, 14, 3, 12, 13, 0],
];
/// Which four words each of a round's eight steps mixes: the columns, then the diagonals.
const STEPS: [[usize; 4]; 8] = [
    [0, 4, 8, 12],
    [1, 5, 9, 13],
    [2, 6, 10, 14],
    [3, 7, 11, 15],
    [0, 5, 10, 15],
    [1, 6, 11, 12],
    [2, 7, 8, 13],
    [3, 4, 9, 14],
];

/// BLAKE2b with 64 bytes of output and no key (RFC 7693).
fn blake2b(input: &[u8]) -> [u8; 64] {
    let mut state = START;
    state[0] ^= 0x0101_0040;
    // Even an empty input has one block, and the last block is never an empty extra one.
    let blocks = input.len().div_ceil(128).max(1);
    for number in 0..blocks {
        let part = &input[number * 128..input.len().min((number + 1) * 128)];
        let mut words = [0_u64; 16];
        for (word, bytes) in words.iter_mut().zip(part.chunks(8)) {
            *word = bytes.iter().rev().fold(0, |sum, byte| (sum << 8) | u64::from(*byte));
        }
        let mut v = [0_u64; 16];
        v[..8].copy_from_slice(&state);
        v[8..].copy_from_slice(&START);
        v[12] ^= (number * 128 + part.len()) as u64;
        if number + 1 == blocks {
            v[14] = !v[14];
        }
        for round in 0..12 {
            let order = ORDERS[round % 10];
            for (step, [a, b, c, d]) in STEPS.into_iter().enumerate() {
                v[a] = v[a].wrapping_add(v[b]).wrapping_add(words[order[2 * step]]);
                v[d] = (v[d] ^ v[a]).rotate_right(32);
                v[c] = v[c].wrapping_add(v[d]);
                v[b] = (v[b] ^ v[c]).rotate_right(24);
                v[a] = v[a].wrapping_add(v[b]).wrapping_add(words[order[2 * step + 1]]);
                v[d] = (v[d] ^ v[a]).rotate_right(16);
                v[c] = v[c].wrapping_add(v[d]);
                v[b] = (v[b] ^ v[c]).rotate_right(63);
            }
        }
        for (at, word) in state.iter_mut().enumerate() {
            *word ^= v[at] ^ v[at + 8];
        }
    }
    let mut out = [0; 64];
    for (bytes, word) in out.chunks_exact_mut(8).zip(state) {
        bytes.copy_from_slice(&word.to_le_bytes());
    }
    out
}

/// A number below 2^256: 64-bit limbs, the lowest first.
type Number = [u64; 4];

/// 2^255 - 19.
const PRIME: Number = [0xffff_ffff_ffff_ffed, u64::MAX, u64::MAX, 0x7fff_ffff_ffff_ffff];
/// How many points the group has that the base point makes.
const ORDER: Number = [0x5812_631a_5cf5_d3ed, 0x14de_f9de_a2f7_9cd6, 0, 0x1000_0000_0000_0000];

fn number(little_endian: &[u8; 32]) -> Number {
    let mut out = [0; 4];
    for (limb, bytes) in out.iter_mut().zip(little_endian.chunks_exact(8)) {
        *limb = bytes.iter().rev().fold(0, |sum, byte| (sum << 8) | u64::from(*byte));
    }
    out
}

fn less(a: &Number, b: &Number) -> bool {
    a.iter().rev().lt(b.iter().rev())
}

/// `value - by`, which must not be below zero.
fn subtract(value: &mut Number, by: &Number) {
    let mut borrow = false;
    for (limb, by) in value.iter_mut().zip(by) {
        let (once, first) = limb.overflowing_sub(*by);
        let (twice, second) = once.overflowing_sub(u64::from(borrow));
        *limb = twice;
        borrow = first || second;
    }
}

/// A number modulo 2^255 - 19, always the smallest one.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Field(Number);

impl Field {
    const ZERO: Self = Self([0; 4]);
    const ONE: Self = Self([1, 0, 0, 0]);

    fn small(value: u64) -> Self {
        Self([value, 0, 0, 0])
    }

    /// Any number below 2^256, which is less than three times the prime.
    fn reduced(mut value: Number) -> Self {
        while !less(&value, &PRIME) {
            subtract(&mut value, &PRIME);
        }
        Self(value)
    }

    fn plus(self, other: Self) -> Self {
        let mut out = [0; 4];
        let mut carry = 0;
        for ((limb, a), b) in out.iter_mut().zip(self.0).zip(other.0) {
            let sum = u128::from(a) + u128::from(b) + carry;
            *limb = sum as u64;
            carry = sum >> 64;
        }
        Self::reduced(out)
    }

    fn negative(self) -> Self {
        let mut out = PRIME;
        subtract(&mut out, &self.0);
        Self::reduced(out)
    }

    fn minus(self, other: Self) -> Self {
        self.plus(other.negative())
    }

    fn times(self, other: Self) -> Self {
        let mut wide = [0_u64; 8];
        for (at, a) in self.0.into_iter().enumerate() {
            let mut carry = 0;
            for (limb, b) in wide[at..].iter_mut().zip(other.0) {
                let sum = u128::from(a) * u128::from(b) + u128::from(*limb) + carry;
                *limb = sum as u64;
                carry = sum >> 64;
            }
            wide[at + 4] = carry as u64;
        }
        // 2^256 is 38 modulo the prime, so the upper half counts 38 times; what that carries over does so again.
        let (low, high) = wide.split_at(4);
        let mut out = [0; 4];
        let mut carry = 0;
        for ((limb, low), high) in out.iter_mut().zip(low).zip(high) {
            let sum = u128::from(*low) + 38 * u128::from(*high) + carry;
            *limb = sum as u64;
            carry = sum >> 64;
        }
        while carry > 0 {
            carry *= 38;
            for limb in &mut out {
                let sum = u128::from(*limb) + carry;
                *limb = sum as u64;
                carry = sum >> 64;
            }
        }
        Self::reduced(out)
    }

    fn power(self, exponent: Number) -> Self {
        let mut out = Self::ONE;
        for limb in exponent.into_iter().rev() {
            for bit in (0..64).rev() {
                out = out.times(out);
                if (limb >> bit) & 1 == 1 {
                    out = out.times(self);
                }
            }
        }
        out
    }

    /// `1 / self`, by Fermat: the power of the prime less 2.
    fn inverse(self) -> Self {
        self.power([0xffff_ffff_ffff_ffeb, u64::MAX, u64::MAX, 0x7fff_ffff_ffff_ffff])
    }

    /// A number whose square is this one, if there is one (RFC 8032 §5.1.3).
    fn root(self) -> Option<Self> {
        // The power (p + 3) / 8 is a root of this number or of its negative; 2 to the power (p - 1) / 4 is a root of -1.
        let first = self.power([0xffff_ffff_ffff_fffe, u64::MAX, u64::MAX, 0x0fff_ffff_ffff_ffff]);
        let turn = Self::small(2).power([0xffff_ffff_ffff_fffb, u64::MAX, u64::MAX, 0x1fff_ffff_ffff_ffff]);
        [first, first.times(turn)].into_iter().find(|root| root.times(*root) == self)
    }

    fn odd(self) -> bool {
        self.0[0] & 1 == 1
    }

    fn bytes(self) -> [u8; 32] {
        let mut out = [0; 32];
        for (bytes, limb) in out.chunks_exact_mut(8).zip(self.0) {
            bytes.copy_from_slice(&limb.to_le_bytes());
        }
        out
    }
}

/// The curve's constant, -121665 / 121666.
fn constant() -> Field {
    Field::small(121_665).negative().times(Field::small(121_666).inverse())
}

/// A point of the curve -x² + y² = 1 + d x² y², as x = X / Z, y = Y / Z and x y = T / Z.
#[derive(Clone, Copy)]
struct Point {
    x: Field,
    y: Field,
    z: Field,
    t: Field,
}

impl Point {
    const ZERO: Self = Self { x: Field::ZERO, y: Field::ONE, z: Field::ONE, t: Field::ZERO };

    /// Reads the 32 bytes of a point: y, and in the top bit whether x is odd. Only the one right spelling is read.
    fn read(bytes: &[u8; 32], d: Field) -> Option<Self> {
        let mut y = number(bytes);
        let odd = y[3] >> 63 == 1;
        y[3] &= u64::MAX >> 1;
        if !less(&y, &PRIME) {
            return None;
        }
        let y = Field(y);
        let square = y.times(y);
        let x = square.minus(Field::ONE).times(d.times(square).plus(Field::ONE).inverse()).root()?;
        if x == Field::ZERO && odd {
            return None;
        }
        let x = if x.odd() == odd { x } else { x.negative() };
        Some(Self { x, y, z: Field::ONE, t: x.times(y) })
    }

    /// The sum, by the formula that holds for all pairs of points, equal ones too (Hisil and others 2008).
    fn plus(self, other: Self, d: Field) -> Self {
        let a = self.y.minus(self.x).times(other.y.minus(other.x));
        let b = self.y.plus(self.x).times(other.y.plus(other.x));
        let c = self.t.times(d.plus(d)).times(other.t);
        let z = self.z.plus(self.z).times(other.z);
        let (e, f, g, h) = (b.minus(a), z.minus(c), z.plus(c), b.plus(a));
        Self { x: e.times(f), y: g.times(h), z: f.times(g), t: e.times(h) }
    }

    fn negative(self) -> Self {
        Self { x: self.x.negative(), t: self.t.negative(), ..self }
    }

    fn times(self, scalar: Number, d: Field) -> Self {
        let mut out = Self::ZERO;
        for limb in scalar.into_iter().rev() {
            for bit in (0..64).rev() {
                out = out.plus(out, d);
                if (limb >> bit) & 1 == 1 {
                    out = out.plus(self, d);
                }
            }
        }
        out
    }

    fn bytes(self) -> [u8; 32] {
        let inverse = self.z.inverse();
        let mut out = self.y.times(inverse).bytes();
        out[31] |= u8::from(self.x.times(inverse).odd()) << 7;
        out
    }
}

/// A 512-bit digest modulo the group's order.
fn scalar(digest: &[u8; 64]) -> Number {
    let mut out = [0; 4];
    for byte in digest.iter().rev() {
        for bit in (0..8).rev() {
            let mut carry = u64::from((byte >> bit) & 1);
            for limb in &mut out {
                let next = *limb >> 63;
                *limb = (*limb << 1) | carry;
                carry = next;
            }
            if !less(&out, &ORDER) {
                subtract(&mut out, &ORDER);
            }
        }
    }
    out
}

/// Whether `signature` is the Ed25519 signature of `message` by the owner of `key` (RFC 8032 §5.1.7).
fn ed25519(key: &[u8; 32], message: &[u8], signature: &[u8; 64]) -> bool {
    let d = constant();
    let (Some(commitment), Some(s)) = (signature.first_chunk::<32>(), signature.last_chunk::<32>()) else {
        return false;
    };
    let s = number(s);
    let (Some(owner), Some(first)) = (Point::read(key, d), Point::read(commitment, d)) else { return false };
    let small = |point: Point| point.times([8, 0, 0, 0], d).bytes() == Point::ZERO.bytes();
    if !less(&s, &ORDER) || small(owner) || small(first) {
        return false;
    }
    // The base point: y is 4 / 5, and x is even.
    let Some(base) = Point::read(&Field::small(4).times(Field::small(5).inverse()).bytes(), d) else { return false };
    let challenge = scalar(&sha512(&[commitment.as_slice(), key, message].concat()));
    let sum = base.times(s, d).plus(owner.negative().times(challenge, d), d);
    sum.bytes() == *commitment
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = include_str!("../../../fixtures/release/test-key.pub");
    const OTHER: &str = include_str!("../../../fixtures/release/other-key.pub");
    const FILE: &[u8] = include_bytes!("../../../fixtures/release/signed.txt");
    const SIGNATURE: &str = include_str!("../../../fixtures/release/signed.txt.minisig");
    const LEGACY: &str = include_str!("../../../fixtures/release/legacy.minisig");

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    /// The standards' digest of "abc", and one digest over those of every length up to 300, from Python's `hashlib`.
    #[test]
    fn the_hashes_give_the_known_answers_at_every_length() {
        let pattern: Vec<u8> = (0..300_usize).map(|at| (at % 251) as u8).collect();
        let every = |hash: fn(&[u8]) -> [u8; 64]| {
            let digests: Vec<u8> = (0..=300).flat_map(|length| hash(&pattern[..length])).collect();
            hex(&sha512(&digests))
        };
        assert_eq!(
            hex(&sha512(b"abc")),
            "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"
        );
        assert_eq!(
            hex(&blake2b(b"abc")),
            "ba80a53f981c4d0d6a2797b69f12f6e94c212f14685ac4b74b12bb6fdbffa2d17d87c5392aab792dc252d5de4533cc9518d38aa8dbf1925ab92386edd4009923"
        );
        assert_eq!(
            every(sha512),
            "da20b3b598f77f25e2e2d1941e345bfe16543f32378fbc8447fbb64f038964cea0808c9d450e5e83ac095f5656c102b2ff15a8e0501c7553a7afe1e0256b5e09"
        );
        assert_eq!(
            every(blake2b),
            "6ce8e00c76261c0d5e39d81afdefedc341063979a0e0b72e92dcf33f9c1a75cca7bd3316038f24e5544205899e507afc4f1ad09196887bf73e1848ec3fa8210d"
        );
    }

    #[test]
    fn the_real_minisigns_signature_is_taken_and_every_change_is_refused() {
        let key = PublicKey::read(KEY).unwrap();
        assert_eq!(key.number(), "0E537D3C91E46F25");
        assert_eq!(PublicKey::read(KEY.lines().nth(1).unwrap()), Ok(key));
        assert_eq!(key.verify(SIGNATURE, FILE), Ok("fconc test signature".to_owned()));

        let mut changed = FILE.to_vec();
        changed[0] ^= 1;
        assert!(key.verify(SIGNATURE, &changed).unwrap_err().contains("does not fit this file"));
        let comment = SIGNATURE.replace("fconc test", "fconc real");
        assert!(key.verify(&comment, FILE).unwrap_err().contains("trusted comment"));
        assert!(key.verify(LEGACY, FILE).unwrap_err().contains("older kind"));
        let other = PublicKey::read(OTHER).unwrap();
        assert!(other.verify(SIGNATURE, FILE).unwrap_err().contains("signed with key 0E537D3C91E46F25"));
        // The other key under this key's number.
        let posing = PublicKey { number: key.number, ..other };
        assert!(posing.verify(SIGNATURE, FILE).unwrap_err().contains("does not fit this file"));

        let lines: Vec<&str> = SIGNATURE.lines().collect();
        for text in ["", lines[1], &lines[..3].join("\n"), &SIGNATURE.replace("\ntrusted comment: ", "\ncomment: ")] {
            assert!(key.verify(text, FILE).is_err(), "{text}");
        }
        for text in ["", "RWQ", "RWQlb+SRPH1T", &KEY.replace("RWQ", "RUQ"), &format!("{KEY}one more line\n")] {
            assert!(PublicKey::read(text).is_err(), "{text}");
        }
    }

    /// Two spellings of one signature, and keys for which a signature would fit any file.
    #[test]
    fn only_the_one_right_spelling_counts() {
        let key = PublicKey::read(KEY).unwrap();
        let signed = base64(SIGNATURE.lines().nth(1).unwrap()).unwrap();
        let signature: [u8; 64] = signed[10..].try_into().unwrap();
        let digest = blake2b(FILE);
        assert!(ed25519(&key.point, &digest, &signature));

        // The scalar plus the group's order gives the same point.
        let mut s = number(signature.last_chunk().unwrap());
        let mut carry = 0;
        for (limb, by) in s.iter_mut().zip(ORDER) {
            let sum = u128::from(*limb) + u128::from(by) + carry;
            *limb = sum as u64;
            carry = sum >> 64;
        }
        let mut twice = signature;
        for (bytes, limb) in twice[32..].chunks_exact_mut(8).zip(s) {
            bytes.copy_from_slice(&limb.to_le_bytes());
        }
        assert_ne!(twice, signature);
        assert!(!ed25519(&key.point, &digest, &twice));

        // With the point zero as the key and as the commitment, and the scalar 0, the equation holds for any message.
        let zero = Point::ZERO.bytes();
        let mut empty = [0; 64];
        empty[..32].copy_from_slice(&zero);
        assert!(!ed25519(&zero, b"any message", &empty));
        // y = p + 1 is another spelling of y = 1, and y = 2 is on no point of the curve.
        let mut y = PRIME;
        y[0] += 1;
        assert!(Point::read(&Field(y).bytes(), constant()).is_none());
        assert!(Point::read(&Field::small(2).bytes(), constant()).is_none());
        assert!(Point::read(&zero, constant()).is_some());
    }
}
