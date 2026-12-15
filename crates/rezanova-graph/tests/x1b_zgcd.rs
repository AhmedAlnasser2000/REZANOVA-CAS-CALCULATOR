// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! X1b (X1 specification §2): the certified gcd and the certified square-free split over Z[x], checked by the properties
//! that define them with the referee's resultants (J·Hbez, independent of the code), including planted unlucky and bad
//! primes taken from the start of the deterministic prime list. The large sets run optimized in `npm run test:rust-core`.

mod support;

use rezanova_bigint::BigInt;
use rezanova_graph::exact::field::{Fp31, PrimeField};
use rezanova_graph::exact::poly;
use rezanova_graph::exact::primes::{PrimeStream, fourier_primes, two_adicity_for};
use rezanova_graph::exact::route::INTERPOLANT_GCD_FROM;
use rezanova_graph::exact::zgcd::{Proposals, gcd, gcd_proposing};
use rezanova_graph::exact::zpoly::{self, ZPoly};
use rezanova_graph::exact::zsqfree::{SquareFree, square_free, square_free_proposing};
use support::bezout::resultant_by_definition;
use support::{Rng, SMALL};

fn big(rng: &mut Rng, lo: u64, hi: u64) -> BigInt {
    let k = lo + rng.below(hi - lo + 1);
    rng.big(k)
}

fn zpoly(rng: &mut Rng, d: usize, bits: u64) -> ZPoly {
    let mut a: ZPoly = (0..=d).map(|_| big(rng, 0, bits)).collect();
    while a[d].is_zero() {
        a[d] = big(rng, 1, bits.max(1));
    }
    a
}

/// `a / b` over Z, exactly (the test's own long division).
fn divides(a: &[BigInt], b: &[BigInt]) -> bool {
    let mut r = a.to_vec();
    let db = b.len() - 1;
    while r.len() > db {
        let k = r.len() - 1;
        let Some(q) = r[k].div_exact(&b[db]) else { return false };
        for (i, c) in b.iter().enumerate() {
            r[k - db + i] = &r[k - db + i] - &(&q * c);
        }
        zpoly::trim(&mut r);
    }
    r.is_empty()
}

/// The gcd checked by its definition: it divides both, it is primitive times the gcd of contents, with a positive
/// leading coefficient, and the cofactors are coprime (nonzero referee resultant).
fn check_gcd(a: &[BigInt], b: &[BigInt]) -> ZPoly {
    let g = gcd(a, b).expect("no fault");
    // each candidate alone is closed by its own proof
    for which in [Proposals::Scaled, Proposals::Reconstructed] {
        assert_eq!(gcd_proposing(a, b, which).expect("no fault"), g, "{which:?} alone");
    }
    let c = zpoly::content(a).gcd(&zpoly::content(b));
    assert_eq!(zpoly::content(&g), c, "the content is the gcd of the contents");
    assert!(g.last().unwrap().signum() > 0);
    assert!(divides(a, &g) && divides(b, &g), "g divides both");
    let cof = |x: &[BigInt]| -> ZPoly {
        // x / g by the test's division
        let mut r = x.to_vec();
        let mut q = vec![BigInt::ZERO; x.len() - g.len() + 1];
        let dg = g.len() - 1;
        while r.len() > dg {
            let k = r.len() - 1;
            let t = r[k].div_exact(&g[dg]).unwrap();
            for (i, gc) in g.iter().enumerate() {
                r[k - dg + i] = &r[k - dg + i] - &(&t * gc);
            }
            q[k - dg] = t;
            zpoly::trim(&mut r);
        }
        q
    };
    let (ca, cb) = (cof(a), cof(b));
    if ca.len() > 1 || cb.len() > 1 {
        assert!(
            !resultant_by_definition(&zpoly::primitive(&ca).1, &zpoly::primitive(&cb).1).is_zero(),
            "coprime cofactors"
        );
    }
    g
}

