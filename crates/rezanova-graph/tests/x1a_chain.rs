// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! X1a (X1 specification §2): the subresultant sequence over GF(p) against its determinant definitions (BPR, Notation
//! 8.29), the lockstep tiles against the one-point chain, and the polynomial arithmetic, gcd and Yun's square-free
//! split against independent references. The large sets run optimized in `npm run test:rust-core`.

mod support;

use rezanova_graph::exact::chain::{
    principal_unsigned, resultant, signed_principal_coefficients, signed_subresultants, subresultants_unsigned,
};
use rezanova_graph::exact::field::{Fp31, PrimeField, elements};
use rezanova_graph::exact::field62::Fp62;
use rezanova_graph::exact::poly;
use rezanova_graph::exact::primes::fourier_primes;
use rezanova_graph::exact::tile::{TILE, principal_tile};
use support::modular::{padd, pmul, poly as random_poly, resultant_det, subm, subresultants_det, trimmed};
use support::{Rng, SMALL};

fn values<F: PrimeField>(f: &F, x: &[F::Elem]) -> Vec<u64> {
    x.iter().map(|&e| f.value(e)).collect()
}

/// A strictly decreasing degree sequence from `top`: steps of 1 mostly, gaps of 2 to 4 sometimes, ending at
/// `end` (0 for coprime pairs).
fn degree_sequence(rng: &mut Rng, top: usize, end: usize) -> Vec<usize> {
    let mut degs = vec![top];
    let mut d = top;
    while d > end {
        let step = if rng.below(3) == 0 {
            2 + rng.below(3) as usize
        } else {
            1
        };
        d = d.saturating_sub(step).max(end);
        degs.push(d);
    }
    degs
}

/// `(r_0, r_1)` whose Euclidean remainder sequence has exactly the degrees `degs` (at least two), its last remainder
/// `r_l` being their gcd up to a constant: `r_{i−2} = q_i·r_{i−1} + r_i`, built backwards from `r_{l−1} = q·r_l`.
fn planted(rng: &mut Rng, degs: &[usize], m: u64) -> (Vec<u64>, Vec<u64>) {
    let l = degs.len() - 1;
    let mut later = random_poly(rng, degs[l], m);
    let mut earlier = pmul(&random_poly(rng, degs[l - 1] - degs[l], m), &later, m);
    for i in (2..=l).rev() {
        let q = random_poly(rng, degs[i - 2] - degs[i - 1], m);
        let r = padd(&pmul(&q, &earlier, m), &later, m);
        later = earlier;
        earlier = r;
    }
    (earlier, later)
}

/// Every chain function on `(P, Q)`, `deg Q < deg P`, against the determinants.
fn check_chain<F: PrimeField>(f: &F, a: &[u64], b: &[u64]) {
    let m = f.modulus();
    let (x, y) = (elements(f, a), elements(f, b));
    let unsigned = subresultants_det(a, b, m, false);
    let signed = subresultants_det(a, b, m, true);
    let got: Vec<Vec<u64>> = subresultants_unsigned(f, &x, &y).iter().map(|s| values(f, s)).collect();
    assert_eq!(got, unsigned, "S_j of {a:?}, {b:?} mod {m}");
    let got: Vec<Vec<u64>> = signed_subresultants(f, &x, &y).iter().map(|s| values(f, s)).collect();
    assert_eq!(got, signed, "sResP_j of {a:?}, {b:?} mod {m}");
    let coeff = |s: &Vec<u64>, j: usize| s.get(j).copied().unwrap_or(0);
    let want: Vec<u64> = unsigned.iter().enumerate().map(|(j, s)| coeff(s, j)).collect();
    assert_eq!(
        values(f, &principal_unsigned(f, &x, &y)),
        want,
        "s_j of {a:?}, {b:?} mod {m}"
    );
    let want: Vec<u64> = signed.iter().enumerate().map(|(j, s)| coeff(s, j)).collect();
    assert_eq!(
        values(f, &signed_principal_coefficients(f, &x, &y)),
        want,
        "sRes_j of {a:?}, {b:?} mod {m}"
    );
    assert_eq!(
        f.value(resultant(f, &x, &y)),
        resultant_det(a, b, m),
        "Res of {a:?}, {b:?} mod {m}"
    );
    assert_eq!(
        f.value(resultant(f, &y, &x)),
        resultant_det(b, a, m),
        "Res of {b:?}, {a:?} mod {m}"
    );
}

