// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! X1a (X1 specification §2): the number-theoretic transform, the coset grid and the truncated Fourier transform,
//! against direct evaluation through `u128` residues. The large sets run optimized in `npm run test:rust-core`.

mod support;

use rezanova_graph::exact::field::{Fp31, PrimeField, elements};
use rezanova_graph::exact::field62::Fp62;
use rezanova_graph::exact::ntt::{Grid, Twiddles, bit_reverse, forward, inverse};
use rezanova_graph::exact::primes::{Prime, fourier_primes, root_of_unity};
use rezanova_graph::exact::tft::{self, Tft};
use support::Rng;
use support::modular::{eval, mulm, powm, subm};

fn rev(i: usize, bits: u32) -> usize {
    if bits == 0 {
        0
    } else {
        i.reverse_bits() >> (usize::BITS - bits)
    }
}

fn values<F: PrimeField>(f: &F, x: &[F::Elem]) -> Vec<u64> {
    x.iter().map(|&e| f.value(e)).collect()
}

/// The transforms of every length `2^0 … 2^max_k` against the direct DFT, and back.
fn transforms<F: PrimeField>(f: &F, max_k: u32, rng: &mut Rng) {
    let p = f.modulus();
    for k in 0..=max_k {
        let n = 1usize << k;
        let w = root_of_unity(p, n as u64);
        let tw = Twiddles::new(f, n, f.elem(w));
        let a: Vec<u64> = (0..n).map(|_| rng.below(p)).collect();
        let mut x = elements(f, &a);
        forward(f, &mut x, &tw);
        for (i, &v) in values(f, &x).iter().enumerate() {
            assert_eq!(
                v,
                eval(&a, powm(w, rev(i, k) as u64, p), p),
                "length {n}, position {i}, mod {p}"
            );
        }
        inverse(f, &mut x, &tw);
        assert_eq!(values(f, &x), a, "the inverse of length {n} mod {p}");
    }
}

#[test]
fn transforms_against_the_direct_dft() {
    let mut rng = Rng::new(0x581b_0001);
    transforms(&Fp31::new(2_013_265_921), 10, &mut rng);
    transforms(&Fp31::new(fourier_primes(31, 20, 1)[0] as u32), 8, &mut rng);
    transforms(&Fp31::new(17), 4, &mut rng);
    transforms(&Fp62::new(fourier_primes(62, 30, 1)[0]), 8, &mut rng);
}

#[test]
#[ignore = "large set: runs optimized in npm run test:rust-core"]
fn transforms_against_the_direct_dft_large() {
    let mut rng = Rng::new(0x581b_0002);
    for p in fourier_primes(31, 20, 4) {
        transforms(&Fp31::new(p as u32), 12, &mut rng);
    }
    transforms(&Fp31::new(2_013_265_921), 12, &mut rng);
    for p in fourier_primes(62, 30, 2) {
        transforms(&Fp62::new(p), 12, &mut rng);
    }
}

#[test]
fn bit_reversal_is_an_involution() {
    for k in 0..=10u32 {
        let n = 1usize << k;
        let mut a: Vec<usize> = (0..n).collect();
        bit_reverse(&mut a);
        assert!(a.iter().enumerate().all(|(i, &v)| v == rev(i, k)));
        bit_reverse(&mut a);
        assert!(a.iter().enumerate().all(|(i, &v)| v == i));
    }
}

/// A grid's points `α·ω^{rev(i)}`, independently.
fn points(prime: Prime, n: usize, t: u64) -> Vec<u64> {
    let p = prime.p;
    let w = powm(prime.g, (p - 1) / n as u64, p);
    let alpha = powm(prime.g, t, p);
    (0..n)
        .map(|i| mulm(alpha, powm(w, rev(i, n.trailing_zeros()) as u64, p), p))
        .collect()
}

