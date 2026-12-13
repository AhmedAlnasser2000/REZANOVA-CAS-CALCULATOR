// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2e step 5 (decisions 100 and 101): the root bound, the subdivision's certificate and its independent check, and
//! the catalog's real roots alone.

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::ZZ;
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::polynomial_gcd::gcd_z;
use crate::core::algebraic::certificate::{Certificate, Leaf, check_certificate};
use crate::core::algebraic::real_roots::{
    cauchy_bound, fujiwara_bound, isolate_real_roots, isolate01, root_bound, sturm_real_root_count,
};
use crate::core::algebraic::root_of::RootOf;
use crate::core::execution::Ctx;
use crate::core::representation::root_identity::RootCatalog;

fn z(c: &[i64]) -> Vec<BigInt> {
    c.iter().map(|&v| BigInt::from(v)).collect()
}

fn mul(a: &[BigInt], b: &[BigInt]) -> Vec<BigInt> {
    let mut out = vec![BigInt::ZERO; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] = &out[i + j] + &(x * y);
        }
    }
    out
}

/// A fixed pseudo-random sequence (a 64-bit linear congruential generator), so the test is the same everywhere.
struct Seeded(u64);

impl Seeded {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 11
    }

    fn coefficient(&mut self, bits: u32) -> BigInt {
        let v = (self.next() % (1u64 << bits)) as i64 - (1i64 << (bits - 1));
        BigInt::from(v)
    }
}

#[test]
fn fujiwaras_bound_is_tight_where_cauchys_is_not() {
    let mut ctx = Ctx::unbounded();
    // x⁹ − 9: the roots have modulus 9^(1/9) ≈ 1.28; Cauchy gives 10, Fujiwara 4.
    let f = z(&[-9, 0, 0, 0, 0, 0, 0, 0, 0, 1]);
    assert_eq!(cauchy_bound(&mut ctx, &f), Ok(BigInt::from(10)));
    assert_eq!(fujiwara_bound(&mut ctx, &f), Ok(BigInt::from(4)));
    assert_eq!(root_bound(&mut ctx, &f), Ok(BigInt::from(4)));
    // x − 32: the bound must exceed the root itself.
    assert_eq!(fujiwara_bound(&mut ctx, &z(&[-32, 1])), Ok(BigInt::from(64)));
    // 3x³ − 10¹²x + 1, a small leading coefficient as in Reimer-5's f: the roots are near ±5.8·10⁵, Cauchy's bound
    // is 3.3·10¹¹, Fujiwara's 2²¹.
    let g = vec![
        BigInt::from(1),
        BigInt::from(-1_000_000_000_000i64),
        BigInt::ZERO,
        BigInt::from(3),
    ];
    assert_eq!(cauchy_bound(&mut ctx, &g), Ok(BigInt::from(333_333_333_335i64)));
    assert_eq!(root_bound(&mut ctx, &g), Ok(BigInt::ONE.shl(21)));
    assert_eq!(isolate_real_roots(&mut ctx, &g).map(|r| r.len()), Ok(3));
    // x² − 2: Cauchy's 3 is the smaller, so the recorded intervals stay as they were.
    assert_eq!(root_bound(&mut ctx, &z(&[-2, 0, 1])), Ok(BigInt::from(3)));
}

#[test]
fn isolation_agrees_with_the_sturm_count_on_seeded_polynomials() {
    let mut rng = Seeded(0x5eed_0005);
    let mut checked = 0;
    for round in 0..240 {
        let mut ctx = Ctx::unbounded();
        let degree = 2 + (rng.next() % 11) as usize;
        let bits = if round % 3 == 0 { 40 } else { 8 };
        let mut f: Vec<BigInt> = (0..degree).map(|_| rng.coefficient(bits)).collect();
        // Every third leading coefficient is small, as in the systems' minimal polynomials.
        f.push(if round % 3 == 0 {
            BigInt::from(1 + (rng.next() % 3) as i64)
        } else {
            rng.coefficient(bits)
        });
        if f[degree].is_zero() || f[0].is_zero() {
            continue;
        }
        let df = poly::derivative::<ZZ>(&mut ctx, &f).expect("derivative");
        if poly::degree(&gcd_z(&mut ctx, &f, &df).expect("gcd")) > 0 {
            continue;
        }
        let intervals = isolate_real_roots(&mut ctx, &f).expect("isolation");
        assert_eq!(
            Ok(intervals.len()),
            sturm_real_root_count(&mut ctx, &f),
            "round {round}"
        );
        checked += 1;
    }
    assert!(checked > 200, "only {checked} square-free polynomials");
}

/// p = (2x − 1)(3x − 1)(x² + 1)(x + 2): two roots in (0, 1), 1/2 a midpoint of the subdivision.
fn sample() -> Vec<BigInt> {
    mul(&mul(&mul(&z(&[-1, 2]), &z(&[-1, 3])), &z(&[1, 0, 1])), &z(&[2, 1]))
}

fn certified(p: &[BigInt]) -> Certificate {
    let mut ctx = Ctx::unbounded();
    isolate01(&mut ctx, p.to_vec()).expect("subdivision").1
}

fn check(p: &[BigInt], c: &Certificate) -> Result<usize, &'static str> {
    check_certificate(&mut Ctx::unbounded(), p, c).map_err(|e| e.reason)
}