fn gcds(count: usize, max_deg: u64, bits: u64, seed: u64) {
    let mut rng = Rng::new(seed);
    for _ in 0..count {
        let dg = rng.below(max_deg / 2 + 1) as usize;
        let g = zpoly(&mut rng, dg, bits);
        let (da, db) = (rng.below(max_deg / 2 + 1) as usize, rng.below(max_deg / 2 + 1) as usize);
        let k = big(&mut rng, 1, 20);
        let a = zpoly::scale(&zpoly::mul(&zpoly(&mut rng, da, bits), &g), &k);
        let b = zpoly::mul(&zpoly(&mut rng, db, bits), &g);
        let got = check_gcd(&a, &b);
        assert!(got.len() >= g.len(), "the planted factor is inside the gcd");
    }
}

#[test]
fn gcds_by_their_definition() {
    gcds(SMALL / 15, 16, 60, 0x581d_0001);
    let mut rng = Rng::new(0x581d_0002);
    // zeros, constants, coprime pairs
    let a = zpoly(&mut rng, 5, 30);
    assert_eq!(gcd(&[], &[]).unwrap(), Vec::<BigInt>::new());
    let neg: ZPoly = a.iter().map(|c| -c).collect();
    let (_, pa) = zpoly::primitive(&a);
    assert_eq!(gcd(&neg, &[]).unwrap(), zpoly::scale(&pa, &zpoly::content(&a)));
    assert_eq!(
        gcd(&a, &[BigInt::from(6u64)]).unwrap(),
        vec![zpoly::content(&a).gcd(&BigInt::from(6u64))]
    );
    let x = vec![BigInt::ZERO, BigInt::ONE];
    let x1 = vec![BigInt::ONE, BigInt::ONE];
    assert_eq!(gcd(&x, &x1).unwrap(), vec![BigInt::ONE]);
}

/// Equal leading coefficients make `γ` large, so the reconstructed candidate is proved first (its own path).
#[test]
fn gcds_with_equal_leading_coefficients() {
    let mut rng = Rng::new(0x581d_0009);
    for _ in 0..SMALL / 30 {
        let k = big(&mut rng, 200, 400);
        let k = if k.is_zero() { BigInt::ONE } else { k };
        let dg = 1 + rng.below(6) as usize;
        let g = zpoly(&mut rng, dg, 40);
        let (da, db) = (1 + rng.below(6) as usize, 1 + rng.below(6) as usize);
        let (mut ca, mut cb) = (zpoly(&mut rng, da, 40), zpoly(&mut rng, db, 40));
        ca[da] = k.clone();
        cb[db] = k;
        let (a, b) = (zpoly::mul(&ca, &g), zpoly::mul(&cb, &g));
        let got = check_gcd(&a, &b);
        assert!(got.len() >= g.len(), "the planted factor is inside the gcd");
    }
}

#[test]
#[ignore = "large set: runs optimized in npm run test:rust-core"]
fn gcds_by_their_definition_large() {
    gcds(300, 40, 600, 0x581d_0003);
}

/// The first primes of the deterministic list the computations of degree `n` use.
fn first_primes(n: usize, count: usize) -> Vec<u64> {
    let mut s = PrimeStream::new(two_adicity_for(n));
    (0..count).map(|_| s.next_avoiding(&BigInt::ONE).p).collect()
}

#[test]
fn unlucky_primes_are_dropped() {
    // A = (x − s)·G, B = (x − t)·G with t − s the product of the first primes of the list: at each of them the images share
    // the extra root and their gcd is one degree too high.
    let mut rng = Rng::new(0x581d_0004);
    for count in [1usize, 2, 3, 6, 12] {
        let primes = first_primes(4, count);
        let gap = primes.iter().fold(BigInt::ONE, |s, &p| s * BigInt::from(p));
        let g = zpoly(&mut rng, 3, 20);
        let s = big(&mut rng, 1, 40);
        let t = &s + &gap;
        let a = zpoly::mul(&[-&s, BigInt::ONE], &g);
        let b = zpoly::mul(&[-&t, BigInt::ONE], &g);
        let got = check_gcd(&a, &b);
        assert_eq!(got.len(), 4, "the gcd is G (degree 3), not of degree 4");
        // the mirror: the large coefficients in A, so that its condition (2γ‖A‖∞ < M) is what turns the
        // first, unlucky candidate away
        assert_eq!(check_gcd(&b, &a), got);
        // And the coprime pair (x − s), (x − t): images at the first primes say degree 1, the truth is 1.
        assert_eq!(
            gcd(&[-&s, BigInt::ONE], &[-&t, BigInt::ONE]).unwrap(),
            vec![BigInt::ONE]
        );
    }
}

