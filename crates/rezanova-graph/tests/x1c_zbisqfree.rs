// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! X1c (X1 specification §2): the certified square-free split over Z[x, y] on inputs whose split is known by
//! construction (factors proved square-free and pairwise coprime by the referee's nonzero resultants, times a content in
//! `x` with its own split), with a bad grid point and a bad prime planted at the first prime the computation takes, each
//! candidate alone, and the screen off. The large set runs optimized in `npm run test:rust-core`.

mod support;

use rezanova_bigint::BigInt;
use rezanova_graph::exact::primes::PrimeStream;
use rezanova_graph::exact::zbipoly::{self, ZBiPoly};
use rezanova_graph::exact::zbisqfree::{BiSquareFree, square_free, square_free_proposing};
use rezanova_graph::exact::zgcd::Proposals;
use rezanova_graph::exact::zpoly::{self, ZPoly};
use support::bivariate::resultant_y as referee_resultant;
use support::{LARGE, Rng};

fn big(rng: &mut Rng, bits: u64) -> BigInt {
    let k = rng.below(bits + 1);
    rng.big(k)
}

fn int(v: i64) -> BigInt {
    BigInt::from(v)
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
        f[m] = if constant_lead {
            vec![BigInt::from(1 + rng.below(9))]
        } else {
            vec![BigInt::from(1 + rng.below(5)), big(rng, 3)]
        };
        zbipoly::trim(&mut f);
        if f.len() == m + 1 {
            return zbipoly::primitive_y(&f).expect("no fault").1;
        }
    }
}

fn power(f: &ZBiPoly, e: usize) -> ZBiPoly {
    (0..e).fold(vec![vec![BigInt::ONE]], |acc, _| zbipoly::mul(&acc, f))
}

/// Factors `G_1, …, G_k` (`y`-degrees `degs`), each square-free, pairwise coprime: checked by nonzero resultants.
fn coprime_factors(rng: &mut Rng, degs: &[usize], dx: usize, bits: u64, constant_lead: bool) -> Vec<ZBiPoly> {
    'again: loop {
        let gs: Vec<ZBiPoly> = degs.iter().map(|&m| bi(rng, m, dx, bits, constant_lead)).collect();
        for (i, g) in gs.iter().enumerate() {
            if g.len() >= 3 && referee_resultant(g, &zbipoly::derivative_y(g)).is_empty() {
                continue 'again;
            }
            for h in &gs[i + 1..] {
                if g.len() >= 2 && h.len() >= 2 && referee_resultant(g, h).is_empty() {
                    continue 'again;
                }
            }
        }
        return gs;
    }
}

/// `F` and its split: `±c·Π (C_i·G_i)^i` with `c = Π C_i^i ∈ Z[x]` given by its factors.
fn known(gs: &[ZBiPoly], cs: &[ZPoly], unit: i64) -> (ZBiPoly, BiSquareFree) {
    let n = gs.len().max(cs.len());
    let mut factors: Vec<ZBiPoly> = (0..n)
        .map(|i| {
            let g = gs.get(i).cloned().unwrap_or_else(|| vec![vec![BigInt::ONE]]);
            let c = cs.get(i).cloned().unwrap_or_else(|| vec![BigInt::ONE]);
            zbipoly::mul_x(&g, &c)
        })
        .collect();
    while factors.last().is_some_and(|p| p.len() == 1 && p[0].len() == 1) {
        factors.pop();
    }
    let f = factors.iter().enumerate().fold(vec![vec![int(unit)]], |acc, (i, g)| {
        zbipoly::mul(&acc, &power(g, i + 1))
    });
    (
        f,
        BiSquareFree {
            unit: int(unit),
            factors,
        },
    )
}

