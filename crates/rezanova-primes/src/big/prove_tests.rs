// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Unit tests of `big/prove.rs`: the Lucas chain and its scaled sequences, the product trees, the joint searches for
//! witnesses and pairs against plain ones, Theorem 20's m, and the prover's own `Composite` paths on small composites.

use super::*;
use crate::meter::Unmetered;

fn big(x: i64) -> BigInt {
    BigInt::from(x)
}

/// (U_k, V_k, Q^k) modulo n for k = 0 to `count` by the recurrence, from P and Q.
fn recurrence(n: i64, p: i64, q: i64, count: usize) -> Vec<(i64, i64, i64)> {
    let (mut u, mut v, mut q_power) = ((0, 1), (2, p.rem_euclid(n)), 1);
    let mut out = Vec::with_capacity(count + 1);
    for _ in 0..=count {
        out.push((u.0, v.0, q_power));
        u = (u.1, (p * u.1 - q * u.0).rem_euclid(n));
        v = (v.1, (p * v.1 - q * v.0).rem_euclid(n));
        q_power = (q_power * q).rem_euclid(n);
    }
    out
}

#[test]
fn the_chain_matches_the_recurrence() {
    // Prime and composite odd moduli, P and Q of both signs; the products counted are the products made.
    for n in [7, 15, 101, 209, 1009] {
        let ctx = MontgomeryCtx::new(&big(n)).unwrap();
        for (p, q) in [(1, -1), (3, 2), (-5, 7), (1, 2), (5, 5)] {
            let terms = recurrence(n, p, q, 200);
            let residues = |x: i64| residue(&big(x), &big(n));
            let (p_r, q_r, d_r) = (residues(p), residues(q), residues(p * p - 4 * q));
            for (k, &(u, v, q_power)) in terms.iter().enumerate().skip(1) {
                let got = lucas(&ctx, &p_r, &q_r, &d_r, &big(k as i64));
                assert_eq!(got, (big(u), big(v), big(q_power)), "n {n}, P {p}, Q {q}, k {k}");
            }
            // U_(jk) = U_k·U_j(V_k, Q^k): the scaled sequences give every term from 1 to 200 by two routes.
            let start = Scaled {
                scale: BigInt::ONE,
                p: p_r.clone(),
                q: q_r.clone(),
                d: d_r.clone(),
            };
            for k in 1..=20i64 {
                let at_k = start.advance(&ctx, &big(k), &mut Unmetered).unwrap();
                for j in 1..=200 / k {
                    let got = at_k.term(&ctx, &big(j), &mut Unmetered).unwrap();
                    assert_eq!(got, big(terms[(j * k) as usize].0), "n {n}, P {p}, Q {q}, {j}·{k}");
                }
            }
        }
    }
    assert_eq!(
        [1, 2, 3, 0b1011, 0b1000].map(|k| chain_products(&big(k))),
        [0, 3, 7, 17, 9]
    );
}

#[test]
fn the_trees_match_direct_terms() {
    let n = big(1_000_003);
    let ctx = MontgomeryCtx::new(&n).unwrap();
    let divisors: Vec<BigInt> = [2, 3, 5, 7, 11, 13, 17].map(big).to_vec();
    let e = divisors.iter().fold(BigInt::ONE, |e, d| &e * d);
    let x = big(123_457);
    let powers = quotient_powers(&ctx, &x, &divisors, &mut Unmetered).unwrap();
    let lucas_terms = {
        let seq = Scaled {
            scale: big(10),
            p: big(3),
            q: big(999_999),
            d: residue(&big(9 + 16), &n),
        };
        quotient_lucas(&ctx, &seq, &divisors, &mut Unmetered).unwrap()
    };
    for (i, d) in divisors.iter().enumerate() {
        let quotient = &e / d;
        assert_eq!(powers[i], x.mod_pow(&quotient, &n).unwrap(), "{d}");
        let (u, _, _) = lucas(&ctx, &big(3), &big(999_999), &big(25), &quotient);
        assert_eq!(lucas_terms[i], ctx.mod_mul(&big(10), &u), "{d}");
    }
}

