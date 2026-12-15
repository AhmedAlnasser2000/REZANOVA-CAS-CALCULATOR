// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! X1b (X1 specification §2): polynomials over Z, the Chinese remaindering trees and the integer-only bounds, against
//! schoolbook products, word remainders and exact powers. The large sets run optimized in `npm run test:rust-core`.

mod support;

use rezanova_bigint::BigInt;
use rezanova_graph::exact::bounds::{FRAC, bits, hadamard, log2_lower, log2_upper};
use rezanova_graph::exact::crt::{Combine, Moduli, symmetric};
use rezanova_graph::exact::field::{Fp31, PrimeField};
use rezanova_graph::exact::primes::fourier_primes;
use rezanova_graph::exact::zpoly::{self, ZPoly};
use support::{LARGE, Rng, SMALL};

/// A random integer of `lo..=hi` bits with a random sign.
fn big(rng: &mut Rng, lo: u64, hi: u64) -> BigInt {
    let k = lo + rng.below(hi - lo + 1);
    rng.big(k)
}

/// A number below `n` (any `n ≥ 1`).
fn below(rng: &mut Rng, n: u64) -> u64 {
    rng.below(n)
}

/// A polynomial of degree exactly `d` with coefficients of up to `bits` bits and random signs.
fn zpoly(rng: &mut Rng, d: usize, bits: u64) -> ZPoly {
    let mut a: ZPoly = (0..=d).map(|_| big(rng, 0, bits)).collect();
    while a[d].is_zero() {
        a[d] = big(rng, 1, bits.max(1));
    }
    a
}

fn schoolbook(a: &[BigInt], b: &[BigInt]) -> ZPoly {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut c = vec![BigInt::ZERO; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            c[i + j] = &c[i + j] + &(x * y);
        }
    }
    zpoly::trim(&mut c);
    c
}

fn products(count: usize, seed: u64) {
    let mut rng = Rng::new(seed);
    for _ in 0..count {
        let (da, db) = (rng.below(40) as usize, rng.below(40) as usize);
        let bits = [1u64, 8, 64, 300, 2_000][rng.below(5) as usize];
        let bb = 1 + below(&mut rng, bits);
        let (a, b) = (zpoly(&mut rng, da, bits), zpoly(&mut rng, db, bb));
        assert_eq!(
            zpoly::mul(&a, &b),
            schoolbook(&a, &b),
            "degrees {da}, {db}, {bits} bits"
        );
    }
    // Zero, constants, and coefficients at the edge of the slot width.
    assert!(zpoly::mul(&[], &[BigInt::ONE]).is_empty());
    let big = BigInt::ONE.shl(1000) - BigInt::ONE;
    let a = vec![big.clone(), -&big, big.clone()];
    assert_eq!(zpoly::mul(&a, &a), schoolbook(&a, &a));
    let a = vec![-&big; 30];
    assert_eq!(zpoly::mul(&a, &a), schoolbook(&a, &a));
}

#[test]
fn kronecker_products_are_schoolbook_products() {
    products(SMALL / 10, 0x581b_0001);
}

#[test]
#[ignore = "large set: runs optimized in npm run test:rust-core"]
fn kronecker_products_are_schoolbook_products_large() {
    products(LARGE / 50, 0x581b_0002);
}

#[test]
fn contents_primitive_parts_and_the_rest() {
    let mut rng = Rng::new(0x581b_0003);
    for _ in 0..SMALL / 5 {
        let d = rng.below(12) as usize;
        let k = big(&mut rng, 1, 100);
        let a: ZPoly = zpoly(&mut rng, d, 200).iter().map(|c| c * &k).collect();
        let (u, pp) = zpoly::primitive(&a);
        assert_eq!(zpoly::scale(&pp, &u), a, "a = u·pp");
        assert!(zpoly::content(&pp).is_one(), "pp is primitive");
        assert!(pp[d].signum() > 0, "pp has a positive leading coefficient");
        assert_eq!(u.abs(), zpoly::content(&a));
        // derivative, sums, norms and reduction against the definitions
        let da: ZPoly = {
            let mut v: ZPoly = (1..a.len()).map(|i| &a[i] * &BigInt::from(i as u64)).collect();
            zpoly::trim(&mut v);
            v
        };
        assert_eq!(zpoly::derivative(&a), da);
        let db = below(&mut rng, 12) as usize;
        let b = zpoly(&mut rng, db, 50);
        let s = zpoly::add(&a, &b);
        assert_eq!(zpoly::sub(&s, &b), a);
        let f = Fp31::new(2_013_265_921);
        for (c, e) in a.iter().zip(zpoly::reduce(&f, &a)) {
            assert_eq!(f.value(e), c.rem_euclid_u64(2_013_265_921).unwrap());
        }
        let n1 = a.iter().fold(BigInt::ZERO, |s, c| s + c.abs());
        assert_eq!(zpoly::norm1(&a), n1);
        assert_eq!(zpoly::norm2_squared(&a), a.iter().fold(BigInt::ZERO, |s, c| s + c * c));
        assert!(a.iter().all(|c| c.abs() <= zpoly::norm_inf(&a)));
    }
    assert_eq!(zpoly::primitive(&[]), (BigInt::ZERO, Vec::new()));
    assert!(zpoly::content(&[]).is_zero());
    let mut z = vec![BigInt::ONE, BigInt::ZERO, BigInt::ZERO];
    zpoly::trim(&mut z);
    assert_eq!(z.len(), 1);
}

