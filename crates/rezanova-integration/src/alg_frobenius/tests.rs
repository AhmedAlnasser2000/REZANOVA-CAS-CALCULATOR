// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L55 tests: Frobenius on H¹_dR against point counts and the prototype — y² = x³ + 17 at 5 (T² + 5) and 7
//! (T² + 5T + 7), y² = x⁵ − x + 1 at 7 (T⁴ − T³ − 7T + 49), Balakrishnan–Tuitman's genus-4 y³ = f at 7 (the
//! prototype's degree-8 polynomial), and the semilinear iterate over GR(5^N, 2): A_q = A_σ² with trace −10, det 25.

use super::*;
use crate::alg_coleman_model::{EtaTable, model, newton_data, w0_over_r};
use crate::alg_de_rham::de_rham;
use crate::execution::Limits;
use crate::field::RationalField;
use crate::fq::{Fq, FqE};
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

#[allow(clippy::needless_range_loop, reason = "the table's indices")]
fn superelliptic(c: &mut Ctx, n: usize, f: &[i64], weights: &[u64]) -> EtaTable<Rational> {
    let x = PolyRing::new(RationalField, "x").unwrap();
    let fp = x.make(c, f.iter().map(|v| q(*v)).collect()).unwrap();
    let mut eta = vec![vec![vec![x.zero(); n]; n]; n];
    for a in 0..n {
        for b in 0..n {
            let s = a + b;
            if s < n {
                eta[a][s][b] = x.one();
            } else {
                eta[a][s - n][b] = fp.clone();
            }
        }
    }
    EtaTable {
        n,
        weights: weights.to_vec(),
        eta,
    }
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

/// The characteristic polynomial of A_q, low first, as integers modulo p^k in (−p^k/2, p^k/2].
#[allow(clippy::too_many_arguments)]
fn charpoly(
    c: &mut Ctx,
    n: usize,
    fx: &[i64],
    weights: &[u64],
    p: u64,
    level: u32,
    phi: (&[u64], &[i64]),
    k: u32,
) -> Vec<BigInt> {
    let t = superelliptic(c, n, fx, weights);
    let m = model(c, &RationalField, &t).unwrap();
    let d = de_rham(c, &RationalField, &m).unwrap();
    let w0 = w0_over_r(c, &RationalField, &m).unwrap();
    let (ns, ng, nm) = newton_data(c, &RationalField, &m).unwrap();
    let high = gr(c, p, level + 14, phi.0, phi.1);
    let low = gr(c, p, level, phi.0, phi.1);
    let f = PaField::new(high.clone(), (level + 14) as i64);
    let embed = |c: &mut Ctx, v: &Rational| -> Res<Pa> {
        let a = f.of_integer(c, v.numerator())?;
        let b = f.of_integer(c, v.denominator())?;
        let bi = f.inverse(c, &b)?;
        f.mul(c, &a, &bi)
    };
    let mm = map_model(c, &f, &m, &embed).unwrap();
    let (dd, _) = map_de_rham(c, &f, &d, &embed).unwrap();
    let x = PolyRing::new(f.clone(), "x").unwrap();
    let w0m: Vec<Vec<(Poly<Pa>, u64)>> = w0
        .iter()
        .map(|row| {
            row.iter()
                .map(|(p, a)| (map_poly(c, &x, p, &embed).unwrap(), *a))
                .collect()
        })
        .collect();
    let nsm: Vec<Poly<Pa>> = ns.iter().map(|p| map_poly(c, &x, p, &embed).unwrap()).collect();
    let ngm = map_poly(c, &x, &ng, &embed).unwrap();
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
    for row in &data.third {
        for v in row {
            assert!(
                f.valuation(v).is_none_or(|e| e >= k as i64),
                "third-kind coordinates vanish"
            );
        }
    }
    let aq = a_q(c, &f, &frob_high, &data.a_sigma, phi.0.len() - 1).unwrap();
    let cp = characteristic(c, &f, &aq).unwrap();
    let modulus = BigInt::from(p).pow(k as u64);
    let half = modulus.div_rem_euclid(&BigInt::from(2u64)).0;
    cp.iter()
        .map(|v| {
            let g = f.to_gr(c, v).unwrap();
            assert!(
                g.0[1..].iter().all(|x| x.div_rem_euclid(&modulus).1.is_zero()),
                "a p-adic integer"
            );
            let r = g.0[0].div_rem_euclid(&modulus).1;
            if r > half { r - modulus.clone() } else { r }
        })
        .collect()
}

fn ints(v: &[i64]) -> Vec<BigInt> {
    v.iter().map(|x| BigInt::from(*x)).collect()
}

#[test]
fn elliptic_frobenius_at_5_and_7() {
    let c = &mut ctx();
    let lin: (&[u64], &[i64]) = (&[0, 1], &[0, 1]);
    assert_eq!(charpoly(c, 2, &[17, 0, 0, 1], &[0, 2], 5, 8, lin, 5), ints(&[5, 0, 1]));
    assert_eq!(charpoly(c, 2, &[17, 0, 0, 1], &[0, 2], 7, 8, lin, 5), ints(&[7, 5, 1]));
}

#[test]
fn genus_two_and_four() {
    let c = &mut ctx();
    let lin: (&[u64], &[i64]) = (&[0, 1], &[0, 1]);
    assert_eq!(
        charpoly(c, 2, &[1, -1, 0, 0, 0, 1], &[0, 3], 7, 8, lin, 5),
        ints(&[49, -7, 0, -1, 1])
    );
    assert_eq!(
        charpoly(c, 3, &[0, -3, -2, -2, -2, 1], &[0, 2, 4], 7, 9, lin, 5),
        ints(&[2401, 686, -245, -56, 5, -8, -5, 2, 1])
    );
}

#[test]
fn the_semilinear_iterate_over_gr_25() {
    let c = &mut ctx();
    // The prime 5 seen through GR(5^N, 2): A_25 = A_5², trace a_5² − 2·5 = −10, det 25.
    let quad: (&[u64], &[i64]) = (&[3, 0, 1], &[-2, 0, 1]);
    assert_eq!(
        charpoly(c, 2, &[17, 0, 0, 1], &[0, 2], 5, 8, quad, 5),
        ints(&[25, 10, 1])
    );
}
