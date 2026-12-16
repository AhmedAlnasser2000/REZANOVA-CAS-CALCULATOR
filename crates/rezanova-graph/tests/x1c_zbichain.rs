// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! X1c (X1 specification §2): the resultant, the signed subresultant chain and the chains of the truncations in two
//! variables against the referee (values at integer points from the X1b referee, interpolated exactly), the referee
//! against the Sylvester matrix over Z[x], degree drops planted at the first prime's grid points, and the check prime's
//! fault path. The large sets run optimized in `npm run test:rust-core`.

mod support;

use rezanova_bigint::BigInt;
use rezanova_graph::exact::bounds::{FRAC, log2_lower};
use rezanova_graph::exact::degrees::subresultant_range;
use rezanova_graph::exact::fault::Fault;
use rezanova_graph::exact::primes::PrimeStream;
use rezanova_graph::exact::zbichain::{
    discriminant_chain, resultant_x, resultant_y, resultant_y_assuming_bits, signed_principal_coefficients,
    signed_subresultant, truncation_chains,
};
use rezanova_graph::exact::zbipoly::{self, ZBiPoly};
use rezanova_graph::exact::zpoly::{self, ZPoly};
use support::bivariate::{
    resultant_y as referee_resultant, resultant_y_by_definition, signed_chain_y, signed_subresultant_y_by_definition,
};
use support::{LARGE, Rng, SMALL};

fn big(rng: &mut Rng, bits: u64) -> BigInt {
    let k = rng.below(bits + 1);
    rng.big(k)
}

fn bi(rng: &mut Rng, m: usize, dx: usize, bits: u64, sparse: bool) -> ZBiPoly {
    loop {
        let mut f: ZBiPoly = (0..=m)
            .map(|_| {
                let mut c: ZPoly = (0..=dx)
                    .map(|_| {
                        if sparse && rng.below(3) > 0 {
                            BigInt::ZERO
                        } else {
                            big(rng, bits)
                        }
                    })
                    .collect();
                zpoly::trim(&mut c);
                c
            })
            .collect();
        if f[m].is_empty() {
            f[m] = vec![BigInt::from(1 + rng.below(5))];
        }
        zbipoly::trim(&mut f);
        if f.len() == m + 1 {
            return f;
        }
    }
}

fn int(v: i64) -> BigInt {
    BigInt::from(v)
}

/// `Σ c_{ij} x^i y^j` from `(i, j, c)`.
fn terms(t: &[(usize, usize, i64)]) -> ZBiPoly {
    let my = t.iter().map(|x| x.1).max().unwrap_or(0);
    let mut f: ZBiPoly = vec![Vec::new(); my + 1];
    for &(i, j, c) in t {
        if f[j].len() <= i {
            f[j].resize(i + 1, BigInt::ZERO);
        }
        f[j][i] = &f[j][i] + &int(c);
    }
    zbipoly::trim(&mut f);
    f
}

/// The structured families of the benchmark, as pairs `(F, ∂_y F)`'s `F` (`deg_y F ≥ 2`).
fn families() -> Vec<ZBiPoly> {
    vec![
        terms(&[(0, 5, 1), (3, 0, 1), (1, 0, -2)]), // y^5 + x^3 − 2x: a defective chain
        terms(&[(0, 2, 1), (1, 0, -1)]),            // y² − x
        terms(&[(1, 2, 1), (0, 2, -1), (0, 0, 1)]), // (x − 1)y² + 1: lc_y vanishes at 1
        terms(&[(2, 2, 1), (0, 2, 1), (1, 1, 3), (0, 0, -1)]), // (x² + 1)y² + 3xy − 1
        terms(&[(4, 0, 1), (0, 4, 1), (2, 2, -3), (0, 0, -1)]), // x⁴ + y⁴ − 3x²y² − 1
        terms(&[(0, 3, 4), (0, 1, -3), (2, 0, -1), (0, 0, 1)]), // Lissajous-like: 4y³ − 3y − x² + 1
        terms(&[(0, 2, 1), (1, 1, -1), (2, 0, 1), (3, 0, -1)]), // a logistic-like cubic
        // a product curve: (y² − x)(x − 1)(y + x)
        zbipoly::mul(
            &zbipoly::mul(&terms(&[(0, 2, 1), (1, 0, -1)]), &terms(&[(1, 0, 1), (0, 0, -1)])),
            &terms(&[(0, 1, 1), (1, 0, 1)]),
        ),
        // a repeated component: (y² − x)²(y − 1)
        zbipoly::mul(
            &zbipoly::mul(&terms(&[(0, 2, 1), (1, 0, -1)]), &terms(&[(0, 2, 1), (1, 0, -1)])),
            &terms(&[(0, 1, 1), (0, 0, -1)]),
        ),
    ]
}

