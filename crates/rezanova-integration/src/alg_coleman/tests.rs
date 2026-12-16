// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L56 tests: Coleman integrals on y² = x³ + 17 against elliptic logarithms (computed independently in scratch):
//! ∫ dx/4y over (−2, 3) − (−1, 4) is 321500 mod 5⁸ and 1901256 mod 7⁸; over P + σP − 2·(−1, 4) with
//! P = (1 + √2, y_P) ∈ X(Q₂₅) it is 278785 mod 5⁸ (the orbit formula).

use super::*;
use crate::alg_coleman_model::{EtaTable, model, newton_data, w0_over_r};
use crate::alg_de_rham::de_rham;
use crate::alg_frobenius::{AtPrime, frobenius_data, map_de_rham, map_model};
use crate::execution::Limits;
use crate::field::RationalField;
use crate::fq::{Fq, FqE};
use crate::gr::Gr;
use crate::rational::Rational;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 46,
        allocation: 1 << 44,
    })
}

fn q(v: i64) -> Rational {
    Rational::integer(BigInt::from(v))
}

fn gr(c: &mut Ctx, p: u64, level: u32, phi_low: &[u64], phi_lift: &[i64]) -> Gr {
    let prime = Fq::prime(c, &BigInt::from(p)).unwrap();
    let ring = PolyRing::new(prime.clone(), "beta").unwrap();
    let m = ring.make(c, phi_low.iter().map(|v| FqE::W(*v)).collect()).unwrap();
    let field = Fq::extension_proven(c, &prime, "beta", &m).unwrap();
    let modulus = BigInt::from(p).pow(level as u64);
    let lift: Vec<BigInt> = phi_lift
        .iter()
        .map(|v| BigInt::from(*v).div_rem_euclid(&modulus).1)
        .collect();
    Gr::new(c, &prime, &field, level, &lift).unwrap()
}

struct Setup {
    f: PaField,
    model: Model<Pa>,
    de_rham: DeRham<Pa>,
    w0: Vec<Vec<(Poly<Pa>, u64)>>,
    a: Vec<Vec<Pa>>,
    fs: Vec<Sum<Pa>>,
    frob: Frobenius,
}

/// y² = x³ + 17 at p: the model, the basis and A_p with its correction functions (N = 9, W = N + 14).
fn setup(c: &mut Ctx, p: u64) -> Setup {
    setup_curve(c, p, &[17, 0, 0, 1], 2)
}

/// y² = f at p, with weights (0, δ).
fn setup_curve(c: &mut Ctx, p: u64, f: &[i64], delta: u64) -> Setup {
    let level = 9;
    let x = PolyRing::new(RationalField, "x").unwrap();
    let fp = x.make(c, f.iter().map(|v| q(*v)).collect()).unwrap();
    let t = EtaTable {
        n: 2,
        weights: alloc::vec![0, delta],
        eta: alloc::vec![
            alloc::vec![alloc::vec![x.one(), x.zero()], alloc::vec![x.zero(), x.one()]],
            alloc::vec![alloc::vec![x.zero(), fp], alloc::vec![x.one(), x.zero()]],
        ],
    };
    let m = model(c, &RationalField, &t).unwrap();
    let d = de_rham(c, &RationalField, &m).unwrap();
    let w0 = w0_over_r(c, &RationalField, &m).unwrap();
    let (ns, ng, nm) = newton_data(c, &RationalField, &m).unwrap();
    let high = gr(c, p, level + 14, &[0, 1], &[0, 1]);
    let low = gr(c, p, level, &[0, 1], &[0, 1]);
    let f = PaField::new(high.clone(), (level + 14) as i64);
    let embed_q = |c: &mut Ctx, v: &Rational| -> Res<Pa> {
        let a = f.of_integer(c, v.numerator())?;
        let b = f.of_integer(c, v.denominator())?;
        let bi = f.inverse(c, &b)?;
        f.mul(c, &a, &bi)
    };
    let mm = map_model(c, &f, &m, &embed_q).unwrap();
    let (dd, _) = map_de_rham(c, &f, &d, &embed_q).unwrap();
    let px = PolyRing::new(f.clone(), "x").unwrap();
    let mp = |c: &mut Ctx, p: &Poly<Rational>| -> Poly<Pa> {
        let cs = p.coefficients().iter().map(|v| embed_q(c, v).unwrap()).collect();
        px.make(c, cs).unwrap()
    };
    let w0m: Vec<Vec<(Poly<Pa>, u64)>> = w0
        .iter()
        .map(|row| row.iter().map(|(p, a)| (mp(c, p), *a)).collect())
        .collect();
    let nsm: Vec<Poly<Pa>> = ns.iter().map(|p| mp(c, p)).collect();
    let ngm = mp(c, &ng);
    let frob = low.frobenius(c).unwrap();
    let frob_high = high.frobenius(c).unwrap();
    let at = AtPrime {
        f: &f,
        low: &low,
        frob: &frob,
        frob_high: &frob_high,
        model: &mm,
        de_rham: &dd,
        w0: &w0m,
        newton: (&nsm, &ngm, nm),
    };
    let data = frobenius_data(c, &at).unwrap();
    Setup {
        f: f.clone(),
        model: mm,
        de_rham: dd,
        w0: w0m,
        a: data.a_sigma,
        fs: data.f,
        frob: frob_high,
    }
}

fn rational_point(c: &mut Ctx, f: &PaField, x: i64, y: i64) -> Point {
    Point {
        x: f.of_integer(c, &BigInt::from(x)).unwrap(),
        y: f.of_integer(c, &BigInt::from(y)).unwrap(),
    }
}

