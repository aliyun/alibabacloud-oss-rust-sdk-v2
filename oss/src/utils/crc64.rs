//! CRC-64/XZ checksum (ECMA-182 polynomial, bit-reversed) used by OSS to
//! verify data integrity of uploads and downloads (`x-oss-hash-crc64ecma`).
//!
//! Implements Mark Adler's CRC-64 algorithm, as used by xz. It provides an
//! incremental hasher ([`Crc64`]), a one-shot [`calc_crc64`], and
//! [`combine_crc64`] for merging the checksums of consecutive blocks (e.g.
//! multipart uploads).

/// ECMA-182 polynomial, bit-reversed.
const POLY: u64 = 0xc96c5795d7870f42;

/// Dimension of the GF(2) vectors (length of the CRC in bits).
const GF2_DIM: usize = 64;

/// Builds the single-byte CRC lookup table at compile time.
const fn make_table() -> [u64; 256] {
    let mut table = [0u64; 256];
    let mut n = 0;
    while n < 256 {
        let mut crc = n as u64;
        let mut k = 0;
        while k < 8 {
            crc = if crc & 1 != 0 {
                POLY ^ (crc >> 1)
            } else {
                crc >> 1
            };
            k += 1;
        }
        table[n] = crc;
        n += 1;
    }
    table
}

static TABLE: [u64; 256] = make_table();

/// Computes the CRC-64 of `data`, continuing from the running value `init`.
///
/// Pass `0` as `init` for a fresh checksum. The result matches the OSS
/// `x-oss-hash-crc64ecma` value (CRC-64/XZ). Feeding the previous result back
/// as `init` extends the checksum over more data.
///
/// # Examples
///
/// ```
/// use alibabacloud_oss_sdk_rust_v2::utils::calc_crc64;
///
/// assert_eq!(calc_crc64(0, b"123456789"), 0x995dc9bbdf1939fa);
/// ```
pub fn calc_crc64(init: u64, data: &[u8]) -> u64 {
    let mut crc = !init;
    for &byte in data {
        crc = TABLE[(crc as u8 ^ byte) as usize] ^ (crc >> 8);
    }
    !crc
}

/// An incremental CRC-64 hasher.
///
/// # Examples
///
/// ```
/// use alibabacloud_oss_sdk_rust_v2::utils::Crc64;
///
/// let mut crc = Crc64::new();
/// crc.update(b"12345");
/// crc.update(b"6789");
/// assert_eq!(crc.sum64(), 0x995dc9bbdf1939fa);
/// ```
#[derive(Clone, Debug)]
pub struct Crc64 {
    init: u64,
    crc: u64,
}

impl Crc64 {
    /// Creates a hasher starting from `0`.
    pub fn new() -> Self {
        Self::with_init(0)
    }

    /// Creates a hasher continuing from a previously computed checksum.
    pub fn with_init(init: u64) -> Self {
        Self { init, crc: init }
    }

    /// Adds more data to the running checksum.
    pub fn update(&mut self, data: &[u8]) {
        self.crc = calc_crc64(self.crc, data);
    }

    /// Returns the current CRC-64 value.
    pub fn sum64(&self) -> u64 {
        self.crc
    }

    /// Resets the hasher to its initial value.
    pub fn reset(&mut self) {
        self.crc = self.init;
    }
}

impl Default for Crc64 {
    fn default() -> Self {
        Self::new()
    }
}

/// Multiplies a GF(2) vector by a matrix.
fn gf2_matrix_times(mat: &[u64; GF2_DIM], mut vec: u64) -> u64 {
    let mut sum = 0u64;
    let mut i = 0;
    while vec != 0 {
        if vec & 1 != 0 {
            sum ^= mat[i];
        }
        vec >>= 1;
        i += 1;
    }
    sum
}

/// Squares a GF(2) matrix.
fn gf2_matrix_square(mat: &[u64; GF2_DIM]) -> [u64; GF2_DIM] {
    let mut square = [0u64; GF2_DIM];
    for n in 0..GF2_DIM {
        square[n] = gf2_matrix_times(mat, mat[n]);
    }
    square
}

