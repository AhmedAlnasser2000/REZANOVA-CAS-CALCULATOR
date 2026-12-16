// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! X1c (X1 specification §2): the certified gcd over Z[x, y] on inputs whose gcd is known by construction (a common
//! factor times cofactors proved coprime by the referee's nonzero resultant), with an unlucky grid point and an unlucky
//! prime planted at the first prime the computation takes, and each candidate closed by its own proof. The large set runs
//! optimized in `npm run test:rust-core`.

mod support;

use rezanova_bigint::BigInt;
use rezanova_graph::exact::primes::PrimeStream;
use rezanova_graph::exact::zbigcd::{gcd, gcd_proposing};
use rezanova_graph::exact::zbipoly::{self, ZBiPoly};
use rezanova_graph::exact::zgcd::{self, Proposals};
use rezanova_graph::exact::zpoly::{self, ZPoly};
use support::bivariate::resultant_y as referee_resultant;
use support::{LARGE, Rng};

fn big(rng: &mut Rng, bits: u64) -> BigInt {
    let k = rng.below(bits + 1);
    rng.big(k)
}

fn bi(rng: &mut Rng, m: usize, dx: usize, bits: u64, constant_lead: bool) -> ZBiPoly {
    loop {
        let mut f: ZBiPoly = (0..=m)
            .map(|_| {
                let mut c: ZPoly = (0..=dx).map(|_| big(rng, bits)).collect();
                zpoly::trim(&mut c);
                c
            })
            .collect();
        if constant_lead {
            f[m] = vec![BigInt::from(1 + rng.below(9))];
        } else if f[m].is_empty() {
            f[m] = vec![BigInt::from(1 + rng.below(5))];
        }
        zbipoly::trim(&mut f);
        if f.len() == m + 1 {
            return zbipoly::primitive_y(&f).expect("no fault").1;
        }
    }
}

fn int(v: i64) -> BigInt {
    BigInt::from(v)
}

/// Whether `u`, `v` (primitive in `y`, `y`-degrees at least 1) are coprime: a nonzero resultant in `y`.
fn coprime(u: &ZBiPoly, v: &ZBiPoly) -> bool {
    u.len() < 2 || v.len() < 2 || !referee_resultant(u, v).is_empty()
}

/// `(A, B, gcd)` with `A = c_A·G·U`, `B = c_B·G·V`, `U`, `V` coprime.
fn known(
    rng: &mut Rng,
    dg: usize,
    du: usize,
    dv: usize,
    dx: usize,
    bits: u64,
    constant_lead: bool,
) -> (ZBiPoly, ZBiPoly, ZBiPoly) {
    loop {
        let g = bi(rng, dg, dx, bits, constant_lead);
        let u = bi(rng, du, dx, bits, constant_lead);
        let v = bi(rng, dv, dx, bits, constant_lead);
        if !coprime(&u, &v) {
            continue;
        }
        let mut ca: ZPoly = vec![BigInt::from(1 + rng.below(255)), big(rng, 4)];
        zpoly::trim(&mut ca);
        let cb: ZPoly = vec![BigInt::from(1 + rng.below(255))];
        let a = zbipoly::mul_x(&zbipoly::mul(&g, &u), &ca);
        let b = zbipoly::mul_x(&zbipoly::mul(&g, &v), &cb);
        let c = zgcd::gcd(&ca, &cb).expect("no fault");
        return (a, b, zbipoly::mul_x(&g, &c));
    }
}

fn cases(count: usize, max_deg: u64, max_dx: u64, max_bits: u64, seed: u64) {
    let mut rng = Rng::new(seed);
    for case in 0..count {
        let dg = rng.below(max_deg) as usize;
        let (du, dv) = (rng.below(max_deg) as usize, rng.below(max_deg) as usize);
        let dx = rng.below(max_dx + 1) as usize;
        let bits = 1 + rng.below(max_bits);
        let (a, b, want) = known(&mut rng, dg, du, dv, dx, bits, case % 2 == 0);
        assert_eq!(gcd(&a, &b).expect("no fault"), want, "gcd of {a:?}, {b:?}");
        assert_eq!(gcd(&b, &a).expect("no fault"), want, "gcd is symmetric");
        if case % 2 == 0 {
            // an integer γ: each candidate alone must close
            for which in [Proposals::Scaled, Proposals::Reconstructed] {
                assert_eq!(gcd_proposing(&a, &b, which).expect("no fault"), want, "{which:?}");
            }
        } else {
            assert_eq!(
                gcd_proposing(&a, &b, Proposals::Scaled).expect("no fault"),
                want,
                "scaled"
            );
        }
    }
}

#[test]
fn gcds_of_known_pairs() {
    cases(24, 3, 2, 40, 0x1c_2001);
}

