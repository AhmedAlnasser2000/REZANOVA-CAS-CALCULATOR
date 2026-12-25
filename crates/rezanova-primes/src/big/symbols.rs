// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The Jacobi and Kronecker symbols. Neither is metered: each loop is bounded by the bit length of n.

use rezanova_bigint::BigInt;

use crate::word::prime::jacobi64;

/// The Jacobi symbol (a/n), or `None` unless n is odd and positive.
pub fn jacobi(a: &BigInt, n: &BigInt) -> Option<i8> {
    (n.is_positive() && n.is_odd()).then(|| jacobi_odd(a, n))
}

/// The Kronecker symbol (a/n), for any a and n, as PARI's `kronecker` defines it: (a/0) is 1 if a = ±1 and 0
/// otherwise; (a/−1) is −1 if a < 0 and 1 otherwise; (a/2) is 0 for even a, 1 if a ≡ ±1 (mod 8) and −1 if
/// a ≡ ±3 (mod 8); and the symbol is completely multiplicative in n.
pub fn kronecker(a: &BigInt, n: &BigInt) -> i8 {
    let Some(twos) = n.trailing_zeros() else {
        return i8::from(a.abs().is_one());
    };
    if twos > 0 && a.is_even() {
        return 0;
    }
    let mut sign = 1;
    if n.is_negative() && a.is_negative() {
        sign = -sign;
    }
    // (2^k's sign is already counted.) (a/2) is the same for a and −a, so |a| mod 8 decides it.
    if twos % 2 == 1 && matches!(low_three_bits(&a.abs()), 3 | 5) {
        sign = -sign;
    }
    sign * jacobi_odd(a, &n.abs().shr_floor(twos))
}

/// (a/n) for odd n > 0, by the binary method with reciprocity.
///
/// (−1/n) takes a's sign out. Each pass then holds (a/m) with a < m and m odd: it drops a's factors of 2 by
/// (2/m), swaps the two odd numbers by reciprocity and reduces, to (m mod a'/a'). Once m fits a machine word, the
/// word symbol finishes.
fn jacobi_odd(a: &BigInt, n: &BigInt) -> i8 {
    let mut sign = 1;
    if a.is_negative() && low_three_bits(n) % 4 == 3 {
        sign = -sign;
    }
    let (mut a, mut m) = (&a.abs() % n, n.clone());
    // As a' ≤ a < m, two passes take m to at most m mod a', which is below m/2: below 2·bits(n) passes.
    for _ in 0..2 * n.bit_len() {
        // a < m, so a fits a word whenever m does.
        if let (Some(a), Some(m)) = (a.to_u64(), m.to_u64()) {
            return sign * jacobi64(a, m) as i8;
        }
        // a = 0 with m above a word: gcd = m > 1.
        let Some(z) = a.trailing_zeros() else {
            break;
        };
        a = a.shr_floor(z);
        let m8 = low_three_bits(&m);
        if z % 2 == 1 && (m8 == 3 || m8 == 5) {
            sign = -sign;
        }
        if m8 % 4 == 3 && low_three_bits(&a) % 4 == 3 {
            sign = -sign;
        }
        (a, m) = (&m % &a, a);
    }
    0
}

/// x mod 8, for x ≥ 0.
fn low_three_bits(x: &BigInt) -> u8 {
    // The remainder is below 8, so it always converts.
    (x % &BigInt::from(8)).to_u64().map_or(0, |r| r as u8)
}

#[cfg(test)]
mod tests {
    use rezanova_bigint::BigInt;

    use super::jacobi;
    use crate::rng::Stream;
    use crate::word::prime;

    #[test]
    fn jacobi_matches_word() {
        let mut stream = Stream::new(&[0x776f_7264], 0, 0);
        let mut seen = [0; 3];
        for _ in 0..10_000 {
            // Every size up to 64 bits, for both arguments.
            let n = (stream.next_u64() >> stream.below(64)) | 1;
            let a = stream.next_u64() >> stream.below(64);
            let unsigned = prime::jacobi64(a, n);
            assert_eq!(
                jacobi(&BigInt::from(a), &BigInt::from(n)).map(i32::from),
                Some(unsigned),
                "({a}/{n})"
            );
            // A negative numerator, against the word symbol of its residue.
            let negated = -BigInt::from(a);
            assert_eq!(
                jacobi(&negated, &BigInt::from(n)).map(i32::from),
                Some(prime::jacobi64((n - a % n) % n, n)),
                "({negated}/{n})"
            );
            seen[(unsigned + 1) as usize] += 1;
        }
        assert!(seen.iter().all(|&count| count > 1000), "{seen:?}");
    }
}