fn grids<F: PrimeField>(f: F, prime: Prime, rng: &mut Rng) {
    let p = prime.p;
    for k in 0..=8u32 {
        let n = 1usize << k;
        for t in [1u64, 2, 5] {
            let grid = Grid::with_t(f, prime, n, t);
            assert_eq!(grid.len(), n);
            let pts = points(prime, n, t);
            // Shorter than, as long as, and longer than the grid (folded).
            for len in [1usize, n / 2 + 1, n, n + 1, 3 * n + 2] {
                let a: Vec<u64> = (0..len).map(|_| rng.below(p)).collect();
                let got = values(&f, &grid.evaluate(&elements(&f, &a)));
                let want: Vec<u64> = pts.iter().map(|&x| eval(&a, x, p)).collect();
                assert_eq!(got, want, "{n} points, t = {t}, {len} coefficients, mod {p}");
                if len <= n {
                    let mut v = elements(&f, &want);
                    grid.interpolate(&mut v);
                    let mut back = values(&f, &v);
                    back.truncate(len);
                    assert_eq!(back, a, "interpolation on {n} points, t = {t}, mod {p}");
                    assert!(values(&f, &v)[len..].iter().all(|&c| c == 0));
                }
            }
        }
    }
}

#[test]
fn coset_grids_evaluate_and_interpolate() {
    let mut rng = Rng::new(0x581b_0003);
    let p31 = fourier_primes(31, 22, 1)[0];
    grids(Fp31::new(p31 as u32), Prime::new(p31), &mut rng);
    grids(Fp31::new(2_013_265_921), Prime::new(2_013_265_921), &mut rng);
    let p62 = fourier_primes(62, 30, 1)[0];
    grids(Fp62::new(p62), Prime::new(p62), &mut rng);
}

#[test]
fn the_coset_search_starts_at_one_and_avoids_the_guard() {
    let p = 2_013_265_921u64;
    let prime = Prime::new(p);
    let f = Fp31::new(p as u32);
    let g = prime.g;
    let neg = |x: u64| subm(0, x, p);
    let n = 64usize;
    let w = powm(g, (p - 1) / n as u64, p);
    // No guard, and the planted x − 1 and x² + 1 (both vanish on ⟨ω⟩ itself, never on a coset t ≥ 1 here).
    let x_minus_1 = elements(&f, &[neg(1), 1]);
    let x2_plus_1 = elements(&f, &[1, 0, 1]);
    assert_eq!(Grid::search(f, prime, n, &[]).map(|(_, t)| t), Some(1));
    assert_eq!(
        Grid::search(f, prime, n, &[&x_minus_1, &x2_plus_1]).map(|(_, t)| t),
        Some(1)
    );
    // x − g vanishes on the t = 1 coset; x − g²·ω³ on the t = 2 coset.
    let at_g = elements(&f, &[neg(g), 1]);
    let at_g2 = elements(&f, &[neg(mulm(powm(g, 2, p), powm(w, 3, p), p)), 1]);
    assert_eq!(Grid::search(f, prime, n, &[&at_g]).map(|(_, t)| t), Some(2));
    assert_eq!(Grid::search(f, prime, n, &[&at_g, &at_g2]).map(|(_, t)| t), Some(3));
    // x^n − g^n vanishes on the whole t = 1 coset.
    let mut whole = vec![0u64; n + 1];
    whole[0] = neg(powm(g, n as u64, p));
    whole[n] = 1;
    let (grid, t) = Grid::search(f, prime, n, &[&elements(&f, &whole)]).unwrap();
    assert_eq!(t, 2);
    assert!(grid.evaluate(&elements(&f, &whole)).iter().all(|&v| !f.is_zero(v)));
    // The zero polynomial vanishes everywhere; with n = p − 1 the only coset is ⟨ω⟩: no grid either way.
    let small = Prime::new(17);
    let f17 = Fp31::new(17);
    assert!(Grid::search(f17, small, 4, &[&elements(&f17, &[0])]).is_none());
    assert!(
        Grid::search(f17, small, 16, &[]).is_none(),
        "t = (p − 1)/n is ⟨ω⟩ itself"
    );
    assert_eq!(Grid::search(f17, small, 8, &[]).map(|(_, t)| t), Some(1));
    // A guard meeting every coset other than ⟨ω⟩ (p = 17, n = 4: cosets t = 1, 2, 3): x − 3·(…) for one point of each.
    let g17 = small.g;
    let roots: Vec<u64> = (1..4u64).map(|t| powm(g17, t, 17)).collect();
    let mut guard = vec![1u64];
    for r in &roots {
        guard = support::modular::pmul(&guard, &[subm(0, *r, 17), 1], 17);
    }
    assert!(Grid::search(f17, small, 4, &[&elements(&f17, &guard)]).is_none());
}