/// Primes for the trees: Fourier primes and a few small ones.
/// Prime sets: one, a few, whole and partial blocks of the matrix conversions (31-bit), 62-bit and mixed (the tree only).
fn prime_sets() -> Vec<Vec<u64>> {
    let f = fourier_primes(31, 11, 600);
    let w = fourier_primes(62, 11, 70);
    let mut mixed = f[..40].to_vec();
    mixed.extend(&w[..5]);
    vec![
        f[..1].to_vec(),
        f[..2].to_vec(),
        f[..3].to_vec(),
        f[..7].to_vec(),
        f[..64].to_vec(),
        f[..65].to_vec(),
        f[..130].to_vec(),
        f[..300].to_vec(),
        f.clone(),
        vec![3, 5, 7, 11, 13],
        w,
        mixed,
    ]
}

fn trees(rounds: usize, seed: u64) {
    let mut rng = Rng::new(seed);
    for primes in prime_sets() {
        let m = Moduli::new(&primes);
        let product = primes.iter().fold(BigInt::ONE, |s, &p| s * BigInt::from(p));
        assert_eq!(m.product(), &product);
        let half = product.shr_floor(1);
        for _ in 0..rounds {
            // Any integer reduces like its word remainders.
            let x = big(&mut rng, 1, product.bit_len() + 40);
            let r = m.reduce(&x);
            for (&ri, &p) in r.iter().zip(&primes) {
                assert_eq!(ri, x.rem_euclid_u64(p).unwrap());
            }
            // Values in the symmetric range come back.
            let y = big(&mut rng, 1, product.bit_len());
            let y = if y.abs() > half {
                y.checked_div_rem_euclid(&product).unwrap().1 - &product
            } else {
                y
            };
            let y = if y.abs() > half { y + &product } else { y };
            assert_eq!(m.reconstruct(&m.reduce(&y)), y, "{} primes", primes.len());
        }
        for edge in [BigInt::ZERO, BigInt::ONE, -BigInt::ONE, half.clone(), -&half] {
            assert_eq!(m.reconstruct(&m.reduce(&edge)), edge);
        }
    }
}

#[test]
fn trees_reduce_and_reconstruct() {
    trees(20, 0x581b_0004);
}

#[test]
#[ignore = "large set: runs optimized in npm run test:rust-core"]
fn trees_reduce_and_reconstruct_large() {
    trees(1_000, 0x581b_0005);
}

#[test]
fn batches_combine() {
    let mut rng = Rng::new(0x581b_0006);
    let f = fourier_primes(31, 11, 40);
    for _ in 0..SMALL / 5 {
        let k = 1 + rng.below(20) as usize;
        let kb = 1 + below(&mut rng, 19) as usize;
        let (a, b) = (&f[..k], &f[k..k + kb]);
        let m = a.iter().fold(BigInt::ONE, |s, &p| s * BigInt::from(p));
        let n = b.iter().fold(BigInt::ONE, |s, &p| s * BigInt::from(p));
        // x in the symmetric range of m (as the candidates are), y anything
        let x = symmetric(
            big(&mut rng, 1, m.bit_len() + 5).checked_div_rem_euclid(&m).unwrap().1,
            &m,
        );
        let y = big(&mut rng, 1, n.bit_len() + 5);
        let step = Combine::new(&m, &n);
        let z = step.apply(&x, &y);
        assert_eq!(step.product(), &(&m * &n));
        assert!(((&z - &x).checked_div_rem_euclid(&m).unwrap().1).is_zero());
        assert!(((&z - &y).checked_div_rem_euclid(&n).unwrap().1).is_zero());
        assert!(z.abs().shl(1) <= &m * &n, "symmetric range");
    }
}

#[test]
fn logarithms_bracket_the_truth() {
    let mut rng = Rng::new(0x581b_0007);
    let mut values: Vec<BigInt> = (0..SMALL / 5)
        .map(|_| big(&mut rng, 1, 190))
        .filter(|x| !x.is_zero())
        .collect();
    for k in [0u64, 1, 2, 31, 62, 63, 64, 65, 127, 128, 189] {
        let p = BigInt::ONE.shl(k);
        values.extend([
            p.clone(),
            &p + &BigInt::ONE,
            &p - &BigInt::ONE,
            BigInt::from(3u64).pow(k / 2 + 1),
        ]);
    }
    for x in values.iter().filter(|x| !x.is_zero()) {
        let (lo, up) = (log2_lower(x), log2_upper(x));
        assert!(lo <= up && up - lo <= 64, "{x:?}: a tight bracket ({lo}, {up})");
        // Exactly at 8 fractional bits: e = ⌊256·log₂|x|⌋ = bit_len(|x|^256) − 1.
        let t = x.abs().pow(256);
        let e = t.bit_len() - 1;
        let exact_power = t == BigInt::ONE.shl(e);
        assert!(lo >> (FRAC - 8) <= e, "{x:?}: the lower bound is below");
        let up8 = up.div_ceil(1 << (FRAC - 8));
        assert!(up8 >= e + u64::from(!exact_power), "{x:?}: the upper bound is above");
        // Whole bits from the upper bound cover the number (the prime counts rest on this): log2_upper > log₂|x|.
        assert!(bits(up) >= x.bit_len(), "{x:?}: bits({up}) covers {} bits", x.bit_len());
    }
    // Hadamard's bound for ‖a‖₂^r‖b‖₂^s: never below the true logarithm (checked exactly for small powers).
    for _ in 0..50 {
        let na = big(&mut rng, 1, 80).abs() + BigInt::ONE;
        let nb = big(&mut rng, 1, 80).abs() + BigInt::ONE;
        let (r, s) = (rng.below(6), rng.below(6));
        let h = hadamard(&na, r, &nb, s); // ≥ log₂ √(na^r nb^s) · 2^FRAC
        let v = na.pow(r) * nb.pow(s); // (‖a‖₂^r‖b‖₂^s)²
        let need = (v.bit_len() - 1) << FRAC; // ≤ log₂ v · 2^FRAC
        assert!(2 * h >= need);
    }
}