#[test]
#[ignore = "large set: run optimized by npm run test:rust-core"]
fn gcds_of_known_pairs_large() {
    cases(LARGE / 2_000, 5, 4, 200, 0x1c_2002);
}

#[test]
fn zeros_constants_and_contents() {
    let f: ZBiPoly = vec![vec![int(2), int(4)], vec![int(-6)]]; // (2 + 4x) − 6y = −2·(3y − 2x − 1)
    assert_eq!(
        gcd(&ZBiPoly::new(), &f).expect("no fault"),
        zbipoly::scale(&f, &int(-1)),
        "gcd(0, f)"
    );
    assert_eq!(gcd(&ZBiPoly::new(), &ZBiPoly::new()).expect("no fault"), ZBiPoly::new());
    // gcd((x + 1)·y, (x + 1)·(x − 1)) = x + 1: the contents
    let a: ZBiPoly = vec![vec![], vec![int(1), int(1)]];
    let b: ZBiPoly = vec![vec![int(-1), int(0), int(1)]];
    assert_eq!(gcd(&a, &b).expect("no fault"), vec![vec![int(1), int(1)]]);
}

/// The primitive root and the prime of the first prime a gcd of these shapes takes.
fn first_prime(points: usize, avoid: &BigInt) -> (i64, u64) {
    let k = points.next_power_of_two().trailing_zeros().max(1);
    let p = PrimeStream::new(k).next_avoiding(avoid);
    (p.g as i64, p.p)
}

#[test]
fn an_unlucky_point_and_an_unlucky_prime() {
    // G·U, G·V with U = y + (x − g), V = y + 2(x − g): Res_y(U, V) = x − g vanishes at the first grid point g
    let g0: ZBiPoly = vec![vec![int(1), int(1)], vec![int(3)], vec![int(1)]]; // y² + 3y + x + 1
    let probe = |c: i64| -> (ZBiPoly, ZBiPoly) {
        let u: ZBiPoly = vec![vec![int(-c), int(1)], vec![int(1)]];
        let v: ZBiPoly = vec![vec![int(-2 * c), int(2)], vec![int(1)]];
        (zbipoly::mul(&g0, &u), zbipoly::mul(&g0, &v))
    };
    let (a1, b1) = probe(1);
    let points = (zbipoly::total_degree(&a1).unwrap() * zbipoly::total_degree(&b1).unwrap() + 1).max(4);
    let (g, _) = first_prime(points, &BigInt::ONE);
    let (a, b) = probe(g);
    assert_eq!(
        gcd(&a, &b).expect("no fault"),
        g0,
        "the coset holding the unlucky point is passed over"
    );
    for which in [Proposals::Scaled, Proposals::Reconstructed] {
        assert_eq!(gcd_proposing(&a, &b, which).expect("no fault"), g0, "{which:?} alone");
    }
    // U = y + p·x + 1, V = y + 1: U ≡ V modulo the first prime p, so its images have degree one too many
    let (_, p) = first_prime(points, &BigInt::ONE);
    let u: ZBiPoly = vec![vec![int(1), BigInt::from(p)], vec![int(1)]];
    let v: ZBiPoly = vec![vec![int(1)], vec![int(1)]];
    let (a, b) = (zbipoly::mul(&g0, &u), zbipoly::mul(&g0, &v));
    assert_eq!(gcd(&a, &b).expect("no fault"), g0, "the unlucky prime is dropped");
    for which in [Proposals::Scaled, Proposals::Reconstructed] {
        assert_eq!(gcd_proposing(&a, &b, which).expect("no fault"), g0, "{which:?} alone");
    }
}

#[test]
fn the_leading_coefficients_are_guarded() {
    // G with lc_y G = x − g at the gcd's first grid point: both inputs' leading coefficients vanish there, and an image
    // there would lose G's degree
    let shape = |c: i64| -> (ZBiPoly, ZBiPoly, ZBiPoly) {
        let g: ZBiPoly = vec![vec![int(1), int(2)], vec![int(3)], vec![int(-c), int(1)]]; // (x − c)y² + 3y + 2x + 1
        let u: ZBiPoly = vec![vec![int(2)], vec![int(1)]];
        let v: ZBiPoly = vec![vec![int(-5), int(1)], vec![int(1)]];
        (zbipoly::mul(&g, &u), zbipoly::mul(&g, &v), g)
    };
    let (a1, b1, _) = shape(1);
    let points = zbipoly::total_degree(&a1).unwrap() * zbipoly::total_degree(&b1).unwrap() + 1;
    let (g, _) = first_prime(points, &BigInt::ONE);
    let (a, b, want) = shape(g);
    assert_eq!(gcd(&a, &b).expect("no fault"), want);
}
