//! Minimal tailor-made MD5 hasher for AoC use.
//!
//! Only a one-shot [`digest`] is provided, since every puzzle using md5 hashes a short,
//! fully-known input message. Messages that fits a single block (up to 55 bytes, which covers all
//! puzzle inputs) take a fast path that builds the padded block on the stack.

const INIT: [u32; 4] = [0x6745_2301, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476];

/// Per step additive constants: `floor(2^32 * abs(sin(i + 1)))`.
const K: [u32; 64] = [
    0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee, 0xf57c0faf, 0x4787c62a, 0xa8304613, 0xfd469501,
    0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be, 0x6b901122, 0xfd987193, 0xa679438e, 0x49b40821,
    0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa, 0xd62f105d, 0x02441453, 0xd8a1e681, 0xe7d3fbc8,
    0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed, 0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a,
    0xfffa3942, 0x8771f681, 0x6d9d6122, 0xfde5380c, 0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70,
    0x289b7ec6, 0xeaa127fa, 0xd4ef3085, 0x04881d05, 0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665,
    0xf4292244, 0x432aff97, 0xab9423a7, 0xfc93a039, 0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
    0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1, 0xf7537e82, 0xbd3af235, 0x2ad7d2bb, 0xeb86d391,
];

/// Rotation amounts for the four rounds.
const S: [[u32; 4]; 4] = [
    [7, 12, 17, 22],
    [5, 9, 14, 20],
    [4, 11, 16, 23],
    [6, 10, 15, 21],
];

/// Applies the MD5 compression function to `state` with one 64-byte block give as 16 words.
#[inline(always)]
fn compress(state: &mut [u32; 4], m: &[u32; 16]) {
    let [mut a, mut b, mut c, mut d] = *state;

    // One step: a = b + rotl(a + f + K[i] + m[g], s). The caller rotates the roles of a..d.
    macro_rules! step {
        ($a:ident, $b:ident, $c:ident, $d:ident, $f:expr, $i:expr, $g:expr, $s:expr) => {
            $a = $b.wrapping_add(
                $a.wrapping_add($f($b, $c, $d))
                    .wrapping_add(K[$i])
                    .wrapping_add(m[$g])
                    .rotate_left($s),
            );
        };
    }
    // Four steps with the a/b/c/d roles rotating, for one group of rotation amounts.
    macro_rules! quad {
        ($f:expr, $i:expr, $round:expr, $g:expr) => {
            step!(a, b, c, d, $f, $i, $g[0], S[$round][0]);
            step!(d, a, b, c, $f, $i + 1, $g[1], S[$round][1]);
            step!(c, d, a, b, $f, $i + 2, $g[2], S[$round][2]);
            step!(b, c, d, a, $f, $i + 3, $g[3], S[$round][3]);
        };
    }

    let f = |x: u32, y: u32, z: u32| (x & y) | (!x & z);
    let g = |x: u32, y: u32, z: u32| (x & z) | (y & !z);
    let h = |x: u32, y: u32, z: u32| x ^ y ^ z;
    let i = |x: u32, y: u32, z: u32| y ^ (x | !z);

    quad!(f, 0, 0, [0, 1, 2, 3]);
    quad!(f, 4, 0, [4, 5, 6, 7]);
    quad!(f, 8, 0, [8, 9, 10, 11]);
    quad!(f, 12, 0, [12, 13, 14, 15]);

    quad!(g, 16, 1, [1, 6, 11, 0]);
    quad!(g, 20, 1, [5, 10, 15, 4]);
    quad!(g, 24, 1, [9, 14, 3, 8]);
    quad!(g, 28, 1, [13, 2, 7, 12]);

    quad!(h, 32, 2, [5, 8, 11, 14]);
    quad!(h, 36, 2, [1, 4, 7, 10]);
    quad!(h, 40, 2, [13, 0, 3, 6]);
    quad!(h, 44, 2, [9, 12, 15, 2]);

    quad!(i, 48, 3, [0, 7, 14, 5]);
    quad!(i, 52, 3, [12, 3, 10, 1]);
    quad!(i, 56, 3, [8, 15, 6, 13]);
    quad!(i, 60, 3, [4, 11, 2, 9]);

    state[0] = state[0].wrapping_add(a);
    state[1] = state[1].wrapping_add(b);
    state[2] = state[2].wrapping_add(c);
    state[3] = state[3].wrapping_add(d);
}