#[test]
fn the_certificate_proves_the_roots_in_the_unit_interval() {
    let p = sample();
    let c = certified(&p);
    assert_eq!(c.exact, vec![(BigInt::ONE, 1)]);
    assert_eq!(check(&p, &c), Ok(2));
}

#[test]
fn tampered_certificates_are_refused() {
    let p = sample();
    let good = certified(&p);
    let one = good
        .leaves
        .iter()
        .position(|l| l.count == 1)
        .expect("an isolating interval");
    let empty = good
        .leaves
        .iter()
        .position(|l| l.count == 0)
        .expect("an empty interval");
    let mut tampers: Vec<(&str, Certificate)> = Vec::new();
    let mut c = good.clone();
    c.leaves[empty].count = 1;
    tampers.push(("a count raised", c));
    let mut c = good.clone();
    c.leaves[one].count = 0;
    tampers.push(("a count lowered", c));
    let mut c = good.clone();
    c.leaves.remove(empty);
    tampers.push(("an interval dropped", c));
    let mut c = good.clone();
    c.leaves.push(good.leaves[empty].clone());
    tampers.push(("an interval repeated", c));
    let mut c = good.clone();
    c.exact.clear();
    tampers.push(("the midpoint root dropped", c));
    let mut c = good.clone();
    c.exact.push((BigInt::ONE, 2));
    tampers.push(("a root listed at 1/4", c));
    let mut c = good.clone();
    let leaf = c.leaves.remove(one);
    let (a2, k) = (leaf.a.shl(1), leaf.k + 1);
    c.leaves.push(Leaf {
        a: a2.clone(),
        k,
        count: 0,
    });
    c.leaves.push(Leaf {
        a: &a2 + &BigInt::ONE,
        k,
        count: 0,
    });
    tampers.push(("an isolating interval split into two empty ones", c));
    let mut c = good.clone();
    c.leaves.push(Leaf {
        a: BigInt::from(2),
        k: 1,
        count: 0,
    });
    tampers.push(("an interval beyond 1", c));
    tampers.push(("no interval", Certificate::default()));
    for (what, c) in &tampers {
        assert!(check(&p, c).is_err(), "{what} was accepted");
    }
    // A root beyond the bound, at 2, which the subdivision of (0, 1) never sees.
    let beyond = mul(&p, &z(&[-2, 1]));
    assert_eq!(check(&beyond, &certified(&beyond)), Err("the root bound does not hold"));
    // A root at 0.
    let at_zero = mul(&p, &z(&[0, 1]));
    assert!(check(&at_zero, &good).is_err());
}

#[test]
fn gaps_overlaps_and_counts_above_one_are_refused() {
    let leaf = |a: i64, k: u64, count: usize| Leaf {
        a: BigInt::from(a),
        k,
        count,
    };
    let certificate = |leaves: Vec<Leaf>| Certificate {
        leaves,
        exact: Vec::new(),
    };
    // x² + 1 has no root in (0, 1): every interval's count is 0, so only the tiling can catch these.
    let q = z(&[1, 0, 1]);
    let quarters = certificate(vec![leaf(0, 2, 0), leaf(1, 2, 0), leaf(2, 2, 0), leaf(3, 2, 0)]);
    assert_eq!(check(&q, &quarters), Ok(0));
    let gap = certificate(vec![leaf(0, 2, 0), leaf(1, 2, 0), leaf(3, 2, 0)]);
    assert_eq!(check(&q, &gap), Err("the certificate intervals do not tile (0, 1)"));
    let overlap = certificate(vec![leaf(0, 1, 0), leaf(1, 2, 0), leaf(1, 1, 0)]);
    assert_eq!(check(&q, &overlap), Err("the certificate intervals do not tile (0, 1)"));
    // 400x² − 400x + 101 has no real root, yet two sign changes on (0, 1): a count of 2 proves nothing.
    let r = z(&[101, -400, 400]);
    assert_eq!(
        check(&r, &certificate(vec![leaf(0, 0, 0)])),
        Err("a certificate interval's count is wrong")
    );
    assert!(check(&r, &certificate(vec![leaf(0, 0, 2)])).is_err());
}

#[test]
fn the_catalog_isolates_real_roots_alone_and_completes_them_later() {
    let mut ctx = Ctx::unbounded();
    let mut catalog = RootCatalog::default();
    let p = z(&[-2, 0, 0, 1]);
    let reals = catalog.real_roots(&mut ctx, &p).expect("real roots");
    assert_eq!(reals.len(), 1);
    let canonical = catalog.canonical(&mut ctx, &reals[0]).expect("canonical");
    assert_eq!((canonical.index, canonical.key.as_str()), (0, "-2,0,0,1#0"));
    let all = catalog.roots(&mut ctx, &p).expect("all roots");
    assert_eq!(all.len(), 3);
    let interval = |r: &RootOf| match r {
        RootOf::Real(r) => (r.id, r.lo.clone(), r.hi.clone()),
        RootOf::Complex(_) => panic!("a real root expected"),
    };
    assert_eq!(interval(&all[0]), interval(&reals[0]));
    assert!(all[1..].iter().all(|r| matches!(r, RootOf::Complex(_))));
    let again = catalog.real_roots(&mut ctx, &p).expect("again");
    assert_eq!((again.len(), interval(&again[0])), (1, interval(&reals[0])));
}