fn cases(count: usize, max_deg: u64, max_dx: u64, max_bits: u64, seed: u64) {
    let mut rng = Rng::new(seed);
    for case in 0..count {
        let k = 1 + rng.below(3) as usize;
        let degs: Vec<usize> = (0..k).map(|_| rng.below(max_deg + 1) as usize).collect();
        let dx = rng.below(max_dx + 1) as usize;
        let bits = 1 + rng.below(max_bits);
        let constant_lead = case % 2 == 0;
        let gs = coprime_factors(&mut rng, &degs, dx, bits, constant_lead);
        let cs: Vec<ZPoly> = match case % 3 {
            0 => vec![],
            1 => vec![vec![int(1)], vec![int(1), int(1)]], // (x + 1)²
            _ => vec![vec![int(-2), int(1)], vec![], vec![int(3), int(0), int(1)]], // (x − 2)(x² + 3)³
        };
        let cs: Vec<ZPoly> = cs
            .into_iter()
            .map(|c| if c.is_empty() { vec![int(1)] } else { c })
            .collect();
        let unit = if rng.flip() { 3 } else { -1 };
        let (f, want) = known(&gs, &cs, unit);
        if f.len() == 1 && f[0].len() == 1 {
            continue;
        }
        assert_eq!(square_free(&f).expect("no fault"), want, "the split of {f:?}");
        if constant_lead {
            assert_eq!(
                square_free_proposing(&f, Proposals::Reconstructed, true).expect("no fault"),
                want
            );
        }
        assert_eq!(
            square_free_proposing(&f, Proposals::Scaled, false).expect("no fault"),
            want,
            "no screen"
        );
        assert_eq!(
            want.part(),
            want.factors
                .iter()
                .fold(vec![vec![BigInt::ONE]], |a, g| zbipoly::mul(&a, g))
        );
    }
}

#[test]
fn splits_of_known_polynomials() {
    cases(24, 3, 2, 30, 0x1c_3001);
}

#[test]
#[ignore = "large set: run optimized by npm run test:rust-core"]
fn splits_of_known_polynomials_large() {
    cases(LARGE / 3_000, 4, 3, 120, 0x1c_3002);
}

#[test]
fn square_free_inputs_and_contents_alone() {
    // y² − x is square-free: one image proves it
    let f: ZBiPoly = vec![vec![int(0), int(-1)], vec![], vec![int(1)]];
    assert_eq!(
        square_free(&f).expect("no fault"),
        BiSquareFree {
            unit: int(1),
            factors: vec![f.clone()]
        }
    );
    // (x − 1)²·(x + 2): a content only
    let c = zpoly::mul(&zpoly::mul(&[int(-1), int(1)], &[int(-1), int(1)]), &[int(2), int(1)]);
    let split = square_free(&[c]).expect("no fault");
    assert_eq!(
        split.factors,
        vec![vec![vec![int(2), int(1)]], vec![vec![int(-1), int(1)]]]
    );
}

/// The primitive root and the prime of the first prime a split of these shapes takes.
fn first_prime(points: usize) -> (i64, u64) {
    let k = points.next_power_of_two().trailing_zeros().max(1);
    let p = PrimeStream::new(k).next_avoiding(&BigInt::ONE);
    (p.g as i64, p.p)
}

#[test]
fn a_bad_point_and_a_bad_prime() {
    // F = G₁·G₂² with G₁ = y² + (x − g)·y + (x − g), G₂ = y + x + 5: at the first grid point x = g, G₁ = y² is a square
    // and the image's square-free degree drops
    let shape = |c: i64| -> (ZBiPoly, ZBiPoly) {
        let g1: ZBiPoly = vec![vec![int(-c), int(1)], vec![int(-c), int(1)], vec![int(1)]];
        let g2: ZBiPoly = vec![vec![int(5), int(1)], vec![int(1)]];
        (g1, g2)
    };
    let (g1, g2) = shape(1);
    let f1 = zbipoly::mul(&g1, &power(&g2, 2));
    let tot = zbipoly::total_degree(&f1).unwrap();
    let dx = zbipoly::degree_x(&f1).unwrap();
    let (g, p) = first_prime((dx + 1).max(tot * tot + 1));
    let (g1, g2) = shape(g);
    let f = zbipoly::mul(&g1, &power(&g2, 2));
    assert_eq!(
        square_free(&f).expect("no fault").factors,
        vec![g1, g2],
        "the coset with the bad point is passed over"
    );
    // G₁ = y + 1, G₂ = y + p·x + 1: equal modulo the first prime, whose images have a lower square-free degree
    let g1: ZBiPoly = vec![vec![int(1)], vec![int(1)]];
    let g2: ZBiPoly = vec![vec![int(1), BigInt::from(p)], vec![int(1)]];
    let f = zbipoly::mul(&g1, &power(&g2, 2));
    assert_eq!(
        square_free(&f).expect("no fault").factors,
        vec![g1, g2],
        "the bad prime is dropped"
    );
}