/// Reads a 64-byte block as 16 little-endian words.
#[inline(always)]
fn words(block: &[u8; 64]) -> [u32; 16] {
    let mut m = [0u32; 16];
    let (chunks, _) = block.as_chunks::<4>();
    for (w, chunk) in m.iter_mut().zip(chunks) {
        *w = u32::from_le_bytes(*chunk);
    }
    m
}

/// Serializes the state as the 16-byte digest.
#[inline(always)]
fn finish(state: [u32; 4]) -> [u8; 16] {
    let mut out = [0u8; 16];
    let (out_words, _) = out.as_chunks_mut::<4>();
    for (bytes, word) in out_words.iter_mut().zip(state) {
        *bytes = word.to_le_bytes();
    }
    out
}

/// Computes the MD5 digest of `data`.
pub fn digest(data: &[u8]) -> [u8; 16] {
    let mut state = INIT;
    let bit_len = (data.len() as u64).wrapping_mul(8);

    // Fast path: message, 0x80 marker and length all fit in a single block.
    if data.len() < 56 {
        let mut block = [0u8; 64];
        block[..data.len()].copy_from_slice(data);
        block[data.len()] = 0x80;
        let mut m = words(&block);
        m[14] = bit_len as u32;
        m[15] = (bit_len >> 32) as u32;
        compress(&mut state, &m);
        return finish(state);
    }
    let (blocks, rest) = data.as_chunks::<64>();
    for block in blocks {
        compress(&mut state, &words(block));
    }

    // Final block(s): remainder, 0x80 marker, zero padding and the 64-bit length.
    let mut tail = [0u8; 128];
    tail[..rest.len()].copy_from_slice(rest);
    tail[rest.len()] = 0x80;
    let tail_len = if rest.len() < 56 { 64 } else { 128 };
    tail[tail_len - 8..tail_len].copy_from_slice(&bit_len.to_le_bytes());
    let (tail_blocks, _) = tail[..tail_len].as_chunks::<64>();
    for block in tail_blocks {
        compress(&mut state, &words(block));
    }
    finish(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    /// RFC 1321 appendix A.5 test vectors
    #[test]
    fn rfc1321_test() {
        let vectors = [
            ("", "d41d8cd98f00b204e9800998ecf8427e"),
            ("a", "0cc175b9c0f1b6a831c399e269772661"),
            ("abc", "900150983cd24fb0d6963f7d28e17f72"),
            ("message digest", "f96b697d7cb7938d525a2f31aaf161d0"),
            (
                "abcdefghijklmnopqrstuvwxyz",
                "c3fcd3d76192e4007dfb496cca67e13b",
            ),
            (
                "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789",
                "d174ab98d277d9f5a5611c2c9f419d9f",
            ),
            (
                "12345678901234567890123456789012345678901234567890123456789012345678901234567890",
                "57edf4a22be3c955ac49da2e2107b67a",
            ),
        ];
        for (input, expected) in vectors {
            assert_eq!(hex(&digest(input.as_bytes())), expected, "input {input:?}");
        }
    }

    /// Lengths around the one-block / two-block padding boundaries.
    #[test]
    fn padding_boundaries() {
        // md5 of "a" repeated n times
        let vectors = [
            (55, "ef1772b6dff9a122358552954ad0df65"),
            (56, "3b0c8ac703f828b04c6c197006d17218"),
            (63, "b06521f39153d618550606be297466d5"),
            (64, "014842d480b571495a4a0363793f7367"),
            (65, "c743a45e0d2e6a95cb859adae0248435"),
        ];
        for (n, expected) in vectors {
            assert_eq!(hex(&digest(&vec![b'a'; n])), expected, "length {n}");
        }
    }
}
