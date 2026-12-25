// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Deterministic randomness: ChaCha12 streams keyed by the input, a stage number and an attempt index
//! (PRIMES1 §2.3).
//!
//! There is no global state and no entropy source: every randomized step takes its [`Stream`] explicitly, so it
//! makes the same choices natively and in WebAssembly. The streams are for reproducible search, not for secrets.

/// ChaCha's constant words, "expand 32-byte k".
const CONSTANTS: [u32; 4] = [0x6170_7865, 0x3320_646e, 0x7962_2d32, 0x6b20_6574];
/// The round count of every [`Stream`].
const STREAM_ROUNDS: u32 = 12;
/// The starting value of the key fold.
const KEY_SEED: u64 = 0x5EED_0000_0001_0001;
/// The bound on the rejection loop of [`Stream::below`]: each draw is rejected with probability below 1/2.
const MAX_REJECTIONS: u32 = 128;

/// One ChaCha block: state words 0–3 are the constants, 4–11 the key, 12–13 the block counter and 14–15 the
/// nonce, both low word first. `rounds` is even (8, 12 or 20); an odd count is rounded down.
pub fn chacha_block(key: &[u32; 8], counter: u64, nonce: u64, rounds: u32) -> [u32; 16] {
    let mut input = [0u32; 16];
    input[..4].copy_from_slice(&CONSTANTS);
    input[4..12].copy_from_slice(key);
    input[12] = counter as u32;
    input[13] = (counter >> 32) as u32;
    input[14] = nonce as u32;
    input[15] = (nonce >> 32) as u32;

    let mut x = input;
    for _ in 0..rounds / 2 {
        // Columns, then diagonals.
        quarter_round(&mut x, 0, 4, 8, 12);
        quarter_round(&mut x, 1, 5, 9, 13);
        quarter_round(&mut x, 2, 6, 10, 14);
        quarter_round(&mut x, 3, 7, 11, 15);
        quarter_round(&mut x, 0, 5, 10, 15);
        quarter_round(&mut x, 1, 6, 11, 12);
        quarter_round(&mut x, 2, 7, 8, 13);
        quarter_round(&mut x, 3, 4, 9, 14);
    }
    for (word, start) in x.iter_mut().zip(input) {
        *word = word.wrapping_add(start);
    }
    x
}

fn quarter_round(x: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize) {
    x[a] = x[a].wrapping_add(x[b]);
    x[d] = (x[d] ^ x[a]).rotate_left(16);
    x[c] = x[c].wrapping_add(x[d]);
    x[b] = (x[b] ^ x[c]).rotate_left(12);
    x[a] = x[a].wrapping_add(x[b]);
    x[d] = (x[d] ^ x[a]).rotate_left(8);
    x[c] = x[c].wrapping_add(x[d]);
    x[b] = (x[b] ^ x[c]).rotate_left(7);
}