/// The distinct primes of n by trial division.
fn primes_of(mut n: i64) -> Vec<BigInt> {
    let mut primes = Vec::new();
    let mut d = 2;
    while d * d <= n {
        if n % d == 0 {
            primes.push(big(d));
            while n % d == 0 {
                n /= d;
            }
        }
        d += 1;
    }
    if n > 1 {
        primes.push(big(n));
    }
    primes
}

#[test]
fn witnesses_and_pairs_are_the_smallest() {
    // Against a search per divisor, by plain powers and the recurrence, on primes where the joint searches pass
    // over candidates for some divisors and not others.
    for n in [1009i64, 65_537, 104_729, 999_983, 1_000_003] {
        let n_big = big(n);
        let ctx = MontgomeryCtx::new(&n_big).unwrap();
        let minus = primes_of(n - 1);
        let got = witnesses(&ctx, &big(n - 1), &minus, &mut Unmetered).ok().unwrap();
        for (d, a) in minus.iter().zip(&got) {
            let d = d.to_u64().unwrap() as i64;
            let smallest = (2..)
                .find(|&a| big(a).mod_pow(&big((n - 1) / d), &n_big).is_some_and(|x| !x.is_one()))
                .unwrap();
            assert_eq!(*a, big(smallest), "N {n}, d {d}");
        }
        let d_value = discriminant(&n_big, &mut Unmetered).ok().unwrap();
        assert_eq!(jacobi(&big(d_value), &n_big), Some(-1));
        let plus = primes_of(n + 1);
        let got = pairs(&ctx, &big(n + 1), d_value, &plus, &mut Unmetered).ok().unwrap();
        for (d, (p, q)) in plus.iter().zip(&got) {
            let d = d.to_u64().unwrap() as i64;
            let smallest = (0..)
                .map(|i| 2 * i + 1)
                .find(|&p| {
                    let q = (p * p - d_value) / 4;
                    let u = recurrence(n, p, q, (n + 1) as usize);
                    q != 0 && u[(n + 1) as usize].0 == 0 && u[((n + 1) / d) as usize].0 != 0
                })
                .unwrap();
            assert_eq!(
                (p.clone(), q.clone()),
                (big(smallest), big((smallest * smallest - d_value) / 4))
            );
        }
    }
}

#[test]
fn theorem_20_takes_the_smallest_m() {
    // The hand-built prime of `tests/big_prove.rs`'s `feasibility_keeps_bounds`.
    let n = BigInt::from_str_decimal("5444517870735015415419091642112415269341").unwrap();
    let (f1, f2) = (big(4 * 3 * 5 * 7 * 11 * 13 * 17), big(2 * 19 * 23 * 29 * 31 * 37));
    let r1 = (&n - &BigInt::ONE).div_exact(&f1).unwrap();
    let bounds = (1 << 16, 1 << 16);
    let m = combined_m(&n, &f1, &r1, &f2, bounds).unwrap();
    assert_eq!(m, 5755);
    // m − 1 is too small: the third term times K does not pass N.
    let [a, c, fixed, k, _] = combined_terms(&f1, &r1, &f2, bounds).unwrap();
    let g = |m: u32| fixed.clone().max(&(&BigInt::from(m) * &a) + &c);
    assert!(n < &g(m) * &k && n >= &g(m - 1) * &k);
    // With smaller bounds no m up to 2^16 is enough.
    assert_eq!(combined_m(&n, &f1, &r1, &f2, (1 << 8, 1 << 8)), None);
}

/// A side with no factors, only its bound: what `lambda_test` reads of the sides.
fn bare_side(bound: u32) -> Side {
    Side {
        target: BigInt::ONE,
        factors: Vec::new(),
        cofactor: BigInt::ONE,
        bound,
        limited: false,
    }
}