fn residue(c: &mut Ctx, f: &PaField, v: &Pa, k: u32) -> BigInt {
    let g = f.to_gr(c, v).unwrap();
    g.0[0].div_rem_euclid(&BigInt::from(f.gr.p()).pow(k as u64)).1
}

#[test]
fn rational_divisors_at_5_and_7() {
    let c = &mut ctx();
    for (p, want) in [(5u64, 321500u64), (7, 1901256)] {
        let s = setup(c, p);
        let ig = Integrator {
            base: &s.f,
            model: &s.model,
            de_rham: &s.de_rham,
            w0: &s.w0,
            a: &s.a,
            f: &s.fs,
            p,
            terms: 16,
        };
        let orbits = alloc::vec![
            Orbit {
                multiplicity: 1,
                field: s.f.clone(),
                frob: s.frob.clone(),
                k: 1,
                point: rational_point(c, &s.f, -2, 3),
            },
            Orbit {
                multiplicity: -1,
                field: s.f.clone(),
                frob: s.frob.clone(),
                k: 1,
                point: rational_point(c, &s.f, -1, 4),
            },
        ];
        let v = ig.integrate(c, &orbits).unwrap();
        let k = 6;
        let modulus = BigInt::from(p).pow(k as u64);
        assert_eq!(
            residue(c, &s.f, &v[0], k),
            BigInt::from(want).div_rem_euclid(&modulus).1,
            "p = {p}"
        );
    }
}

#[test]
fn an_orbit_over_q25() {
    let c = &mut ctx();
    let s = setup(c, 5);
    let ig = Integrator {
        base: &s.f,
        model: &s.model,
        de_rham: &s.de_rham,
        w0: &s.w0,
        a: &s.a,
        f: &s.fs,
        p: 5,
        terms: 16,
    };
    let level = s.f.gr.level();
    let g2 = gr(c, 5, level, &[3, 0, 1], &[-2, 0, 1]);
    let k = PaField::new(g2.clone(), level as i64);
    let frob2 = g2.frobenius(c).unwrap();
    // x = 1 + t (t² = 2), y² = x³ + 17 = 24 + 5t, y ≡ 2.
    let tt = g2.generator(c).unwrap();
    let one = g2.one();
    let xg = g2.add(c, &one, &tt).unwrap();
    let x = k.of_gr(c, &xg).unwrap();
    let x3 = k.mul(c, &x, &x).unwrap();
    let x3 = k.mul(c, &x3, &x).unwrap();
    let seventeen = k.of_integer(c, &BigInt::from(17u64)).unwrap();
    let a = k.add(c, &x3, &seventeen).unwrap();
    let mut y = k.of_integer(c, &BigInt::from(2u64)).unwrap();
    let two = k.of_integer(c, &BigInt::from(2u64)).unwrap();
    let half = k.inverse(c, &two).unwrap();
    for _ in 0..8 {
        let yi = k.inverse(c, &y).unwrap();
        let t = k.mul(c, &a, &yi).unwrap();
        let t = k.add(c, &y, &t).unwrap();
        y = k.mul(c, &t, &half).unwrap();
    }
    let orbits = alloc::vec![
        Orbit {
            multiplicity: 1,
            field: k.clone(),
            frob: frob2,
            k: 2,
            point: Point { x, y },
        },
        Orbit {
            multiplicity: -2,
            field: s.f.clone(),
            frob: s.frob.clone(),
            k: 1,
            point: rational_point(c, &s.f, -1, 4),
        },
    ];
    let v = ig.integrate(c, &orbits).unwrap();
    let kk = 6;
    let modulus = BigInt::from(5u64).pow(kk as u64);
    assert_eq!(
        residue(c, &s.f, &v[0], kk),
        BigInt::from(278785u64).div_rem_euclid(&modulus).1
    );
}

/// Torsion divisors have vanishing holomorphic integrals: (2, 3) − (0, 1) on y² = x³ + 1 at 5 (orders 6 and 3), and
/// Leprévost's P − Q (29-torsion; Balakrishnan–Bradshaw–Kedlaya 2010, Ex. 21) on Y² = 16x⁵ + 33x⁴ + 12x³ + 6x² −
/// 4x + 1 (Y = 4y) at 11, both holomorphic forms.
#[test]
fn torsion_divisors_integrate_to_zero() {
    let c = &mut ctx();
    for (p, f, delta, a, b, g) in [
        (
            5u64,
            alloc::vec![1i64, 0, 0, 1],
            2u64,
            (2i64, 3i64),
            (0i64, 1i64),
            1usize,
        ),
        (11, alloc::vec![1, -4, 6, 12, 33, 16], 3, (-1, 4), (0, 1), 2),
    ] {
        let s = setup_curve(c, p, &f, delta);
        let ig = Integrator {
            base: &s.f,
            model: &s.model,
            de_rham: &s.de_rham,
            w0: &s.w0,
            a: &s.a,
            f: &s.fs,
            p,
            terms: 16,
        };
        let orbits = alloc::vec![
            Orbit {
                multiplicity: 1,
                field: s.f.clone(),
                frob: s.frob.clone(),
                k: 1,
                point: rational_point(c, &s.f, a.0, a.1),
            },
            Orbit {
                multiplicity: -1,
                field: s.f.clone(),
                frob: s.frob.clone(),
                k: 1,
                point: rational_point(c, &s.f, b.0, b.1),
            },
        ];
        let v = ig.integrate(c, &orbits).unwrap();
        for (i, vi) in v.iter().take(g).enumerate() {
            assert!(
                s.f.valuation(vi).is_none_or(|e| e >= 6),
                "p = {p}: holomorphic integral {i} vanishes"
            );
        }
    }
}