fn chains<F: PrimeField>(f: &F, rng: &mut Rng, count: usize, max_deg: usize) {
    let m = f.modulus();
    for _ in 0..count {
        let p = 1 + rng.below(max_deg as u64) as usize;
        let q = rng.below(p as u64) as usize;
        if q == 0 {
            continue;
        }
        // Random pairs (over small primes their sequences are often defective on their own).
        let (a, b) = (random_poly(rng, p, m), random_poly(rng, q, m));
        check_chain(f, &a, &b);
        // Planted sequences: gaps, and common factors when the sequence ends above degree 0.
        let end = if rng.flip() { 0 } else { rng.below(q as u64) as usize };
        let mut degs = degree_sequence(rng, q, end);
        degs.insert(0, p);
        let (a, b) = planted(rng, &degs, m);
        assert_eq!((a.len() - 1, b.len() - 1), (p, q));
        check_chain(f, &a, &b);
    }
}

#[test]
fn chains_against_the_determinants() {
    let mut rng = Rng::new(0x581c_0001);
    chains(&Fp31::new(7), &mut rng, SMALL / 5, 10);
    chains(&Fp31::new(101), &mut rng, SMALL / 5, 12);
    chains(&Fp31::new(2_147_483_647), &mut rng, SMALL / 5, 12);
    chains(&Fp62::new(fourier_primes(62, 30, 1)[0]), &mut rng, SMALL / 10, 12);
    // Up to degree 40, a few.
    chains(&Fp31::new(2_013_265_921), &mut rng, 6, 40);
    chains(&Fp31::new(5), &mut rng, 6, 40);
}

#[test]
#[ignore = "large set: runs optimized in npm run test:rust-core"]
fn chains_against_the_determinants_large() {
    let mut rng = Rng::new(0x581c_0002);
    for p in [3u64, 7, 101, 65_537, 2_147_483_647] {
        chains(&Fp31::new(p as u32), &mut rng, 2_000, 16);
        chains(&Fp31::new(p as u32), &mut rng, 100, 40);
    }
    for p in fourier_primes(62, 30, 2) {
        chains(&Fp62::new(p), &mut rng, 1_000, 16);
        chains(&Fp62::new(p), &mut rng, 50, 40);
    }
}

#[test]
fn resultants_of_any_degrees() {
    // Equal degrees, the smaller first, constants, zeros and untrimmed vectors.
    let mut rng = Rng::new(0x581c_0003);
    for p in [7u64, 2_147_483_647] {
        let f = Fp31::new(p as u32);
        for _ in 0..SMALL / 5 {
            let (da, db) = (rng.below(8) as usize, rng.below(8) as usize);
            let a = if rng.below(10) == 0 {
                Vec::new()
            } else {
                random_poly(&mut rng, da, p)
            };
            let b = if rng.below(10) == 0 {
                Vec::new()
            } else {
                random_poly(&mut rng, db, p)
            };
            let want = resultant_det(&a, &b, p);
            let (mut x, mut y) = (elements(&f, &a), elements(&f, &b));
            assert_eq!(f.value(resultant(&f, &x, &y)), want, "Res({a:?}, {b:?}) mod {p}");
            x.push(f.zero());
            y.extend([f.zero(), f.zero()]);
            assert_eq!(
                f.value(resultant(&f, &x, &y)),
                want,
                "untrimmed Res({a:?}, {b:?}) mod {p}"
            );
        }
    }
}

/// `t` lanes of pairs into a tile's rows (`row c` holds `x^c` of every lane).
fn rows(pairs: &[(Vec<u64>, Vec<u64>)], first: bool, len: usize) -> Vec<u64> {
    let t = pairs.len();
    let mut out = vec![0u64; len * t];
    for (l, (a, b)) in pairs.iter().enumerate() {
        let p = if first { a } else { b };
        for (c, &v) in p.iter().enumerate() {
            out[c * t + l] = v;
        }
    }
    out
}

/// Runs the tile on `pairs` (all of degrees `m`, `n`); when it accepts, every lane must be the one-point chain's.
fn run_tile(f: &Fp31, pairs: &[(Vec<u64>, Vec<u64>)], m: usize, n: usize) -> bool {
    let t = pairs.len();
    let a = elements(f, &rows(pairs, true, m + 1));
    let b = elements(f, &rows(pairs, false, n + 1));
    let mut out = vec![0u32; (n + 1) * t];
    let accepted = principal_tile(f, t, m, n, &a, &b, &mut out);
    if accepted {
        for (l, (pa, pb)) in pairs.iter().enumerate() {
            let want = values(f, &principal_unsigned(f, &elements(f, pa), &elements(f, pb)));
            let got: Vec<u64> = (0..=n).map(|j| f.value(out[j * t + l])).collect();
            assert_eq!(got, want, "lane {l} of {t}");
        }
    }
    accepted
}