/// Each candidate alone, and both without the screen modulo 2^31 − 1 (the exact product the only guard), give the same
/// split.
fn check_alone(g: &[BigInt], split: &SquareFree) {
    for (which, screen) in [
        (Proposals::Scaled, true),
        (Proposals::Reconstructed, true),
        (Proposals::Both, false),
    ] {
        let other = square_free_proposing(g, which, screen).expect("no fault");
        assert_eq!(&other, split, "{which:?}, screen {screen}");
    }
}

/// The split checked by its defining properties: the product, primitive factors with positive leading coefficients,
/// square-free (nonzero discriminant-like resultant) and pairwise coprime, the last of positive degree.
fn check_split(g: &[BigInt], s: &SquareFree) {
    let mut prod = vec![s.unit.clone()];
    for (i, f) in s.factors.iter().enumerate() {
        assert!(
            zpoly::content(f).is_one() && f.last().unwrap().signum() > 0,
            "primitive, positive"
        );
        for _ in 0..=i {
            prod = zpoly::mul(&prod, f);
        }
        if f.len() > 1 {
            let d = zpoly::derivative(f);
            assert!(!resultant_by_definition(f, &d).is_zero(), "G_{} square-free", i + 1);
        }
        for h in &s.factors[..i] {
            if f.len() > 1 && h.len() > 1 {
                assert!(!resultant_by_definition(f, h).is_zero(), "coprime");
            }
        }
    }
    assert_eq!(prod, g, "g = unit·Π G_i^i");
    assert!(
        s.factors.last().is_none_or(|f| f.len() > 1),
        "the last factor is not constant"
    );
}

fn splits(count: usize, bits: u64, seed: u64) {
    let mut rng = Rng::new(seed);
    for _ in 0..count {
        let k = 1 + rng.below(4) as usize;
        let mut g = vec![big(&mut rng, 1, 30)];
        if g[0].is_zero() {
            g[0] = BigInt::ONE;
        }
        for i in 1..=k {
            let d = rng.below(4) as usize;
            let fi = zpoly(&mut rng, d, bits);
            for _ in 0..i {
                g = zpoly::mul(&g, &fi);
            }
        }
        let split = square_free(&g).expect("no fault");
        check_split(&g, &split);
        check_alone(&g, &split);
    }
}

#[test]
fn square_free_splits_by_their_definition() {
    splits(SMALL / 20, 40, 0x581d_0005);
    let one = vec![BigInt::from(-12i64)];
    assert_eq!(
        square_free(&one).unwrap(),
        SquareFree {
            unit: BigInt::from(-12i64),
            factors: vec![]
        }
    );
    // x³ (x + 1)²: the factors 1, x + 1, x
    let x = vec![BigInt::ZERO, BigInt::ONE];
    let x1 = vec![BigInt::ONE, BigInt::ONE];
    let g = zpoly::mul(&zpoly::mul(&zpoly::mul(&x, &x), &x), &zpoly::mul(&x1, &x1));
    let s = square_free(&g).unwrap();
    assert_eq!(s.factors, vec![vec![BigInt::ONE], x1, x]);
}

#[test]
#[ignore = "large set: runs optimized in npm run test:rust-core"]
fn square_free_splits_by_their_definition_large() {
    splits(200, 400, 0x581d_0006);
}