fn truncated<F: PrimeField>(f: &F, p: u64, max_d: usize, rng: &mut Rng) {
    let cap = (max_d + 1).next_power_of_two();
    let w = root_of_unity(p, cap as u64);
    let t = Tft::new(f, cap, f.elem(w));
    let full_tw = Twiddles::new(f, cap, f.elem(w));
    let bits = cap.trailing_zeros();
    for s in 0..cap {
        assert_eq!(f.value(tft::point(&t, s)), powm(w, rev(s, bits) as u64, p), "point {s}");
    }
    for d in 0..=max_d {
        let l = d + 1;
        let a: Vec<u64> = (0..l).map(|_| rng.below(p)).collect();
        let mut x = elements(f, &a);
        tft::forward(f, &mut x, &t);
        // The first l positions of the full transform of the zero-padded input.
        let mut full = elements(f, &a);
        full.resize(cap, f.zero());
        forward(f, &mut full, &full_tw);
        assert_eq!(x, full[..l], "TFT of length {l} against the full transform, mod {p}");
        // And directly, at a few positions (every position for the short lengths).
        let check: Vec<usize> = if l <= 40 {
            (0..l).collect()
        } else {
            vec![0, 1, l / 2, l - 2, l - 1]
        };
        for s in check {
            assert_eq!(
                f.value(x[s]),
                eval(&a, powm(w, rev(s, bits) as u64, p), p),
                "F(ω_{s}), length {l}"
            );
        }
        tft::inverse(f, &mut x, &t);
        assert_eq!(values(f, &x), a, "the inverse TFT of length {l}, mod {p}");
    }
}

#[test]
fn truncated_transforms_for_every_degree_to_300() {
    let mut rng = Rng::new(0x581b_0004);
    truncated(&Fp31::new(2_013_265_921), 2_013_265_921, 300, &mut rng);
    let p62 = fourier_primes(62, 30, 1)[0];
    truncated(&Fp62::new(p62), p62, 140, &mut rng);
    // With the capacity well above the length (the roots ω_s do not depend on N).
    let p = fourier_primes(31, 20, 1)[0];
    let f = Fp31::new(p as u32);
    let t = Tft::new(&f, 1 << 12, f.elem(root_of_unity(p, 1 << 12)));
    for l in [1usize, 2, 3, 7, 100] {
        let a: Vec<u64> = (0..l).map(|_| rng.below(p)).collect();
        let mut x = elements(&f, &a);
        tft::forward(&f, &mut x, &t);
        for (s, &v) in x.iter().enumerate() {
            assert_eq!(f.value(v), eval(&a, f.value(tft::point(&t, s)), p));
        }
        tft::inverse(&f, &mut x, &t);
        assert_eq!(values(&f, &x), a);
    }
}

#[test]
#[ignore = "large set: runs optimized in npm run test:rust-core"]
fn truncated_transforms_large() {
    let mut rng = Rng::new(0x581b_0005);
    for p in fourier_primes(31, 20, 3) {
        truncated(&Fp31::new(p as u32), p, 1_100, &mut rng);
    }
    for p in fourier_primes(62, 30, 2) {
        truncated(&Fp62::new(p), p, 600, &mut rng);
    }
}

#[test]
fn the_tft_on_a_coset_is_the_grid() {
    // Scaling the coefficients by α^i turns the TFT's points ω_s into the grid's α·ω_s.
    let mut rng = Rng::new(0x581b_0006);
    let p = 2_013_265_921u64;
    let prime = Prime::new(p);
    let f = Fp31::new(p as u32);
    let n = 256usize;
    let (grid, t) = Grid::search(f, prime, n, &[]).unwrap();
    let alpha = powm(prime.g, t, p);
    let tt = Tft::new(&f, n, f.elem(powm(prime.g, (p - 1) / n as u64, p)));
    for l in [1usize, 5, 100, 200, 256] {
        let a: Vec<u64> = (0..l).map(|_| rng.below(p)).collect();
        let scaled: Vec<u64> = a
            .iter()
            .enumerate()
            .map(|(i, &c)| mulm(c, powm(alpha, i as u64, p), p))
            .collect();
        let mut x = elements(&f, &scaled);
        tft::forward(&f, &mut x, &tt);
        let on_grid = grid.evaluate(&elements(&f, &a));
        assert_eq!(x, on_grid[..l]);
    }
}