#[test]
fn tiles_against_the_one_point_chain() {
    let mut rng = Rng::new(0x581c_0004);
    let p = 2_013_265_921u64;
    let f = Fp31::new(p as u32);
    for &t in &[1usize, 3, 4, 5, 8, TILE] {
        for _ in 0..6 {
            // Generic: random pairs with deg B = deg A − 1, and with a gap at the first step.
            for gap in [1usize, 3] {
                let m = gap + 1 + rng.below(20) as usize;
                let n = m - gap;
                let pairs: Vec<_> = (0..t)
                    .map(|_| (random_poly(&mut rng, m, p), random_poly(&mut rng, n, p)))
                    .collect();
                assert!(run_tile(&f, &pairs, m, n), "generic tile of {t}, degrees {m}, {n}");
            }
            // A common defective pattern, and a common factor in every lane.
            for end in [0usize, 2] {
                let m = 6 + rng.below(16) as usize;
                let mut degs = degree_sequence(&mut rng, m - 1, end);
                degs.insert(0, m);
                let pairs: Vec<_> = (0..t).map(|_| planted(&mut rng, &degs, p)).collect();
                assert!(run_tile(&f, &pairs, m, m - 1), "common pattern {degs:?} in {t} lanes");
            }
        }
    }
    // Divergence: one lane leaves the pattern; a lane with a common factor among coprime ones; a vanishing leading
    // coefficient of A or of B in one lane. The tile declines and the lanes go one by one.
    for &t in &[2usize, 4, 5, TILE] {
        let m = 12;
        let generic = |rng: &mut Rng| (random_poly(rng, m, p), random_poly(rng, m - 1, p));
        let lane = rng.below(t as u64) as usize;
        let mut pairs: Vec<_> = (0..t).map(|_| generic(&mut rng)).collect();
        pairs[lane] = planted(&mut rng, &[12, 11, 9, 8, 5, 0], p);
        assert!(!run_tile(&f, &pairs, m, m - 1), "a diverging lane");
        let mut pairs: Vec<_> = (0..t).map(|_| generic(&mut rng)).collect();
        pairs[lane] = planted(&mut rng, &[12, 11, 10, 9, 8, 7, 6, 5, 4, 3], p);
        assert!(!run_tile(&f, &pairs, m, m - 1), "a lane with a common factor");
        let mut pairs: Vec<_> = (0..t).map(|_| generic(&mut rng)).collect();
        pairs[lane].0[m] = 0;
        assert!(!run_tile(&f, &pairs, m, m - 1), "lc(A) vanishes in one lane");
        let mut pairs: Vec<_> = (0..t).map(|_| generic(&mut rng)).collect();
        pairs[lane].1[m - 1] = 0;
        assert!(!run_tile(&f, &pairs, m, m - 1), "lc(B) vanishes in one lane");
    }
}

#[test]
fn polynomial_arithmetic() {
    let mut rng = Rng::new(0x581c_0005);
    for p in [3u64, 101, 2_147_483_647] {
        let f = Fp31::new(p as u32);
        for _ in 0..SMALL / 5 {
            let (da, db) = (rng.below(12) as usize, rng.below(8) as usize);
            let a = if rng.below(8) == 0 {
                Vec::new()
            } else {
                random_poly(&mut rng, da, p)
            };
            let b = random_poly(&mut rng, db, p);
            let (x, y) = (elements(&f, &a), elements(&f, &b));
            assert_eq!(values(&f, &poly::mul(&f, &x, &y)), pmul(&a, &b, p));
            assert_eq!(values(&f, &poly::add(&f, &x, &y)), padd(&a, &b, p));
            let neg_b: Vec<u64> = b.iter().map(|&c| subm(0, c, p)).collect();
            assert_eq!(values(&f, &poly::sub(&f, &x, &y)), padd(&a, &neg_b, p));
            let (q, r) = poly::div_rem(&f, &x, &y).expect("B is not zero");
            let (q, r) = (values(&f, &q), values(&f, &r));
            assert!(r.len() < b.len(), "deg R < deg B");
            assert_eq!(padd(&pmul(&q, &b, p), &r, p), a, "A = Q·B + R mod {p}");
            assert_eq!(values(&f, &poly::div_exact(&f, &poly::mul(&f, &x, &y), &y).unwrap()), a);
            assert_eq!(poly::div_exact(&f, &x, &y).is_some(), r.is_empty());
            let d: Vec<u64> = trimmed(
                a.iter()
                    .enumerate()
                    .skip(1)
                    .map(|(i, &c)| support::modular::mulm(c, i as u64, p))
                    .collect(),
            );
            assert_eq!(values(&f, &poly::derivative(&f, &x)), d);
        }
        assert!(poly::div_rem(&f, &[f.one()], &[]).is_none(), "division by zero");
        let mut z = vec![f.zero(), f.one(), f.zero(), f.zero()];
        poly::trim(&f, &mut z);
        assert_eq!(z.len(), 2);
        assert_eq!(poly::degree(&z), Some(1));
        assert_eq!(poly::degree::<u32>(&[]), None);
    }
}