#[test]
fn bad_primes_are_dropped() {
    // g = (x − s)(x − t)² with t − s the product of the first primes: at each of them the image is (x − s)³, of a smaller
    // square-free part, and must be dropped.
    let mut rng = Rng::new(0x581d_0007);
    for count in [1usize, 2, 5, 10] {
        let primes = first_primes(3, count);
        let gap = primes.iter().fold(BigInt::ONE, |s, &p| s * BigInt::from(p));
        let s = big(&mut rng, 1, 30);
        let t = &s + &gap;
        let xs = vec![-&s, BigInt::ONE];
        let xt = vec![-&t, BigInt::ONE];
        let g = zpoly::mul(&xs, &zpoly::mul(&xt, &xt));
        let split = square_free(&g).expect("no fault");
        check_split(&g, &split);
        check_alone(&g, &split);
        assert_eq!(split.factors, vec![xs.clone(), xt.clone()]);
        // A square-free input is certified by one prime: (x − s)(x − t).
        let h = zpoly::mul(&xs, &xt);
        assert_eq!(square_free(&h).unwrap().factors, vec![h.clone()]);
    }
}

/// The image modulo the largest 31-bit prime, which must keep the degree.
fn image(a: &[BigInt]) -> (Fp31, Vec<u32>) {
    let p = fourier_primes(31, 1, 1)[0];
    let f = Fp31::new(p as u32);
    let v: Vec<u32> = a.iter().map(|c| f.elem(c.rem_euclid_u64(p).unwrap())).collect();
    assert!(!f.is_zero(*v.last().unwrap()), "the prime keeps the degree");
    (f, v)
}

/// The gcd and the square-free split above the interpolant bases' crossover, where the referee is too slow: the planted
/// factors are proved coprime (or square-free) by one prime that keeps the degrees, so the answers are known exactly.
#[test]
#[ignore = "large set: runs optimized in npm run test:rust-core"]
fn gcd_and_split_above_the_crossover_large() {
    let mut rng = Rng::new(0x581d_0008);
    for _ in 0..3 {
        let n = INTERPOLANT_GCD_FROM + 10 + rng.below(200) as usize;
        let dg = 1 + rng.below(600) as usize;
        let g = zpoly(&mut rng, dg, 8);
        let (ca, cb) = (zpoly(&mut rng, n + 1 - dg, 8), zpoly(&mut rng, n - dg, 8));
        let ((f, ia), (_, ib)) = (image(&ca), image(&cb));
        assert_eq!(poly::gcd(&f, &ia, &ib), vec![f.one()], "the cofactors are coprime");
        let (a, b) = (zpoly::mul(&ca, &g), zpoly::mul(&cb, &g));
        let c = zpoly::content(&a).gcd(&zpoly::content(&b));
        assert_eq!(
            gcd(&a, &b).unwrap(),
            zpoly::scale(&zpoly::primitive(&g).1, &c),
            "degree {n}"
        );
    }
    for _ in 0..2 {
        let t = INTERPOLANT_GCD_FROM + 10 + rng.below(200) as usize;
        let du = 1 + rng.below(50) as usize;
        let parts = [
            zpoly(&mut rng, du, 6),
            zpoly(&mut rng, t / 4, 6),
            zpoly(&mut rng, t / 6, 6),
        ];
        let uvw = zpoly::mul(&zpoly::mul(&parts[0], &parts[1]), &parts[2]);
        let (f, image_uvw) = image(&uvw);
        assert_eq!(poly::square_free(&f, &image_uvw).len(), 1, "u·v·w is square-free");
        let mut g = vec![BigInt::ONE];
        for (i, h) in parts.iter().enumerate() {
            for _ in 0..=i {
                g = zpoly::mul(&g, h);
            }
        }
        let s = square_free(&g).expect("no fault");
        let want: Vec<ZPoly> = parts.iter().map(|h| zpoly::primitive(h).1).collect();
        assert_eq!(s.factors, want, "degree {}", g.len() - 1);
        let mut prod = vec![s.unit.clone()];
        for (i, h) in s.factors.iter().enumerate() {
            for _ in 0..=i {
                prod = zpoly::mul(&prod, h);
            }
        }
        assert_eq!(prod, g, "g = unit·Π G_i^i");
    }
}