#[test]
fn the_referee_is_the_sylvester_matrix_over_z_x() {
    let mut rng = Rng::new(0x1c_1001);
    for _ in 0..30 {
        let (m, n) = (1 + rng.below(4) as usize, 1 + rng.below(4) as usize);
        let (dp, dq) = (rng.below(3) as usize, rng.below(3) as usize);
        let sparse = rng.below(2) == 0;
        let p = bi(&mut rng, m, dp, 12, sparse);
        let q = bi(&mut rng, n, dq, 12, false);
        assert_eq!(referee_resultant(&p, &q), resultant_y_by_definition(&p, &q), "Res_y");
        if m > n {
            let chain = signed_chain_y(&p, &q);
            for (j, s) in chain.iter().enumerate() {
                assert_eq!(s, &signed_subresultant_y_by_definition(&p, &q, j), "sResP_{j}");
            }
        }
    }
}

fn resultants(count: usize, max_deg: u64, max_dx: u64, max_bits: u64, seed: u64) {
    let mut rng = Rng::new(seed);
    for case in 0..count {
        let m = rng.below(max_deg + 1) as usize;
        let n = rng.below(max_deg + 1) as usize;
        let (dp, dq) = (rng.below(max_dx + 1) as usize, rng.below(max_dx + 1) as usize);
        let bits = 1 + rng.below(max_bits);
        let sparse = case % 2 == 1;
        let p = bi(&mut rng, m, dp, bits, sparse);
        let q = bi(&mut rng, n, dq, bits, sparse);
        let want = if m == 0 || n == 0 {
            // constants in y: the definition directly
            let (base, e) = if n == 0 { (&q[0], m) } else { (&p[0], n) };
            (0..e).fold(vec![BigInt::ONE], |acc, _| zpoly::mul(&acc, base))
        } else {
            referee_resultant(&p, &q)
        };
        assert_eq!(resultant_y(&p, &q).expect("no fault"), want, "Res_y of {p:?}, {q:?}");
    }
}

#[test]
fn resultants_match_the_referee() {
    resultants(60, 4, 3, 120, 0x1c_1002);
    assert_eq!(
        resultant_y(&ZBiPoly::new(), &terms(&[(0, 1, 1)])).expect("no fault"),
        ZPoly::new()
    );
}

#[test]
#[ignore = "large set: run optimized by npm run test:rust-core"]
fn resultants_match_the_referee_large() {
    resultants(LARGE / 1_000, 7, 6, 400, 0x1c_1003);
}

fn chains(count: usize, max_deg: u64, max_dx: u64, max_bits: u64, seed: u64) {
    let mut rng = Rng::new(seed);
    for case in 0..count {
        let m = 2 + rng.below(max_deg - 1) as usize;
        let n = 1 + rng.below(m as u64 - 1) as usize;
        let (dp, dq) = (rng.below(max_dx + 1) as usize, rng.below(max_dx + 1) as usize);
        let bits = 1 + rng.below(max_bits);
        let (p, q) = match case % 3 {
            0 => (bi(&mut rng, m, dp, bits, false), bi(&mut rng, n, dq, bits, false)),
            1 => (bi(&mut rng, m, dp, bits, true), bi(&mut rng, n, dq, bits, true)),
            _ => {
                // a common component: Res = 0 and low principal coefficients vanish
                let dc = 1 + rng.below(n as u64) as usize;
                let c = bi(&mut rng, dc, 1, bits.min(20), false);
                let a = zbipoly::mul(&bi(&mut rng, m - dc, dp, bits, false), &c);
                let b = zbipoly::mul(&bi(&mut rng, n - dc, dq, bits, false), &c);
                if b.len() >= a.len() || b.len() < 2 {
                    continue;
                }
                (a, b)
            }
        };
        let referee = signed_chain_y(&p, &q);
        let n = q.len() - 1;
        let principal = signed_principal_coefficients(&p, &q).expect("no fault");
        for j in 0..=n {
            assert_eq!(principal[j], referee[j].get(j).cloned().unwrap_or_default(), "sRes_{j}");
        }
        let j = rng.below(n as u64 + 1) as usize;
        assert_eq!(
            signed_subresultant(&p, &q, j).expect("no fault"),
            referee[j],
            "sResP_{j}"
        );
    }
}

#[test]
fn chains_match_the_referee() {
    chains(SMALL / 30, 5, 3, 100, 0x1c_1004);
}

#[test]
#[ignore = "large set: run optimized by npm run test:rust-core"]
fn chains_match_the_referee_large() {
    chains(LARGE / 1_000, 8, 5, 300, 0x1c_1005);
}