#[test]
fn gcds_of_planted_common_factors() {
    let mut rng = Rng::new(0x581c_0006);
    for p in [7u64, 101, 2_147_483_647] {
        let f = Fp31::new(p as u32);
        let mut seen = 0;
        while seen < SMALL / 10 {
            let (da, db, dg) = (rng.below(8) as usize, rng.below(8) as usize, rng.below(6) as usize);
            let (a, b, g) = (
                random_poly(&mut rng, da, p),
                random_poly(&mut rng, db, p),
                random_poly(&mut rng, dg, p),
            );
            if resultant_det(&a, &b, p) == 0 {
                continue;
            }
            seen += 1;
            let (ag, bg) = (pmul(&a, &g, p), pmul(&b, &g, p));
            let got = values(&f, &poly::gcd(&f, &elements(&f, &ag), &elements(&f, &bg)));
            let lc_inv = support::modular::invm(g[dg], p);
            let monic_g: Vec<u64> = g.iter().map(|&c| support::modular::mulm(c, lc_inv, p)).collect();
            assert_eq!(got, monic_g, "gcd(A·G, B·G) mod {p}");
        }
        assert!(poly::gcd(&f, &[], &[]).is_empty());
        let a = elements(&f, &[3, 0, 2]);
        assert_eq!(poly::gcd(&f, &a, &[]), poly::monic(&f, &a));
    }
}

/// Yun's split checked by its defining properties, which determine it: `a = lc·Π g_i^i`, each `g_i` monic and
/// square-free, pairwise coprime, the last nonconstant (square-free and coprime by nonzero resultants).
fn check_yun(f: &Fp31, a: &[u64]) {
    let p = f.modulus();
    let split: Vec<Vec<u64>> = poly::square_free(f, &elements(f, a))
        .iter()
        .map(|g| values(f, g))
        .collect();
    let mut product = vec![a[a.len() - 1]];
    for (i, g) in split.iter().enumerate() {
        assert_eq!(g.last(), Some(&1), "g_{} is monic", i + 1);
        for _ in 0..=i {
            product = pmul(&product, g, p);
        }
        if g.len() > 1 {
            let dg = trimmed(
                g.iter()
                    .enumerate()
                    .skip(1)
                    .map(|(k, &c)| support::modular::mulm(c, k as u64, p))
                    .collect(),
            );
            assert_ne!(resultant_det(g, &dg, p), 0, "g_{} is square-free", i + 1);
        }
        for h in &split[..i] {
            if g.len() > 1 && h.len() > 1 {
                assert_ne!(resultant_det(g, h, p), 0, "the factors are coprime");
            }
        }
    }
    assert_eq!(product, a, "a = lc·Π g_i^i mod {p}");
    if let Some(last) = split.last() {
        assert!(last.len() > 1, "the last factor is not constant");
    } else {
        assert_eq!(a.len(), 1, "a constant has no factors");
    }
}

#[test]
fn yun_square_free_splits() {
    let mut rng = Rng::new(0x581c_0007);
    for p in [101u64, 65_537, 2_147_483_647] {
        let f = Fp31::new(p as u32);
        for _ in 0..SMALL / 10 {
            // c·f_1·f_2²⋯f_k^k with random factors (sometimes constant, sometimes sharing roots).
            let k = 1 + rng.below(4) as usize;
            let mut a = vec![1 + rng.below(p - 1)];
            for i in 1..=k {
                let di = rng.below(4) as usize;
                let fi = random_poly(&mut rng, di, p);
                for _ in 0..i {
                    a = pmul(&a, &fi, p);
                }
            }
            if a.len() < p as usize {
                check_yun(&f, &a);
            }
        }
        check_yun(&f, &[5]);
        check_yun(&f, &[0, 0, 0, 1]); // x³
    }
}