/// The factor of a `Composite(Factor(g))` result, checked to be proper.
fn proper_factor(n: i64, got: Result<impl core::fmt::Debug, Unproved>) -> BigInt {
    match got {
        Err(Unproved::Composite(Witness::Factor(g))) => {
            assert!(g > BigInt::ONE && g < big(n) && big(n).is_multiple_of(&g), "{n}: {g}");
            g
        }
        other => panic!("{n}: {other:?}"),
    }
}

#[test]
fn the_searches_show_composites() {
    // Witnesses. 91 = 7·13: 2^90 ≢ 1 (mod 13), a Fermat failure at the first base.
    let ctx = MontgomeryCtx::new(&big(91)).unwrap();
    let got = witnesses(&ctx, &big(90), &primes_of(90), &mut Unmetered);
    assert!(matches!(got, Err(Unproved::Composite(Witness::Base(2)))), "{got:?}");
    // 561 = 3·11·17, a Carmichael number: Fermat passes, and 2^(560/5) − 1 shares a factor with it.
    let ctx = MontgomeryCtx::new(&big(561)).unwrap();
    proper_factor(561, witnesses(&ctx, &big(560), &primes_of(560), &mut Unmetered));
    // 13747 = 59·233: a joint gcd above 1, then the gcd of one value.
    let ctx = MontgomeryCtx::new(&big(13_747)).unwrap();
    let got = witnesses(&ctx, &big(13_746), &primes_of(13_746), &mut Unmetered);
    assert_eq!(proper_factor(13_747, got), big(233));

    // D: (5/35) = 0, and gcd(5, 35) is the factor.
    assert_eq!(proper_factor(35, discriminant(&big(35), &mut Unmetered)), big(5));

    // Pairs. 21 with D = 13: P = 1 gives Q = −3, and gcd(Q, 21) = 3.
    let ctx = MontgomeryCtx::new(&big(21)).unwrap();
    assert_eq!(
        proper_factor(21, pairs(&ctx, &big(22), 13, &primes_of(22), &mut Unmetered)),
        big(3)
    );
    // 11663 = 107·109 with D = 5: no Q shares a factor, and a U term does.
    let ctx = MontgomeryCtx::new(&big(11_663)).unwrap();
    let got = pairs(&ctx, &big(11_664), 5, &primes_of(11_664), &mut Unmetered);
    assert_eq!(proper_factor(11_663, got), big(109));
    // 35 with D = 5: U_36(1, −1) = F₃₆ ≡ 17 (mod 35), so N ∤ U_(N+1): open, with no witness to give.
    let ctx = MontgomeryCtx::new(&big(35)).unwrap();
    let got = pairs(&ctx, &big(36), 5, &primes_of(36), &mut Unmetered);
    assert!(matches!(got, Err(Unproved::Open)), "{got:?}");

    // Theorem 20's λ test with F₁ = F₂ = 2 (so F̄₂ = 1 and r = 0), B₁ = B₂ = 2 and m = 3: G = max(5, 3, 7) is the third
    // term, so the divisors 2λ + 1 for λ = 1, 2 are tested: 3 divides 15; 5 is 5 itself, which proves nothing; 77
    // has neither.
    let sides = [bare_side(2), bare_side(2)];
    let plan = |n: i64| Plan {
        kind: Kind::Combined,
        used: [Vec::new(), Vec::new()],
        m: 3,
        parts: [(big(2), big((n - 1) / 2)), (big(2), big((n + 1) / 2))],
    };
    let test = |n: i64| lambda_test(&big(n), &plan(n), &sides, &mut Unmetered);
    assert_eq!(proper_factor(15, test(15)), big(3));
    assert!(matches!(test(5), Err(Unproved::Open)));
    assert!(matches!(test(77), Ok(())));
}