#[test]
fn the_families_discriminant_and_truncation_chains() {
    for f in families() {
        let d = f.len() - 1;
        let fy = zbipoly::derivative_y(&f);
        let direct = signed_principal_coefficients(&f, &fy).expect("no fault");
        let referee = signed_chain_y(&f, &fy);
        for j in 0..d {
            assert_eq!(
                direct[j],
                referee[j].get(j).cloned().unwrap_or_default(),
                "sRes_{j}(F, F_y) of {f:?}"
            );
        }
        assert_eq!(
            discriminant_chain(&f).expect("no fault"),
            direct,
            "F_y read from F's values"
        );
        // every truncation with a nonzero top coefficient
        let ells: Vec<usize> = (1..=d).filter(|&l| !f[l].is_empty() && l >= 1).collect();
        let chains = truncation_chains(&f, &ells).expect("no fault");
        for (k, &l) in ells.iter().enumerate() {
            let fl = zbipoly::truncate_y(&f, l);
            let dl = zbipoly::derivative_y(&fl);
            if l >= 2 {
                assert_eq!(
                    chains[k],
                    signed_principal_coefficients(&fl, &dl).expect("no fault"),
                    "F_{l}"
                );
            } else {
                // ℓ = 1: sRes_0(F_1, ∂F_1) = ε_1·Res = Res(a₁y + a₀, a₁) = a₁
                assert_eq!(chains[k], vec![fl[1].clone()], "F_1");
            }
        }
        // the resultant in x is the resultant in y of the exchanged pair
        let g = terms(&[(0, 1, 1), (1, 0, 2), (0, 0, -1)]);
        assert_eq!(
            resultant_x(&f, &g).expect("no fault"),
            referee_resultant(&zbipoly::swap(&f), &zbipoly::swap(&g)),
            "Res_x"
        );
    }
}

/// The pair with the leading coefficient of `P` (if `in_p`) and of `Q` (if `in_q`) replaced by `x − g`, `g` the primitive
/// root of the first prime a resultant of these degrees takes: its first grid point is `g` itself (the coset `t = 1`,
/// `ω⁰ = 1`), so the planted leading coefficients vanish there.
fn drop_at_first_point(p: &ZBiPoly, q: &ZBiPoly, in_p: bool, in_q: bool) -> (ZBiPoly, ZBiPoly) {
    let set = |f: &ZBiPoly, on: bool, c: i64| -> ZBiPoly {
        let mut f = f.clone();
        if on {
            let m = f.len() - 1;
            f[m] = vec![int(-c), int(1)];
        }
        f
    };
    let (pp, qq) = (set(p, in_p, 1), set(q, in_q, 1));
    let range = subresultant_range(&pp, &qq, 0, 0).expect("not identically zero");
    let k = range.points().next_power_of_two().trailing_zeros().max(1);
    let avoid = &zpoly::content(pp.last().expect("p")) * &zpoly::content(qq.last().expect("q"));
    let g = PrimeStream::new(k).next_avoiding(&avoid).g as i64;
    (set(p, in_p, g), set(q, in_q, g))
}

#[test]
fn degree_drops_at_the_grid_points() {
    let mut rng = Rng::new(0x1c_1006);
    for case in 0..24 {
        let (m, n) = (2 + rng.below(3) as usize, 1 + rng.below(2) as usize);
        let p0 = bi(&mut rng, m, 2, 30, false);
        let q0 = bi(&mut rng, n, 2, 30, false);
        let (p, q) = match case % 3 {
            0 => drop_at_first_point(&p0, &q0, true, false),
            1 => drop_at_first_point(&p0, &q0, false, true),
            _ => drop_at_first_point(&p0, &q0, true, true),
        };
        assert_eq!(
            resultant_y(&p, &q).expect("no fault"),
            referee_resultant(&p, &q),
            "Res_y with a drop"
        );
        // the swapped order takes the other branch of the lemma
        assert_eq!(
            resultant_y(&q, &p).expect("no fault"),
            referee_resultant(&q, &p),
            "Res_y(Q, P) with a drop"
        );
        if m > n {
            // the chain's coset search leaves the point; the values must not change
            let referee = signed_chain_y(&p, &q);
            let principal = signed_principal_coefficients(&p, &q).expect("no fault");
            for j in 0..=n {
                assert_eq!(principal[j], referee[j].get(j).cloned().unwrap_or_default(), "sRes_{j}");
            }
        }
    }
}

#[test]
fn a_bound_at_a_primes_boundary_is_enough() {
    // Res_y(y, y + v) = v with |v| = 2^b − 1 and b the size of the first j primes of the run's stream: the primes must
    // exceed 2^{1+b}, so j primes are one short and a driver that stops early gives a wrong value (the check prime's
    // fault)
    let mut stream = PrimeStream::new(1);
    let mut have = 0u64;
    for _ in 0..6 {
        have += log2_lower(&BigInt::from(stream.next_avoiding(&BigInt::ONE).p));
        let b = have >> FRAC;
        let v = &BigInt::ONE.shl(b) - &BigInt::ONE;
        let p: ZBiPoly = vec![vec![], vec![int(1)]];
        let q: ZBiPoly = vec![vec![v.clone()], vec![int(1)]];
        let r = resultant_y(&p, &q).expect("no fault");
        assert_eq!(r, vec![v.clone()], "Res_y(y, y + v) = v");
        assert_eq!(
            resultant_y_assuming_bits(&p, &q, b).expect("the bound holds the answer"),
            r,
            "{b} bits"
        );
    }
}