/// The SplitMix64 step: adds the golden gamma to `acc`, then mixes.
fn splitmix64(acc: u64) -> u64 {
    let mut z = acc.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// A deterministic ChaCha12 stream of 64-bit values.
#[derive(Clone, Debug)]
pub struct Stream {
    key: [u32; 8],
    nonce: u64,
    /// The index of the next block to generate.
    counter: u64,
    block: [u32; 16],
    /// Words of `block` already given out; 16 means a refill is due.
    used: usize,
}

impl Stream {
    /// The stream for `input` (the words of the number being worked on), a `stage` number naming the step that
    /// draws from it, and the `attempt` index, which is the ChaCha nonce.
    pub fn new(input: &[u64], stage: u32, attempt: u64) -> Stream {
        let header = [input.len() as u64, u64::from(stage)];
        let mut acc = header
            .iter()
            .chain(input)
            .fold(KEY_SEED, |acc, &word| splitmix64(acc ^ word));
        let mut key = [0u32; 8];
        for pair in key.as_chunks_mut::<2>().0 {
            acc = splitmix64(acc);
            pair[0] = acc as u32;
            pair[1] = (acc >> 32) as u32;
        }
        Stream {
            key,
            nonce: attempt,
            counter: 0,
            block: [0; 16],
            used: 16,
        }
    }

    /// The next 64-bit value: two output words, low half first.
    pub fn next_u64(&mut self) -> u64 {
        if self.used >= 16 {
            self.block = chacha_block(&self.key, self.counter, self.nonce, STREAM_ROUNDS);
            self.counter = self.counter.wrapping_add(1);
            self.used = 0;
        }
        let low = u64::from(self.block[self.used]);
        let high = u64::from(self.block[self.used + 1]);
        self.used += 2;
        low | (high << 32)
    }

    /// A uniform value below `bound`, by Lemire's nearly divisionless method. `bound` must be at least 1; a zero
    /// bound gives 0.
    ///
    /// The rejection loop stops after 128 redraws, which happens with probability below 2^-128. The last draw is then
    /// used as it is: the value is still below `bound`, very slightly biased.
    pub fn below(&mut self, bound: u64) -> u64 {
        let mut m = u128::from(self.next_u64()) * u128::from(bound);
        if (m as u64) < bound {
            // Here `bound > 0`, so the remainder is defined: it is 2^64 mod `bound`.
            let threshold = bound.wrapping_neg() % bound;
            for _ in 0..MAX_REJECTIONS {
                if (m as u64) >= threshold {
                    break;
                }
                m = u128::from(self.next_u64()) * u128::from(bound);
            }
        }
        (m >> 64) as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first(input: &[u64], stage: u32, attempt: u64) -> [u64; 64] {
        let mut s = Stream::new(input, stage, attempt);
        core::array::from_fn(|_| s.next_u64())
    }

    #[test]
    fn chacha20_rfc8439_block() {
        // RFC 8439 §2.3.2: key bytes 00..1f; the RFC's state words 12–15 are our counter and nonce.
        let key: [u32; 8] = core::array::from_fn(|i| {
            let b = 4 * i as u8;
            u32::from_le_bytes([b, b + 1, b + 2, b + 3])
        });
        let out = chacha_block(&key, 0x0900_0000_0000_0001, 0x0000_0000_4a00_0000, 20);
        assert_eq!(
            out,
            [
                0xe4e7f110, 0x15593bd1, 0x1fdd0f50, 0xc47120a3, 0xc7f4d1c7, 0x0368c033, 0x9aaa2204, 0x4e6cd4c3,
                0x466482d2, 0x09aa9f07, 0x05d7c214, 0xa2028bd9, 0xd19c12b5, 0xb94e16de, 0xe883d0cb, 0x4e3c50a2,
            ]
        );
    }

    #[test]
    fn stream_is_deterministic() {
        let base = first(&[1, 2, 3], 4, 5);
        assert_eq!(base, first(&[1, 2, 3], 4, 5));
        assert_ne!(base[0], first(&[1, 2, 3], 6, 5)[0]);
        assert_ne!(base[0], first(&[1, 2, 3], 4, 6)[0]);
        assert_ne!(base[0], first(&[1, 2], 4, 5)[0]);
    }

    #[test]
    fn stream_matches_the_reference_values() {
        // Computed by a separate implementation of the derivation; values 7 to 9 cross the first block boundary.
        let out = first(&[1, 2, 3], 4, 5);
        assert_eq!(
            [out[0], out[1], out[7], out[8], out[9]],
            [
                0x0430_53ff_066c_c827,
                0xc3b5_a589_9ccf_312f,
                0x018b_4ed2_6d01_7e77,
                0xa550_b35b_8bc7_b31c,
                0x48eb_c3c3_d15a_caaf,
            ]
        );
    }

    #[test]
    fn below_is_in_range() {
        let mut s = Stream::new(&[7], 0, 0);
        assert_eq!(s.below(0), 0);
        for bound in [1, 3, (1u64 << 63) + 1] {
            for _ in 0..10_000 {
                assert!(s.below(bound) < bound);
            }
        }
    }

    #[test]
    fn below_rejects_as_lemire_does() {
        // About half of all draws are rejected at this bound, so the oracle and `below` must agree on each one.
        let bound = (1u64 << 63) + 1;
        let threshold = ((1u128 << 64) % u128::from(bound)) as u64;
        let mut stream = Stream::new(&[7], 2, 0);
        let mut oracle = stream.clone();
        for _ in 0..500 {
            let product = loop {
                let product = u128::from(oracle.next_u64()) * u128::from(bound);
                if product as u64 >= threshold {
                    break product;
                }
            };
            assert_eq!(stream.below(bound), (product >> 64) as u64);
            assert_eq!(stream.clone().next_u64(), oracle.clone().next_u64());
        }
    }

    #[test]
    fn below_reaches_every_residue() {
        let mut s = Stream::new(&[7], 1, 0);
        let mut seen = [false; 3];
        for _ in 0..100 {
            seen[s.below(3) as usize] = true;
        }
        assert_eq!(seen, [true; 3]);
    }
}