/// Combines the CRC-64 of two consecutive blocks.
///
/// `crc1` is the checksum of the first block, `crc2` the checksum of the
/// second block (computed independently from `0`), and `len2` the byte length
/// of the second block. The result equals the checksum of the concatenation.
/// This is used to merge per-part checksums in multipart uploads.
///
/// # Examples
///
/// ```
/// use alibabacloud_oss_sdk_rust_v2::utils::{calc_crc64, combine_crc64};
///
/// let a: &[u8] = b"123456789";
/// let b: &[u8] = b"This is a test of the emergency broadcast system.";
/// let crc_a = calc_crc64(0, a);
/// let crc_b = calc_crc64(0, b);
/// let whole = calc_crc64(0, &[a, b].concat());
/// assert_eq!(combine_crc64(crc_a, crc_b, b.len() as u64), whole);
/// ```
pub fn combine_crc64(crc1: u64, crc2: u64, len2: u64) -> u64 {
    // Degenerate case: nothing to combine.
    if len2 == 0 {
        return crc1;
    }

    // Operator for one zero bit.
    let mut odd = [0u64; GF2_DIM];
    odd[0] = POLY;
    let mut row = 1u64;
    for slot in odd.iter_mut().skip(1) {
        *slot = row;
        row <<= 1;
    }

    // Operators for two and four zero bits.
    let mut even = gf2_matrix_square(&odd);
    let mut odd = gf2_matrix_square(&even);

    let mut crc1 = crc1;
    let mut len2 = len2;
    loop {
        // Operator for eight zero bits (one zero byte).
        even = gf2_matrix_square(&odd);
        if len2 & 1 != 0 {
            crc1 = gf2_matrix_times(&even, crc1);
        }
        len2 >>= 1;
        if len2 == 0 {
            break;
        }

        odd = gf2_matrix_square(&even);
        if len2 & 1 != 0 {
            crc1 = gf2_matrix_times(&odd, crc1);
        }
        len2 >>= 1;
        if len2 == 0 {
            break;
        }
    }

    crc1 ^ crc2
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART1: &[u8] = b"123456789";
    const PART2: &[u8] = b"This is a test of the emergency broadcast system.";

    #[test]
    fn test_calc_crc64_known_vectors() {
        assert_eq!(calc_crc64(0, PART1), 0x995dc9bbdf1939fa);
        assert_eq!(calc_crc64(0, PART2), 0x27db187fc15bbc72);
    }

    #[test]
    fn test_calc_crc64_empty() {
        assert_eq!(calc_crc64(0, b""), 0);
    }

    #[test]
    fn test_combine_crc64() {
        let sum1 = calc_crc64(0, PART1);
        let sum2 = calc_crc64(0, PART2);
        let whole = calc_crc64(0, &[PART1, PART2].concat());
        assert_eq!(combine_crc64(sum1, sum2, PART2.len() as u64), whole);
    }

    #[test]
    fn test_combine_crc64_zero_len() {
        let sum1 = calc_crc64(0, PART1);
        assert_eq!(combine_crc64(sum1, 0x1234, 0), sum1);
    }

    #[test]
    fn test_incremental_init() {
        let sum1 = calc_crc64(0, PART1);
        let whole = calc_crc64(0, &[PART1, PART2].concat());
        // Continuing from the first part's checksum yields the whole checksum.
        assert_eq!(calc_crc64(sum1, PART2), whole);
    }

    #[test]
    fn test_hasher_matches_one_shot() {
        let mut crc = Crc64::new();
        crc.update(PART1);
        crc.update(PART2);
        assert_eq!(crc.sum64(), calc_crc64(0, &[PART1, PART2].concat()));
    }

    #[test]
    fn test_hasher_reset() {
        let sum1 = calc_crc64(0, PART1);
        let whole = calc_crc64(sum1, PART2);

        let mut crc = Crc64::with_init(sum1);
        crc.update(PART1);
        assert_ne!(crc.sum64(), whole);
        crc.reset();
        crc.update(PART2);
        assert_eq!(crc.sum64(), whole);
    }
}