#[test]
fn a_bound_too_small_is_a_fault() {
    let mut rng = Rng::new(0x1c_1007);
    let p = bi(&mut rng, 3, 2, 200, false);
    let q = bi(&mut rng, 2, 2, 200, false);
    assert_eq!(resultant_y_assuming_bits(&p, &q, 8), Err(Fault::CheckPrime));
    assert_eq!(
        resultant_y_assuming_bits(&p, &q, 4_000).expect("a generous bound"),
        resultant_y(&p, &q).expect("no fault")
    );
}

/// The primitive root of the first prime a chain of `(P, Q)` takes (its points: the most any `sRes_j` needs).
fn chain_root(p: &ZBiPoly, q: &ZBiPoly) -> i64 {
    let n = q.len() - 1;
    let points = (0..=n)
        .filter_map(|j| subresultant_range(p, q, j, j))
        .map(|r| r.points())
        .max()
        .unwrap_or(1);
    let k = points.next_power_of_two().trailing_zeros().max(1);
    let avoid = &zpoly::content(p.last().expect("p")) * &zpoly::content(q.last().expect("q"));
    PrimeStream::new(k).next_avoiding(&avoid).g as i64
}

#[test]
fn the_chains_guard_their_first_grid_point() {
    let mut rng = Rng::new(0x1c_1008);
    for _ in 0..8 {
        let (m, n) = (3 + rng.below(2) as usize, 1 + rng.below(2) as usize);
        let p0 = bi(&mut rng, m, 2, 20, false);
        let q = bi(&mut rng, n, 2, 20, false);
        // lc_y P = x − g at the chain's own first prime: its first coset is passed over
        let mut p = p0.clone();
        p[m] = vec![int(-1), int(1)];
        let g = chain_root(&p, &q);
        p[m] = vec![int(-g), int(1)];
        let referee = signed_chain_y(&p, &q);
        let principal = signed_principal_coefficients(&p, &q).expect("no fault");
        for j in 0..=n {
            assert_eq!(principal[j], referee[j].get(j).cloned().unwrap_or_default(), "sRes_{j}");
        }
        // the discriminant chain, whose ∂_y F comes from F's values, guarded the same way
        let mut f = p0.clone();
        f[m] = vec![int(-1), int(1)];
        let g = chain_root(&f, &zbipoly::derivative_y(&f));
        f[m] = vec![int(-g), int(1)];
        let fy = zbipoly::derivative_y(&f);
        let referee = signed_chain_y(&f, &fy);
        let chain = discriminant_chain(&f).expect("no fault");
        for j in 0..m {
            assert_eq!(
                chain[j],
                referee[j].get(j).cloned().unwrap_or_default(),
                "sRes_{j}(F, F_y)"
            );
        }
        // a truncation F_ℓ (ℓ < deg_y F) whose top coefficient vanishes at the run's first point
        let l = m - 1;
        let mut t = p0.clone();
        t[l] = vec![int(-1), int(1)];
        let both = [l, m];
        let points = |f: &ZBiPoly, l: usize| {
            let fl = zbipoly::truncate_y(f, l);
            let dl = zbipoly::derivative_y(&fl);
            (0..l)
                .filter_map(|j| subresultant_range(&fl, &dl, j, j))
                .map(|r| r.points())
                .max()
                .unwrap_or(1)
        };
        let k = both
            .iter()
            .map(|&l| points(&t, l))
            .max()
            .unwrap()
            .next_power_of_two()
            .trailing_zeros()
            .max(1);
        let avoid =
            &(&zpoly::content(&t[l]) * &BigInt::from(l as u64)) * &(&zpoly::content(&t[m]) * &BigInt::from(m as u64));
        let g = PrimeStream::new(k).next_avoiding(&avoid).g as i64;
        t[l] = vec![int(-g), int(1)];
        let chains = truncation_chains(&t, &both).expect("no fault");
        for (c, &l) in chains.iter().zip(&both) {
            let fl = zbipoly::truncate_y(&t, l);
            let dl = zbipoly::derivative_y(&fl);
            let referee = signed_chain_y(&fl, &dl);
            for j in 0..l {
                assert_eq!(
                    c[j],
                    referee[j].get(j).cloned().unwrap_or_default(),
                    "sRes_{j}(F_{l}, ∂F_{l})"
                );
            }
        }
    }
}
