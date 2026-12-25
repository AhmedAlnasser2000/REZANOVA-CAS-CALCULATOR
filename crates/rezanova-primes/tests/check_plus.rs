// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The checker's N + 1 and combined steps, `morrison`, `bls-cube-plus` and `bls-combined` (PRIMES2 Task 8):
//! Brillhart, Lehmer and Selfridge, *Math. Comp.* 29 (1975), Theorem 16 (Morrison) with Corollary 8 or 10, and
//! Theorems 17, 19 and 20.
//!
//! - `plus_accepts_*`: steps of known primes are accepted: `special.tsv`'s k·2^n − 1 primes in every form, built by
//!   hand with one D per row; Mersenne primes; and small and medium primes where each theorem's inequality decides,
//!   with the edges of every range.
//! - `plus_forgeries_*`: each forgery breaks one condition and keeps every other. [`failing`], this file's own
//!   statement of every condition, confirms which one, and the forgery is a composite (its factors are asserted) or,
//!   where no composite can break that condition alone, an invalid step on a prime.
//! - `hostile_steps`: Review Focus 3's certificates (the N + 1 half) are refused before any Lucas chain, at the size
//!   limit.

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use rezanova_bigint::BigInt;
use rezanova_primes::cert::{Bound1, Bound2, Certificate, NMinus1, NPlus1, Node};
use rezanova_primes::{check, jacobi};

const SPECIAL: &str = include_str!("data/big/special.tsv");

/// The largest B₁, B₂ and m the checker takes, and the bound below which factors are proved by trial division.
const CAP: u32 = 1 << 16;

/// The most bits of N, D, P and Q.
const MAX_BITS: u64 = 1 << 15;

fn big(x: i64) -> BigInt {
    BigInt::from(x)
}

/// A pair (P, Q) from small numbers.
type Pair = (i64, i64);

fn pair((p, q): Pair) -> (BigInt, BigInt) {
    (big(p), big(q))
}

/// The N + 1 data: F₂'s factors, D, one pair per factor, and an optional bound (B₂, (IV)'s pair).
fn plus(factors: &[(i64, u32)], d: i64, pairs: &[Pair], bound: Option<(u32, Pair)>) -> NPlus1 {
    NPlus1 {
        factors: factors.iter().map(|&(q, e)| (big(q), e)).collect(),
        d: big(d),
        pairs: pairs.iter().copied().map(pair).collect(),
        bound: bound.map(|(b, r)| Bound2 { b, r_pair: pair(r) }),
    }
}

/// The N − 1 data: F₁'s factors, one witness per factor, and an optional bound (B₁, (II)'s witness).
fn minus(factors: &[(i64, u32)], witnesses: &[i64], bound: Option<(u32, i64)>) -> NMinus1 {
    NMinus1 {
        factors: factors.iter().map(|&(q, e)| (big(q), e)).collect(),
        witnesses: witnesses.iter().map(|&a| big(a)).collect(),
        bound: bound.map(|(b, a)| Bound1 { b, r_witness: big(a) }),
    }
}

fn alone(node: Node) -> Certificate {
    Certificate { nodes: vec![node] }
}

/// A `morrison` step alone.
fn morrison(n: impl Into<BigInt>, plus: NPlus1) -> Certificate {
    alone(Node::Morrison { p: n.into(), plus })
}

/// A `bls-cube-plus` step alone.
fn cube(n: impl Into<BigInt>, m: u32, plus: NPlus1) -> Certificate {
    alone(Node::BlsCubePlus { p: n.into(), plus, m })
}

/// A `bls-combined` step alone.
fn combined(n: impl Into<BigInt>, m: u32, minus: NMinus1, plus: NPlus1) -> Certificate {
    alone(Node::BlsCombined {
        p: n.into(),
        minus,
        plus,
        m,
    })
}

/// Whether q is a prime below 2^16, by trial division.
fn trial_prime(q: &BigInt) -> bool {
    q.to_u64()
        .filter(|&q| (2..u64::from(CAP)).contains(&q))
        .is_some_and(|q| (2..).take_while(|d| d * d <= q).all(|d| q % d != 0))
}

/// x mod N in [0, N), N > 0.
fn md(x: &BigInt, n: &BigInt) -> BigInt {
    x.checked_rem_euclid(n).expect("N > 0")
}

/// U_k mod N for the Lucas sequence of P and Q: the lower-left entry of [[P, −Q], [1, 0]]^k, by square-and-multiply
/// on 2×2 matrices. It is independent of the checker's chain of doublings and side-steps.
fn lucas_u(p: &BigInt, q: &BigInt, k: &BigInt, n: &BigInt) -> BigInt {
    type Matrix = [[BigInt; 2]; 2];
    let product = |a: &Matrix, b: &Matrix| -> Matrix {
        let entry = |i: usize, j: usize| md(&(&(&a[i][0] * &b[0][j]) + &(&a[i][1] * &b[1][j])), n);
        [[entry(0, 0), entry(0, 1)], [entry(1, 0), entry(1, 1)]]
    };
    let mut result: Matrix = [[md(&BigInt::ONE, n), BigInt::ZERO], [BigInt::ZERO, md(&BigInt::ONE, n)]];
    let mut power: Matrix = [[md(p, n), md(&-q, n)], [md(&BigInt::ONE, n), BigInt::ZERO]];
    for i in 0..k.bit_len() {
        if k.bit(i) {
            result = product(&result, &power);
        }
        power = product(&power, &power);
    }
    result[1][0].clone()
}

/// The conditions found broken, by name.
struct Broken(Vec<&'static str>);

impl Broken {
    fn need(&mut self, name: &'static str, holds: bool) {
        if !holds {
            self.0.push(name);
        }
    }
}

/// The names of the conditions a step's factor list keeps for the number `target` they divide (p − 1 or p + 1), and
/// their product: strictly ascending, each exponent at least 1 and (bits(q) − 1)·e < bits(target), each q prime by
/// trial division below 2^16 or the p of an earlier step.
fn factor_list(
    target: &BigInt,
    factors: &[(BigInt, u32)],
    earlier: &[&BigInt],
    names: [&'static str; 2],
    bad: &mut Broken,
) -> (bool, BigInt) {
    let bits = target.bit_len();
    let ascending = factors.windows(2).all(|w| w[0].0 < w[1].0);
    let canonical = !factors.is_empty() && ascending && factors.iter().all(|&(_, e)| e >= 1);
    let small_power = |(q, e): &(BigInt, u32)| *q < big(2) || (q.bit_len() - 1) * u64::from(*e) < bits;
    bad.need(names[0], factors.iter().all(small_power));
    let proved = |q: &BigInt| {
        if *q < BigInt::from(CAP) {
            trial_prime(q)
        } else {
            earlier.contains(&q)
        }
    };
    bad.need(names[1], factors.iter().all(|(q, _)| proved(q)));
    let product = factors.iter().fold(BigInt::ONE, |f, (q, e)| &f * &q.pow(u64::from(*e)));
    (canonical, product)
}

/// Every n with 2 ≤ n < b, for b ≤ 2^16 + 1, keeps r undivided.
fn no_factor_below(r: &BigInt, b: u32) -> bool {
    (2..b.min(CAP + 1)).all(|d| r.rem_euclid_u64(u64::from(d)) != Some(0))
}

/// Which theorem of the N + 1 side.
#[derive(Clone, Copy, PartialEq)]
enum Form {
    Morrison,
    Cube(u32),
    Combined,
}

/// The N + 1 side's conditions on N = `n` (N odd and > 1 checked by the caller), and (F₂, R₂).
fn plus_side(
    n: &BigInt,
    plus: &NPlus1,
    form: Form,
    earlier: &[&BigInt],
    powers: bool,
    bad: &mut Broken,
) -> (BigInt, BigInt) {
    let NPlus1 {
        factors,
        d,
        pairs,
        bound,
    } = plus;
    let one = BigInt::ONE;
    let n1 = n + &one;
    let names = ["exponent bound", "factor primes"];
    let (canonical, f2) = factor_list(&n1, factors, earlier, names, bad);
    bad.need("canonical factors", canonical && pairs.len() == factors.len());
    bad.need("F2 even", f2.is_even());
    bad.need("F2 R2 = N+1", n1.div_exact(&f2).is_some());
    let r2 = if f2.is_zero() { BigInt::ZERO } else { &n1 / &f2 };
    bad.need("(F2,R2)=1", f2.gcd(&r2).is_one());
    let corollary_8 = form == Form::Morrison && bound.is_none();
    bad.need("R2 > 1", if corollary_8 { r2 >= one } else { r2 > one });
    let all: Vec<&(BigInt, BigInt)> = pairs.iter().chain(bound.as_ref().map(|b| &b.r_pair)).collect();
    let fits = |x: &BigInt| x.bit_len() <= MAX_BITS;
    bad.need("pair size", fits(d) && all.iter().all(|(p, q)| fits(p) && fits(q)));
    bad.need("(D/N) = -1", jacobi(d, n) == Some(-1));
    let four = big(4);
    bad.need("P^2-4Q = D", all.iter().all(|(p, q)| &p.square() - &(&four * q) == *d));
    bad.need("Q != 0", all.iter().all(|(_, q)| !q.is_zero()));
    bad.need("(N,Q) = 1", all.iter().all(|(_, q)| q.gcd(n).is_one()));
    if powers && *n > one {
        let u = |(p, q): &(BigInt, BigInt), k: &BigInt| lucas_u(p, q, k, n);
        let coprime = |pr: &(BigInt, BigInt), e: &BigInt| n1.div_exact(e).is_some_and(|k| u(pr, &k).gcd(n).is_one());
        bad.need("(III) N | U", pairs.iter().all(|pr| u(pr, &n1).is_zero()));
        bad.need(
            "(III) gcd",
            factors.iter().zip(pairs).all(|((q, _), pr)| coprime(pr, q)),
        );
        if let Some(Bound2 { r_pair, .. }) = bound {
            bad.need("(IV) N | U", u(r_pair, &n1).is_zero());
            bad.need("(IV) gcd", coprime(r_pair, &r2));
        }
    }
    if let Some(Bound2 { b, .. }) = bound {
        bad.need("B2 range", (2..=CAP).contains(b));
        bad.need("R2 trial", no_factor_below(&r2, *b));
    }
    (f2, r2)
}

/// The N − 1 side's conditions on N = `n` for Theorem 20, and (F₁, R₁).
fn minus_side(n: &BigInt, minus: &NMinus1, earlier: &[&BigInt], powers: bool, bad: &mut Broken) -> (BigInt, BigInt) {
    let NMinus1 {
        factors,
        witnesses,
        bound,
    } = minus;
    let one = BigInt::ONE;
    let n1 = n - &one;
    let names = ["exponent bound (minus)", "factor primes (minus)"];
    let (canonical, f1) = factor_list(&n1, factors, earlier, names, bad);
    bad.need(
        "canonical factors (minus)",
        canonical && witnesses.len() == factors.len(),
    );
    bad.need("F1 even", f1.is_even());
    bad.need("F1 R1 = N-1", n1.div_exact(&f1).is_some());
    let r1 = if f1.is_zero() { BigInt::ZERO } else { &n1 / &f1 };
    bad.need("(F1,R1)=1", f1.gcd(&r1).is_one());
    bad.need("R1 > 1", r1 > one);
    let mut all = witnesses.iter().chain(bound.as_ref().map(|b| &b.r_witness));
    bad.need("witness range", all.all(|a| *a > one && *a < n1));
    if powers && *n > one {
        let psp = |a: &BigInt| a.mod_pow(&n1, n).is_some_and(|x| x.is_one());
        let coprime = |a: &BigInt, d: &BigInt| {
            let power = n1.div_exact(d).and_then(|e| a.mod_pow(&e, n));
            power.is_some_and(|x| (&x - &one).gcd(n).is_one())
        };
        bad.need("(I) psp", witnesses.iter().all(psp));
        bad.need(
            "(I) gcd",
            factors.iter().zip(witnesses).all(|((q, _), a)| coprime(a, q)),
        );
        if let Some(Bound1 { r_witness, .. }) = bound {
            bad.need("(II) psp", psp(r_witness));
            bad.need("(II) gcd", coprime(r_witness, &r1));
        }
    }
    if let Some(Bound1 { b, .. }) = bound {
        bad.need("B1 range", (2..=CAP).contains(b));
        bad.need("R1 trial", no_factor_below(&r1, *b));
    }
    (f1, r1)
}

/// Theorem 17's or 19's inequality and outcome, with k = m or B₂: r the absolutely least remainder of R₂ modulo
/// 2F₂.
fn cube_plus(n: &BigInt, f2: &BigInt, r2: &BigInt, k: u32, inequality: &'static str, bad: &mut Broken) {
    let two_f2 = f2.shl(1);
    let (s, r) = r2
        .checked_div_rem_euclid(&two_f2)
        .unwrap_or((BigInt::ZERO, BigInt::ZERO));
    let (s, r) = if r < *f2 {
        (s, r)
    } else {
        (&s + &BigInt::ONE, &r - &two_f2)
    };
    bad.need("r range", r.abs() < *f2 && !s.is_negative());
    let k = BigInt::from(k);
    let right = &(&(&k * f2) - &BigInt::ONE) * &(&(&f2.square().shl(1) + &(&(&k - &r.abs()) * f2)) + &BigInt::ONE);
    bad.need(inequality, *n < right);
    let t = &r.square() + &s.shl(3);
    bad.need("square", s.is_zero() || t.isqrt().is_none_or(|x| x.square() != t));
}

/// This file's own statement of every condition of the certificate's last node, an N + 1 or combined step,
/// independent of the checker: the names of those that fail. Where a condition's quantities do not exist (no R₂ when
/// F₂ ∤ N + 1), it takes the floor quotient, as a checker without the failed condition would.
fn failing(c: &Certificate) -> Vec<&'static str> {
    broken(c, true)
}

/// As [`failing`], leaving out the conditions that need modular powers or Lucas sequences unless `powers`.
fn broken(c: &Certificate, powers: bool) -> Vec<&'static str> {
    let (last, before) = c.nodes.split_last().expect("a node");
    let earlier: Vec<&BigInt> = before.iter().map(Node::prime).collect();
    let mut bad = Broken(Vec::new());
    let one = BigInt::ONE;
    let n = last.prime();
    bad.need("N odd, N > 1", n.is_odd() && *n > one);
    bad.need("N bits", n.bit_len() <= MAX_BITS);
    match last {
        Node::Morrison { plus, .. } => {
            let (f2, _) = plus_side(n, plus, Form::Morrison, &earlier, powers, &mut bad);
            match &plus.bound {
                None => bad.need("Cor 8", (&f2 - &one).square() > *n),
                Some(Bound2 { b, .. }) => bad.need("Cor 10", (&(&BigInt::from(*b) * &f2) - &one).square() > *n),
            }
        }
        Node::BlsCubePlus { plus, m, .. } => {
            let (f2, r2) = plus_side(n, plus, Form::Cube(*m), &earlier, powers, &mut bad);
            match &plus.bound {
                None => {
                    bad.need("m range", (1..=CAP).contains(m));
                    let divides = |l: u32| {
                        let x = &BigInt::from(l) * &f2;
                        n.div_exact(&(&x + &one)).is_some() || n.div_exact(&(&x - &one)).is_some()
                    };
                    bad.need("lambda", !(1..(*m).min(CAP + 1)).any(divides));
                    cube_plus(n, &f2, &r2, *m, "(17)", &mut bad);
                }
                Some(Bound2 { b, .. }) => {
                    bad.need("m range", *m == 1);
                    cube_plus(n, &f2, &r2, *b, "(22)", &mut bad);
                }
            }
        }
        Node::BlsCombined { minus, plus, m, .. } => {
            let (Some(b1), Some(b2)) = (&minus.bound, &plus.bound) else {
                bad.need("bounds present", false);
                return bad.0;
            };
            let (f2, _) = plus_side(n, plus, Form::Combined, &earlier, powers, &mut bad);
            let (f1, r1) = minus_side(n, minus, &earlier, powers, &mut bad);
            bad.need("m range", (1..=CAP).contains(m));
            let (b1, b2) = (BigInt::from(b1.b), BigInt::from(b2.b));
            let half = f2.shr_floor(1);
            let r = if half.is_zero() { BigInt::ZERO } else { md(&r1, &half) };
            let term = |l: u32| &(&(&BigInt::from(l) * &f1) * &half) + &(&(&r * &f1) + &one);
            let third = term(*m);
            let g = (&(&b1 * &f1) + &one).max(&(&b2 * &f2) - &one).max(third.clone());
            if g == third {
                let delta = u32::from(r.is_zero());
                bad.need(
                    "lambda",
                    !(delta..(*m).min(CAP + 1)).any(|l| n.div_exact(&term(l)).is_some()),
                );
            }
            bad.need("(20)", *n < &g * &(&(&(&(&b1 * &b2) * &f1) * &half) + &one));
        }
        _ => panic!("not an N + 1 step"),
    }
    bad.0
}

/// The certificate is accepted, and `failing` finds no condition broken.
#[track_caller]
fn accepted(c: &Certificate) {
    assert_eq!(failing(c), Vec::<&str>::new(), "{}", c.to_text());
    assert!(check(c), "{}", c.to_text());
}

/// The certificate is refused, and `failing` finds exactly `conditions` broken.
#[track_caller]
fn refused(c: &Certificate, conditions: &[&str]) {
    assert_eq!(failing(c), conditions, "{}", c.to_text());
    assert!(!check(c), "{}", c.to_text());
}

/// n = a·b with both factors above 1: the forgery's N is composite.
#[track_caller]
fn composite(n: i64, a: i64, b: i64) {
    assert!(a > 1 && b > 1 && a * b == n);
}

/// One of `special.tsv`'s k·2^n − 1 rows: its line; k's factors; D; the pairs for 2 and for each prime of k, in that
/// order; (IV)'s pair for R₂ = k when F₂ = 2^n; (I)'s witness for F₁ = 2, a quadratic non-residue of N; and B₂, k's
/// least prime. Every step of the row uses the one D.
type Special = (usize, &'static [(i64, u32)], i64, &'static [Pair], Pair, i64, u32);

const SPECIALS: [Special; 9] = [
    (12, &[(5, 1), (19, 1)], -4, &[(12, 37), (4, 5), (4, 5)], (4, 5), 3, 5),
    (13, &[(3, 1), (173, 1)], -3, &[(5, 7), (1, 1), (5, 7)], (1, 1), 5, 3),
    (
        14,
        &[(3, 1), (5, 1), (7, 1), (953, 1)],
        -3,
        &[(13, 43), (1, 1), (5, 7), (5, 7), (5, 7)],
        (1, 1),
        19,
        3,
    ),
    (
        15,
        &[(3, 1), (7, 1), (13, 1)],
        -3,
        &[(13, 43), (1, 1), (5, 7), (5, 7)],
        (1, 1),
        5,
        3,
    ),
    (16, &[(7, 1), (179, 1)], -4, &[(18, 82), (4, 5), (4, 5)], (4, 5), 3, 7),
    (
        17,
        &[(5, 2), (13, 1), (17, 1), (181, 1)],
        -4,
        &[(12, 37), (4, 5), (4, 5), (4, 5), (4, 5)],
        (4, 5),
        3,
        5,
    ),
    (
        18,
        &[(3, 1), (5, 1), (13, 1)],
        -3,
        &[(5, 7), (1, 1), (5, 7), (5, 7)],
        (1, 1),
        7,
        3,
    ),
    (19, &[(11, 1), (337, 1)], -4, &[(12, 37), (4, 5), (4, 5)], (4, 5), 3, 11),
    (
        20,
        &[(5, 1), (7, 1), (11, 1), (263, 1)],
        -4,
        &[(8, 17), (4, 5), (4, 5), (8, 17), (4, 5)],
        (4, 5),
        3,
        5,
    ),
];

/// Every step of one `special.tsv` row, all of them valid: Corollary 8 with N + 1 fully factored (R₂ = 1) and with
/// F₂ = 2^n (R₂ = k); Corollary 10, Theorems 17 and 19 on F₂ = 2^n; and Theorem 20 with F₁ = 2, B₁ = 2 and (II)'s
/// witness 2 (2² − 1 = 3 is prime to N).
fn special_steps(&(line, k_factors, d, pairs, r_pair, a, b2): &Special) -> Vec<Certificate> {
    let text = SPECIAL.lines().nth(line - 1).expect("row");
    let [n, form, _] = text.split('\t').collect::<Vec<_>>()[..] else {
        panic!("{text}")
    };
    let n: BigInt = n.parse().expect("n");
    let (k, rest) = form.split_once("*2^").expect("k·2^n − 1");
    let exponent: u32 = rest.strip_suffix("-1").expect("-1").parse().expect("n");
    let k: i64 = k.parse().expect("k");
    assert_eq!(n, &(&big(k) * &BigInt::ONE.shl(exponent.into())) - &BigInt::ONE);
    let product = k_factors.iter().fold(1, |f, &(q, e)| f * q.pow(e));
    assert_eq!(product, k);
    let mut all_factors = vec![(2, exponent)];
    all_factors.extend_from_slice(k_factors);
    let two = &[(2, exponent)];
    let bound = Some((b2, r_pair));
    vec![
        morrison(n.clone(), plus(&all_factors, d, pairs, None)),
        morrison(n.clone(), plus(two, d, &pairs[..1], None)),
        morrison(n.clone(), plus(two, d, &pairs[..1], bound)),
        cube(n.clone(), 1, plus(two, d, &pairs[..1], None)),
        cube(n.clone(), 1, plus(two, d, &pairs[..1], bound)),
        combined(
            n,
            1,
            minus(&[(2, 1)], &[a], Some((2, 2))),
            plus(two, d, &pairs[..1], bound),
        ),
    ]
}

fn special_rows(rows: impl Iterator<Item = usize>) {
    for row in rows.map(|i| &SPECIALS[i]) {
        for certificate in special_steps(row) {
            accepted(&certificate);
        }
    }
}

#[test]
fn plus_accepts_special() {
    // Lines 12–17, up to 1,000 bits.
    special_rows(0..6);
}

#[test]
#[ignore = "3,300 bits: run by the optimized CI step"]
fn plus_accepts_special_3300_bits() {
    special_rows(6..9);
}

/// 2^p − 1 with F₂ = 2^p = N + 1 (Corollary 8, R₂ = 1): D = 12 and (P, Q) = (2, −2) for every Mersenne prime, as
/// N ≡ 7 (mod 24) makes (3/N) = (−2/N) = −1, so U_((N+1)/2) ≢ 0 by BLS Theorem 9. F₂ has bits(N) + 1 bits.
fn mersenne(p: u32) -> Certificate {
    let n = &BigInt::ONE.shl(p.into()) - &BigInt::ONE;
    morrison(n, plus(&[(2, p)], 12, &[(2, -2)], None))
}

#[test]
fn plus_accepts_mersenne() {
    for p in [3, 5, 7, 13, 17, 19, 31, 61, 89, 107, 127, 521, 607, 1279] {
        accepted(&mersenne(p));
    }
}

#[test]
#[ignore = "up to 4,423 bits: run by the optimized CI step"]
fn plus_accepts_mersenne_large() {
    for p in [2203, 2281, 3217, 4253, 4423] {
        assert!(check(&mersenne(p)), "{p}");
    }
}

#[test]
fn plus_accepts_small() {
    // A step may prove a prime below 2^16: 7 + 1 = 2^3, with Fibonacci's (1, −1) and (5/7) = −1.
    accepted(&morrison(7, plus(&[(2, 3)], 5, &[(1, -1)], None)));
    // Corollary 10 where Corollary 8 fails: 11 + 1 = 4·3, (4 − 1)² = 9 < 11; with B₂ = 2, the smallest, (8 − 1)² > 11.
    accepted(&morrison(11, plus(&[(2, 2)], -3, &[(5, 7)], Some((2, (1, 1))))));
    refused(&morrison(11, plus(&[(2, 2)], -3, &[(5, 7)], None)), &["Cor 8"]);
    // Theorem 17, deciding where Corollary 8 fails: F₂ = 4 for 19 (R₂ = 5 = 8 − 3, r < 0) and 43 (R₂ = 11 = 8 + 3);
    // m = 2 for 83 and 107 and m = 3 for 211 and 331, each refused with one m less by the inequality alone.
    accepted(&cube(19, 1, plus(&[(2, 2)], -4, &[(2, 2)], None)));
    accepted(&cube(43, 1, plus(&[(2, 2)], -4, &[(2, 2)], None)));
    for (n, m, d, pair) in [
        (83, 2, -3, (7, 13)),
        (107, 2, -3, (5, 7)),
        (211, 3, -4, (2, 2)),
        (331, 3, -4, (2, 2)),
    ] {
        accepted(&cube(n, m, plus(&[(2, 2)], d, &[pair], None)));
        refused(&cube(n, m - 1, plus(&[(2, 2)], d, &[pair], None)), &["(17)"]);
    }
    // Theorem 19, deciding where Corollary 10 fails: 53 + 1 = 2·27, B₂ = 3; with B₂ = 2, (22) fails.
    accepted(&cube(53, 1, plus(&[(2, 1)], -3, &[(3, 3)], Some((3, (1, 1))))));
    refused(
        &cube(53, 1, plus(&[(2, 1)], -3, &[(3, 3)], Some((2, (1, 1))))),
        &["(22)"],
    );
    refused(
        &morrison(53, plus(&[(2, 1)], -3, &[(3, 3)], Some((3, (1, 1))))),
        &["Cor 10"],
    );
    accepted(&cube(41, 1, plus(&[(2, 1)], -3, &[(3, 3)], Some((3, (1, 1))))));
}

#[test]
fn plus_accepts_theorem_20() {
    // Neither side alone: (B₁F₁)² ≤ N and (B₂F₂ − 1)² ≤ N. G is the first term for 659, the second for 379, all three
    // at once for 1709 (so the λ test runs, with λ = 0 only), and the third for 829 (r = 0, λ from 1) and 971 (r > 0,
    // λ from 0), where m = 4 is needed: with m = 3 only the inequality fails.
    type Minus = (&'static [(i64, u32)], &'static [i64], (u32, i64));
    type Plus = (&'static [(i64, u32)], i64, &'static [Pair], (u32, Pair));
    let cases: [(i64, u32, Minus, Plus); 5] = [
        (
            659,
            1,
            (&[(2, 1)], &[2], (7, 2)),
            (&[(2, 2)], -3, &[(5, 7)], (3, (1, 1))),
        ),
        (
            379,
            1,
            (&[(2, 1)], &[2], (3, 2)),
            (&[(2, 2)], -4, &[(2, 2)], (5, (4, 5))),
        ),
        (
            1709,
            1,
            (&[(2, 2)], &[2], (7, 2)),
            (&[(2, 1), (5, 1)], -3, &[(3, 3), (5, 7)], (3, (1, 1))),
        ),
        (
            829,
            4,
            (&[(2, 2)], &[2], (3, 2)),
            (&[(2, 1)], -7, &[(1, 2)], (5, (1, 2))),
        ),
        (
            971,
            4,
            (&[(2, 1)], &[2], (5, 2)),
            (&[(2, 2)], -3, &[(11, 31)], (3, (1, 1))),
        ),
    ];
    for (n, m, (f1, w, b1), (f2, d, l, b2)) in cases {
        let step = |m| combined(n, m, minus(f1, w, Some(b1)), plus(f2, d, l, Some(b2)));
        accepted(&step(m));
        if m > 1 {
            refused(&step(m - 1), &["(20)"]);
        }
        let (n, (b1, b2)) = (big(n), (b1.0, b2.0));
        let f1 = f1.iter().fold(1, |f, &(q, e)| f * q.pow(e));
        let f2 = f2.iter().fold(1, |f, &(q, e)| f * q.pow(e));
        assert!(big(i64::from(b1) * f1).square() <= n && big(i64::from(b2) * f2 - 1).square() <= n);
    }
}

#[test]
fn plus_accepts_medium() {
    // 123 bits, F₂ = 2^20·3^6·5^2·7·11 below √N: Theorem 17 with m = 2 (refused with m = 1), s ≠ 0.
    let n: BigInt = "7095055235339323738448179817899622399".parse().expect("n");
    let f2 = [(2, 20), (3, 6), (5, 2), (7, 1), (11, 1)];
    let l = [(7, 13), (7, 13), (5, 7), (5, 7), (5, 7)];
    accepted(&cube(n.clone(), 2, plus(&f2, -3, &l, None)));
    refused(&cube(n.clone(), 1, plus(&f2, -3, &l, None)), &["(17)"]);
    refused(&morrison(n, plus(&f2, -3, &l, None)), &["Cor 8"]);
    // 134 bits, F₂ = 2^25·3^5·5^2·7·13, R₂ with no prime factor below B₂ = 65521: Theorem 19, Corollary 10 refused.
    let n: BigInt = "12197238495795952636903216091748945100799".parse().expect("n");
    let f2 = [(2, 25), (3, 5), (5, 2), (7, 1), (13, 1)];
    let l = [(11, 31), (11, 31), (5, 7), (5, 7), (5, 7)];
    accepted(&cube(n.clone(), 1, plus(&f2, -3, &l, Some((65_521, (5, 7))))));
    refused(&morrison(n, plus(&f2, -3, &l, Some((65_521, (5, 7))))), &["Cor 10"]);
}

#[test]
fn plus_accepts_edges() {
    // B₂ = 2^16, the largest: 262147 = 4·65537 − 1, R₂ = 65537 prime; Corollary 8 fails, Corollary 10 and Theorem 19
    // hold.
    let bound = Some((CAP, (4, 5)));
    accepted(&morrison(262_147, plus(&[(2, 2)], -4, &[(2, 2)], bound)));
    accepted(&cube(262_147, 1, plus(&[(2, 2)], -4, &[(2, 2)], bound)));
    // m = 2^16, the largest: 8591900671 = 2^17·65551 − 1; R₂ = 65551 > m keeps N itself out of the λ test.
    accepted(&cube(8_591_900_671_i64, CAP, plus(&[(2, 17)], -4, &[(8, 17)], None)));
    // Theorem 20 with m = 2^16 and the third term as G, so the λ test runs 2^16 times (B₁ = B₂ = 2).
    let edge = |m| {
        let minus = minus(&[(2, 1), (3, 1), (7, 1)], &[3, 3, 2], Some((2, 2)));
        combined(
            6_889_284_151_i64,
            m,
            minus,
            plus(&[(2, 3)], -4, &[(12, 37)], Some((2, (4, 5)))),
        )
    };
    accepted(&edge(CAP));
    // Theorem 20 with B₁ = 2^16: 268496897 = 4096·65551 + 1, R₁ = 65551 prime.
    let wide = |b1| {
        combined(
            268_496_897,
            1,
            minus(&[(2, 12)], &[3], Some((b1, 2))),
            plus(&[(2, 1)], -3, &[(3, 3)], Some((3, (1, 1)))),
        )
    };
    accepted(&wide(CAP));
    // P and Q of either sign and D of either sign. (The special rows repeat a pair within a step, and mix two.)
    for (d, pair) in [
        (5, (-1, -1)),
        (5, (5, 5)),
        (-11, (-3, 5)),
        (20, (-4, -1)),
        (-16, (2, 5)),
    ] {
        accepted(&morrison(7, plus(&[(2, 3)], d, &[pair], None)));
    }
}

#[test]
fn plus_forgeries_factor_list() {
    // A factor without a pair: 119 = 7·17, 119 + 1 = 2^3·3·5. Only 2's pair is given; checked, F₂ = 24 > √119 + 1.
    composite(119, 7, 17);
    refused(
        &morrison(119, plus(&[(2, 3), (3, 1)], 13, &[(3, -1)], None)),
        &["canonical factors"],
    );
    // Non-canonical lists on the prime 23 (23 + 1 = 2^3·3): an extra pair, an exponent of 0, a duplicate or split
    // prime, unsorted, empty.
    let f = |factors: &[(i64, u32)], pairs: &[Pair]| morrison(23, plus(factors, -3, pairs, None));
    accepted(&f(&[(2, 3), (3, 1)], &[(5, 7), (1, 1)]));
    refused(&f(&[(2, 3), (3, 1)], &[(5, 7), (1, 1), (1, 1)]), &["canonical factors"]);
    refused(&f(&[(2, 3), (3, 0)], &[(5, 7), (1, 1)]), &["canonical factors"]);
    refused(
        &f(&[(2, 3), (3, 1), (3, 1)], &[(5, 7), (1, 1), (1, 1)]),
        &["canonical factors", "F2 R2 = N+1", "(F2,R2)=1", "R2 > 1"],
    );
    refused(
        &f(&[(2, 1), (2, 2), (3, 1)], &[(5, 7), (5, 7), (1, 1)]),
        &["canonical factors"],
    );
    refused(&f(&[(3, 1), (2, 3)], &[(1, 1), (5, 7)]), &["canonical factors"]);
    refused(&f(&[], &[]), &["canonical factors", "F2 even", "Cor 8"]);
}

#[test]
fn plus_forgeries_factor_primes() {
    // A composite below 2^16 posing as a prime: 65 = 5·13, 65 + 1 = 2·33. Theorem 16 then gives n ≡ ±1 only modulo
    // one prime power of 33.
    composite(65, 5, 13);
    composite(33, 3, 11);
    refused(
        &morrison(65, plus(&[(2, 1), (33, 1)], -48, &[(0, 12), (4, 16)], None)),
        &["factor primes"],
    );
    // 65537 ≥ 2^16 cited with no step to prove it (262147 + 1 = 4·65537); with a Pratt step first, it is accepted.
    let cites = morrison(262_147, plus(&[(2, 2), (65_537, 1)], -4, &[(2, 2), (4, 5)], None));
    refused(&cites, &["factor primes"]);
    let leaf = Node::Pratt {
        p: big(65_537),
        a: big(3),
        factors: vec![(big(2), 16)],
    };
    let mut nodes = vec![leaf];
    nodes.extend(cites.nodes.iter().cloned());
    let tree = Certificate { nodes };
    assert!(check(&tree), "{}", tree.to_text());
    // A forward reference: the factor's step after the step that cites it.
    let forward = Certificate {
        nodes: tree.nodes.iter().rev().cloned().collect(),
    };
    assert!(!check(&forward));
    // A self reference: N among its own factors. N ∤ N + 1, so F₂ passes N + 1 and (III) for N has no index.
    let own = morrison(
        23,
        plus(&[(2, 3), (3, 1), (23, 1)], -3, &[(5, 7), (1, 1), (1, 1)], None),
    );
    refused(&own, &["F2 R2 = N+1", "(F2,R2)=1", "R2 > 1", "(III) gcd"]);
    // In a combined step, the N − 1 side's factors keep the same rules: 9 posing as a prime factor of N − 1.
    let n_minus = combined(
        1709,
        1,
        minus(&[(2, 2), (9, 1)], &[2, 2], Some((7, 2))),
        plus(&[(2, 1), (5, 1)], -3, &[(3, 3), (5, 7)], Some((3, (1, 1)))),
    );
    refused(
        &n_minus,
        &["factor primes (minus)", "F1 R1 = N-1", "(I) gcd", "(II) gcd"],
    );
}

#[test]
fn plus_forgeries_standing_notation() {
    // F₂ odd, on primes: F₂ = 9 for 17 (R₂ = 2). As with F₁ for the N − 1 steps, Corollaries 8 and 10 do not need F₂
    // even (n ≡ ±1 (mod F₂) still gives n ≥ F₂ − 1), so these are primes.
    refused(&morrison(17, plus(&[(3, 2)], -3, &[(5, 7)], None)), &["F2 even"]);
    refused(&cube(17, 1, plus(&[(3, 2)], -3, &[(5, 7)], None)), &["F2 even"]);
    // F₂ ∤ N + 1: 2^3 does not divide 27 + 1 = 4·7, and with R₂ = ⌊28/8⌋ = 3, Corollary 8 would see F₂ = 8 > √27 + 1;
    // 2^2 does not divide 21 + 1 = 2·11.
    composite(27, 3, 9);
    refused(&morrison(27, plus(&[(2, 3)], -55, &[(-1, 14)], None)), &["F2 R2 = N+1"]);
    composite(21, 3, 7);
    refused(
        &cube(21, 1, plus(&[(2, 2)], -55, &[(-21, 124)], None)),
        &["F2 R2 = N+1"],
    );
    // (F₂, R₂) = 2: 23 + 1 = 6·4, on a prime (Theorem 16's proof gives qᵢ's full power in N + 1 regardless).
    refused(
        &morrison(23, plus(&[(2, 1), (3, 1)], -3, &[(5, 7), (1, 1)], None)),
        &["(F2,R2)=1"],
    );
    refused(
        &cube(23, 1, plus(&[(2, 1), (3, 1)], -3, &[(5, 7), (1, 1)], None)),
        &["(F2,R2)=1"],
    );
    // R₂ = 1 (7 + 1 = 2^3): allowed with Corollary 8 only. With (IV), (U_(N+1), N) = N as well.
    let full = || plus(&[(2, 3)], 5, &[(1, -1)], None);
    accepted(&morrison(7, full()));
    refused(&cube(7, 1, full()), &["R2 > 1"]);
    let bounded = || plus(&[(2, 3)], 5, &[(1, -1)], Some((2, (1, -1))));
    refused(&morrison(7, bounded()), &["R2 > 1", "(IV) gcd"]);
    refused(&cube(7, 1, bounded()), &["R2 > 1", "(IV) gcd"]);
    // N even or below 2.
    refused(
        &morrison(22, plus(&[(23, 1)], 5, &[(1, -1)], None)),
        &["N odd, N > 1", "F2 even", "(D/N) = -1", "(III) N | U"],
    );
    for n in [1, 0, -7] {
        assert!(!check(&morrison(n, plus(&[(2, 1)], 5, &[(1, -1)], None))), "{n}");
    }
}

#[test]
fn plus_forgeries_one_discriminant() {
    // Two discriminants inside (III): 119 = 7·17, 2's pair (3, −1) has D = 13 and 3's pair (1, 1) has D = −3, each
    // with (D/119) = −1. Theorem 16's proof then gives 7 ≡ −1 (mod 8) and 7 ≡ +1 (mod 3): no ε_n.
    composite(119, 7, 17);
    let pairs = [(3, -1), (1, 1)];
    refused(
        &morrison(119, plus(&[(2, 3), (3, 1)], 13, &pairs, None)),
        &["P^2-4Q = D"],
    );
    refused(
        &morrison(119, plus(&[(2, 3), (3, 1)], -3, &pairs, None)),
        &["P^2-4Q = D"],
    );
    // (IV) with another discriminant: 209 = 11·19, (III) at D = −3 and (IV) at D = −7 (both with (D/209) = −1) pass
    // Corollary 10 otherwise (F₂ = 6, R₂ = 35, B₂ = 5).
    composite(209, 11, 19);
    let other = plus(&[(2, 1), (3, 1)], -3, &[(3, 3), (1, 1)], Some((5, (-25, 158))));
    assert_eq!(25 * 25 - 4 * 158, -7);
    refused(&morrison(209, other), &["P^2-4Q = D"]);
    // On primes, where the chain alone cannot tell: 8191 + 1 = 2^13, so U_8192 and U_4096 take doublings only, which
    // never use D; (2, −2) has D = 12, not the step's −4. And (−6, 3), with D = 24, passes (IV) for 11 at D = −3 too.
    refused(&morrison(8191, plus(&[(2, 13)], -4, &[(2, -2)], None)), &["P^2-4Q = D"]);
    refused(
        &morrison(11, plus(&[(2, 2)], -3, &[(5, 7)], Some((3, (-6, 3))))),
        &["P^2-4Q = D"],
    );
    // (D/N) = +1 and (D/N) = 0. Given gcd(N, Q) = 1 and (III), (D/N) ≡ N ≡ −1 (mod F₂), so (D/N) = +1 needs F₂ = 2,
    // where Corollaries 8 and 10 and Theorems 17, 19 and 20 still hold with ε_n = (D/n); and (D/n) = 0 for a prime
    // n | N breaks (III). No step breaks this condition alone.
    composite(119, 7, 17);
    refused(
        &morrison(119, plus(&[(2, 3), (3, 1)], 8, &[(4, 2), (4, 2)], None)),
        &["(D/N) = -1", "(III) gcd"],
    );
    refused(
        &morrison(119, plus(&[(2, 3), (3, 1)], 21, &[(5, 1), (5, 1)], None)),
        &["(D/N) = -1", "(III) N | U", "(III) gcd"],
    );
    // Q = 0 (D = P², so (D/N) ≠ −1) and gcd(N, Q) > 1 (n | Q gives U_k ≡ P^(k−1) (mod n), never 0).
    refused(
        &morrison(7, plus(&[(2, 3)], 9, &[(3, 0)], None)),
        &["(D/N) = -1", "Q != 0", "(N,Q) = 1", "(III) N | U"],
    );
    // For a prime N, N | Q makes D ≡ P² a square; 119 = 7·17 with Q = 7 keeps (D/N) = −1.
    refused(
        &morrison(119, plus(&[(2, 3), (3, 1)], -27, &[(1, 7), (1, 7)], None)),
        &["(N,Q) = 1", "(III) N | U"],
    );
}

#[test]
fn plus_forgeries_pair_size() {
    // A valid step on 7 with P moved by 2N·2^32768 and Q to match: the same sequences modulo N, but P and Q of more
    // than 2^15 bits. D likewise, moved by 4N·2^32768 with Q.
    let shift = BigInt::ONE.shl(MAX_BITS);
    let p = &big(1) + &(&big(14) * &shift);
    let q = &(&p.square() - &big(5)).shr_floor(2);
    let mut step = plus(&[(2, 3)], 5, &[(1, -1)], None);
    step.pairs[0] = (p, q.clone());
    refused(&morrison(7, step), &["pair size"]);
    let mut step = plus(&[(2, 3)], 5, &[(1, -1)], None);
    step.d = &big(5) + &(&big(28) * &shift);
    step.pairs[0].1 = &big(-1) - &(&big(7) * &shift);
    refused(&morrison(7, step), &["pair size"]);
}

#[test]
fn plus_forgeries_size_limit() {
    // 2^44497 − 1 is a Mersenne prime (44,497 bits), the first past the limit; 2^23209 − 1 is the last within it. Its
    // Corollary 8 step is otherwise valid (D = 12 and (2, −2), as for every Mersenne prime); the other conditions are
    // asserted without the chains, which the checker would run only without the limit.
    let past = mersenne(44_497);
    assert_eq!(broken(&past, false), ["N bits"]);
    assert!(!check(&past));
    assert_eq!(broken(&mersenne(23_209), false), Vec::<&str>::new());
}

#[test]
fn plus_forgeries_condition_3() {
    // N ∤ U_(N+1): 21 = 3·7, 21 + 1 = 2·11, 11's pair (−22, 131). Then (U_((N+1)/q), N) > 1: 15 = 3·5, F₂ = 16.
    composite(21, 3, 7);
    refused(
        &morrison(21, plus(&[(2, 1), (11, 1)], -40, &[(0, 10), (-22, 131)], None)),
        &["(III) N | U"],
    );
    // Every distinct pair is checked: (−19, 104), 11's pair, fails and sorts after 2's (−21, 124).
    refused(
        &morrison(21, plus(&[(2, 1), (11, 1)], -55, &[(-21, 124), (-19, 104)], None)),
        &["(III) N | U"],
    );
    composite(15, 3, 5);
    refused(&morrison(15, plus(&[(2, 4)], -32, &[(0, 8)], None)), &["(III) gcd"]);
    // The index is (N + 1)/q: for 15 with (−15, 68), (U_8, 15) > 1, while (U_7, 15) = 1 at (N − 1)/2.
    refused(&morrison(15, plus(&[(2, 4)], -47, &[(-15, 68)], None)), &["(III) gcd"]);
    let (n, p, q) = (big(15), big(-15), big(68));
    let u7 = |k: i64| {
        let mut previous_current = (BigInt::ZERO, BigInt::ONE);
        for _ in 1..k {
            let (a, b) = previous_current;
            previous_current = (b.clone(), md(&(&(&p * &b) - &(&q * &a)), &n));
        }
        previous_current.1
    };
    assert!(u7(7).gcd(&n).is_one() && !u7(8).gcd(&n).is_one());
    // A square Q: U_((N+1)/2) ≡ 0 (mod N) for a prime N (BLS Theorem 9), so Q = 1 fails (III) for q = 2.
    refused(&morrison(7, plus(&[(2, 3)], 5, &[(3, 1)], None)), &["(III) gcd"]);
    // Bounded forms, and Theorem 17: (III) gcd for 35 (F₂ = 4, B₂ = 2) and 39 (F₂ = 8); N ∤ U_(N+1) for 209 and 55.
    composite(35, 5, 7);
    refused(
        &morrison(35, plus(&[(2, 2)], -27, &[(-23, 139)], Some((2, (-23, 139))))),
        &["(III) gcd"],
    );
    composite(39, 3, 13);
    refused(&cube(39, 1, plus(&[(2, 3)], -40, &[(-14, 59)], None)), &["(III) gcd"]);
    composite(209, 11, 19);
    refused(
        &morrison(
            209,
            plus(&[(2, 1), (5, 1)], -27, &[(-9, 27), (-23, 139)], Some((2, (-9, 27)))),
        ),
        &["(III) N | U"],
    );
    composite(55, 5, 11);
    refused(
        &cube(55, 1, plus(&[(2, 3)], -32, &[(-24, 152)], None)),
        &["(III) N | U"],
    );
}

#[test]
fn plus_forgeries_condition_4() {
    // 21 = 3·7 with F₂ = 2 and R₂ = 11: (IV)'s N ∤ U_(N+1), then (U_((N+1)/R₂), N) > 1; and 57, 115 under Theorem 19.
    composite(21, 3, 7);
    refused(
        &morrison(21, plus(&[(2, 1)], -40, &[(0, 10)], Some((11, (-22, 131))))),
        &["(IV) N | U"],
    );
    refused(
        &morrison(21, plus(&[(2, 1)], -31, &[(-21, 118)], Some((11, (-21, 118))))),
        &["(IV) gcd"],
    );
    composite(57, 3, 19);
    refused(
        &cube(57, 1, plus(&[(2, 1)], -40, &[(0, 10)], Some((29, (-22, 131))))),
        &["(IV) N | U"],
    );
    composite(115, 5, 23);
    refused(
        &cube(115, 1, plus(&[(2, 2)], -24, &[(-22, 127)], Some((2, (-22, 127))))),
        &["(IV) gcd"],
    );
}

#[test]
fn plus_forgeries_bound() {
    // 5 ≥ B₂ but 3 | R₂ = 33 (65 + 1 = 2·33): Corollary 10 would see (5·2 − 1)² > 65; B₂ = 4 under Theorem 19.
    composite(65, 5, 13);
    refused(
        &morrison(65, plus(&[(2, 1)], -27, &[(-9, 27)], Some((5, (-23, 139))))),
        &["R2 trial"],
    );
    refused(
        &cube(65, 1, plus(&[(2, 1)], -27, &[(-9, 27)], Some((4, (-23, 139))))),
        &["R2 trial"],
    );
    // B₂ outside 2 ≤ B₂ ≤ 2^16, on primes: 1 (vacuous) where F₂ alone is enough, 0, and 2^16 + 1 with R₂ = 65537.
    let row = |b2| {
        let n = &(&big(95) * &BigInt::ONE.shl(320)) - &BigInt::ONE;
        (n.clone(), plus(&[(2, 320)], -4, &[(12, 37)], Some((b2, (4, 5)))))
    };
    let (n, step) = row(1);
    refused(&morrison(n.clone(), step.clone()), &["B2 range"]);
    refused(&cube(n, 1, step), &["B2 range"]);
    let (n, step) = row(0);
    refused(&morrison(n.clone(), step.clone()), &["B2 range", "Cor 10"]);
    refused(&cube(n, 1, step), &["B2 range", "(22)"]);
    let above = Some((CAP + 1, (4, 5)));
    refused(&morrison(262_147, plus(&[(2, 2)], -4, &[(2, 2)], above)), &["B2 range"]);
    refused(&cube(262_147, 1, plus(&[(2, 2)], -4, &[(2, 2)], above)), &["B2 range"]);
}

#[test]
fn plus_forgeries_corollaries() {
    // Corollary 8: 21 = 3·7 with F₂ = 2. Corollary 10: 65 = 5·13 with F₂ = 2 and B₂ = 2, (2·2 − 1)² < 65.
    composite(21, 3, 7);
    refused(&morrison(21, plus(&[(2, 1)], -40, &[(0, 10)], None)), &["Cor 8"]);
    composite(65, 5, 13);
    refused(
        &morrison(65, plus(&[(2, 1)], -27, &[(-9, 27)], Some((2, (-23, 139))))),
        &["Cor 10"],
    );
    // F₂ even and (F₂, R₂) = 1 leave no equality case, and no composite between: a composite N with (III) is
    // (cF₂ ∓ 1)(dF₂ ± 1) ≥ F₂² − 1, and N = F₂² − 1 has R₂ = F₂; so F₂ > √N + 1 and F₂ > √N refuse the same N.
}

#[test]
fn plus_forgeries_theorem_17() {
    // m = 0 makes the right side negative; m = 2^16 + 1 on a prime (m = 2^16 is accepted in `plus_accepts_edges`).
    refused(&cube(19, 0, plus(&[(2, 2)], -4, &[(2, 2)], None)), &["m range", "(17)"]);
    refused(
        &cube(8_591_900_671_i64, CAP + 1, plus(&[(2, 17)], -4, &[(8, 17)], None)),
        &["m range"],
    );
    // λF₂ ± 1 | N for λ < m, each sign alone: 115 = 5·23 with 1·4 + 1 = 5, and 123 = 3·41 with 1·4 − 1 = 3.
    composite(115, 5, 23);
    refused(&cube(115, 2, plus(&[(2, 2)], -59, &[(-17, 87)], None)), &["lambda"]);
    composite(123, 3, 41);
    refused(&cube(123, 2, plus(&[(2, 2)], -43, &[(-17, 83)], None)), &["lambda"]);
    // Past the inequality: 33 = 3·11 with F₂ = 2.
    composite(33, 3, 11);
    refused(&cube(33, 1, plus(&[(2, 1)], -56, &[(0, 14)], None)), &["(17)"]);
    // At equality: 365 = 5·73 = (1·6 − 1)(2·36 + (1 − 1)·6 + 1), with R₂ = 61 = 12·5 + 1 and r² + 8s = 41 not a
    // square; and 203 = 7·29 = (2·4 − 1)(2·16 + (2 − 3)·4 + 1) with m = 2.
    composite(365, 5, 73);
    refused(
        &cube(365, 1, plus(&[(2, 1), (3, 1)], -3, &[(3, 3), (3, 3)], None)),
        &["(17)"],
    );
    composite(203, 7, 29);
    refused(&cube(203, 2, plus(&[(2, 2)], -36, &[(-6, 18)], None)), &["(17)"]);
    // |r|, not r: 115 = 5·23 with R₂ = 29 = 8·4 − 3. With r = −3 the right side would be 3·49 = 147 > 115; with
    // |r| = 3 it is 3·25 = 75, and r² + 8s = 41 is not a square.
    refused(&cube(115, 1, plus(&[(2, 2)], -59, &[(-17, 87)], None)), &["(17)"]);
    // The composite outcome: 27 = 3^3 with R₂ = 7 = 8 − 1, s = 1, r² + 8s = 9 = 3² (and r² − 8s = −7 is not one).
    composite(27, 3, 9);
    refused(&cube(27, 1, plus(&[(2, 2)], -40, &[(-16, 74)], None)), &["square"]);
}

#[test]
fn plus_forgeries_theorem_19() {
    // m plays no part in Theorem 19: the canonical step has m = 1.
    refused(
        &cube(53, 2, plus(&[(2, 1)], -3, &[(3, 3)], Some((3, (1, 1))))),
        &["m range"],
    );
    // Past (22): 65 = 5·13 with F₂ = 2, B₂ = 2; at equality with B₂ = 3: 65 = (3·2 − 1)(2·4 + (3 − 1)·2 + 1).
    composite(65, 5, 13);
    refused(
        &cube(65, 1, plus(&[(2, 1)], -27, &[(-9, 27)], Some((2, (-23, 139))))),
        &["(22)"],
    );
    refused(
        &cube(65, 1, plus(&[(2, 1)], -48, &[(0, 12)], Some((3, (-4, 16))))),
        &["(22)"],
    );
    // The composite outcome: 299 = 13·23, R₂ = 75 = 8·9 + 3, r² + 8s = 81 = 9².
    composite(299, 13, 23);
    refused(
        &cube(299, 1, plus(&[(2, 2)], -36, &[(-16, 73)], Some((3, (-16, 73))))),
        &["square"],
    );
}

#[test]
fn plus_forgeries_theorem_20() {
    // Composites, each passing every other condition: (I)'s gcd for 341 = 11·31, (II)'s for 125 = 5^3, (III)'s for
    // 671 = 11·61, (IV)'s for 91 = 7·13, and the inequality for 2501 = 41·61.
    composite(341, 11, 31);
    let c = combined(
        341,
        4,
        minus(&[(2, 2)], &[2], Some((2, 2))),
        plus(&[(2, 1)], -48, &[(0, 12)], Some((3, (-4, 16)))),
    );
    refused(&c, &["(I) gcd"]);
    composite(125, 5, 25);
    let c = combined(
        125,
        1,
        minus(&[(2, 2)], &[57], Some((2, 57))),
        plus(&[(2, 1)], -48, &[(0, 12)], Some((2, (-4, 16)))),
    );
    refused(&c, &["(II) gcd"]);
    composite(671, 11, 61);
    let c = combined(
        671,
        1,
        minus(&[(2, 1)], &[41], Some((2, 3))),
        plus(&[(2, 5)], -60, &[(-12, 51)], Some((2, (-12, 51)))),
    );
    refused(&c, &["(III) gcd"]);
    composite(91, 7, 13);
    let c = combined(
        91,
        1,
        minus(&[(2, 1)], &[10], Some((2, 3))),
        plus(&[(2, 2)], -43, &[(-15, 67)], Some((2, (-15, 67)))),
    );
    refused(&c, &["(IV) gcd"]);
    composite(2501, 41, 61);
    let c = combined(
        2501,
        1,
        minus(&[(2, 2)], &[8], Some((2, 8))),
        plus(&[(2, 1)], -52, &[(0, 13)], Some((2, (-20, 113)))),
    );
    refused(&c, &["(20)"]);
    // At equality: 13019 = 47·277 = G·(B₁B₂F₁F̄₂ + 1) with G = B₁F₁ + 1 = 23·2 + 1 and 277 = 23·3·2·2 + 1, exactly the
    // proof's extreme case w = G, n = pqF₁F̄₂ + 1.
    composite(13_019, 47, 277);
    let c = combined(
        13_019,
        1,
        minus(&[(2, 1)], &[13], Some((23, 4))),
        plus(&[(2, 2)], -12, &[(-40, 403)], Some((3, (-40, 403)))),
    );
    refused(&c, &["(20)"]);
}

/// 1709's valid Theorem 20 step (`plus_accepts_theorem_20`), with its parts replaceable.
fn step_1709(m: u32, minus: NMinus1, plus: NPlus1) -> Certificate {
    combined(1709, m, minus, plus)
}

fn minus_1709() -> NMinus1 {
    minus(&[(2, 2)], &[2], Some((7, 2)))
}

fn plus_1709() -> NPlus1 {
    plus(&[(2, 1), (5, 1)], -3, &[(3, 3), (5, 7)], Some((3, (1, 1))))
}

#[test]
fn plus_forgeries_theorem_20_on_primes() {
    // Invalid steps on primes, one condition each, where no small composite was found (the searches are in the report).
    accepted(&step_1709(1, minus_1709(), plus_1709()));
    // Both bounds are required.
    let mut no_bound = minus_1709();
    no_bound.bound = None;
    refused(&step_1709(1, no_bound, plus_1709()), &["bounds present"]);
    let mut no_bound = plus_1709();
    no_bound.bound = None;
    refused(&step_1709(1, minus_1709(), no_bound), &["bounds present"]);
    // The N − 1 side's conditions: F₁ odd (1709 − 1 = 4·7·61: F₁ = 7), F₁ ∤ N − 1, (F₁, R₁) = 2 (F₁ = 2), R₁ = 1,
    // the witness range, B₁ outside its range and R₁'s trial division. (For a prime N every witness is a psp base:
    // the composites of `check_minus` break psp through the same code.)
    refused(
        &step_1709(1, minus(&[(7, 1)], &[3], Some((2, 2))), plus_1709()),
        &["F1 even"],
    );
    // (II)'s index (N − 1)/R₁ needs R₁ | N − 1, so F₁ ∤ N − 1 breaks (II) too in Theorem 20.
    refused(
        &step_1709(1, minus(&[(2, 3)], &[2], Some((2, 2))), plus_1709()),
        &["F1 R1 = N-1", "(II) gcd"],
    );
    refused(
        &step_1709(1, minus(&[(2, 1)], &[2], Some((7, 2))), plus_1709()),
        &["(F1,R1)=1", "R1 trial"],
    );
    // R₁ = 1 breaks (II) (a^(N−1) − 1 ≡ 0) and, as r = 1 and G is the third term, λ = 0 gives F₁ + 1 = N.
    let full = minus(&[(2, 2), (7, 1), (61, 1)], &[2, 3, 2], Some((2, 2)));
    refused(&step_1709(1, full, plus_1709()), &["R1 > 1", "(II) gcd", "lambda"]);
    // A witness moved by N keeps the powers and leaves the range, for (I) and for (II).
    refused(
        &step_1709(1, minus(&[(2, 2)], &[1709 + 2], Some((7, 2))), plus_1709()),
        &["witness range"],
    );
    refused(
        &step_1709(1, minus(&[(2, 2)], &[2], Some((7, 1709 + 2))), plus_1709()),
        &["witness range"],
    );
    refused(
        &step_1709(1, minus(&[(2, 2)], &[2], Some((1, 2))), plus_1709()),
        &["B1 range"],
    );
    refused(
        &step_1709(1, minus(&[(2, 2)], &[2], Some((8, 2))), plus_1709()),
        &["R1 trial"],
    );
    // B₁ = 2^16 + 1: 268497897 = 4096·65551 + 1 with R₁ = 65551 prime (B₁ = 2^16 is accepted in
    // `plus_accepts_edges`).
    let wide = combined(
        268_496_897,
        1,
        minus(&[(2, 12)], &[3], Some((CAP + 1, 2))),
        plus(&[(2, 1)], -3, &[(3, 3)], Some((3, (1, 1)))),
    );
    refused(&wide, &["B1 range"]);
    // The N + 1 side within Theorem 20: R₂ = 1 (1709 + 1 = 2·3^2·5·19), another D for (IV) ((2, 3) has D = −8, with
    // (−8/1709) = −1), B₂ outside its range.
    let full = plus(
        &[(2, 1), (3, 2), (5, 1), (19, 1)],
        -3,
        &[(3, 3), (5, 7), (5, 7), (5, 7)],
        Some((3, (1, 1))),
    );
    let broken_full = failing(&step_1709(1, minus_1709(), full.clone()));
    assert!(broken_full.contains(&"R2 > 1") && !check(&step_1709(1, minus_1709(), full)));
    let mut other = plus_1709();
    other.bound = Some(Bound2 {
        b: 3,
        r_pair: pair((2, 3)),
    });
    refused(&step_1709(1, minus_1709(), other), &["P^2-4Q = D"]);
    let mut wide_b2 = plus_1709();
    wide_b2.bound = Some(Bound2 {
        b: CAP + 1,
        r_pair: pair((1, 1)),
    });
    assert!(failing(&step_1709(1, minus_1709(), wide_b2.clone())).contains(&"B2 range"));
    assert!(!check(&step_1709(1, minus_1709(), wide_b2)));
    // m outside 1 ≤ m ≤ 2^16: m = 0, and m = 2^16 + 1 on 6889284151 (m = 2^16 is accepted in `plus_accepts_edges`).
    refused(&step_1709(0, minus_1709(), plus_1709()), &["m range"]);
    let edge = combined(
        6_889_284_151_i64,
        CAP + 1,
        minus(&[(2, 1), (3, 1), (7, 1)], &[3, 3, 2], Some((2, 2))),
        plus(&[(2, 3)], -4, &[(12, 37)], Some((2, (4, 5)))),
    );
    refused(&edge, &["m range"]);
    // The λ test when G is the third term: for 829 (r = 0, λ from 1), N = 207·4 + 1 itself is the term at λ = 207,
    // so m = 208 is refused; for 41 (r = 5 ≠ 0, λ from 0), the term at λ = 0 is rF₁ + 1 = 41 itself.
    let m829 = |m| {
        combined(
            829,
            m,
            minus(&[(2, 2)], &[2], Some((3, 2))),
            plus(&[(2, 1)], -7, &[(1, 2)], Some((5, (1, 2)))),
        )
    };
    accepted(&m829(207));
    refused(&m829(208), &["lambda"]);
    let c41 = combined(
        41,
        1,
        minus(&[(2, 3)], &[3], Some((2, 2))),
        plus(&[(2, 1), (7, 1)], -3, &[(3, 3), (5, 7)], Some((2, (1, 1)))),
    );
    refused(&c41, &["lambda"]);
    // G's terms exactly: for 131, G = B₂F₂ − 1 = 7 (the third term too) and 131 ≥ 7·(2·2·2·2 + 1) = 119, refused,
    // where B₂F₂ + 1 would pass; for 3191, accepted, the third term's rF₁ is needed (without it,
    // G·(B₁B₂F₁F̄₂ + 1) ≤ 3191).
    let c131 = combined(
        131,
        1,
        minus(&[(2, 1)], &[2], Some((2, 2))),
        plus(&[(2, 2)], -3, &[(11, 31)], Some((2, (1, 1)))),
    );
    refused(&c131, &["(20)"]);
    accepted(&combined(
        3191,
        3,
        minus(&[(2, 1)], &[11], Some((5, 2))),
        plus(&[(2, 3)], -3, &[(7, 13)], Some((3, (1, 1)))),
    ));
}

/// Far above what a refusal takes on any machine, loaded or not. It guards against a condition checked too late, which
/// lets the checker start a Lucas chain at the size limit: that takes minutes, even optimized.
const BOUND: Duration = Duration::from_secs(10);

#[track_caller]
fn refused_quickly(name: &str, certificate: Certificate) {
    let (send, receive) = mpsc::channel();
    // On its own thread, so that the bound holds even while a chain is running.
    thread::spawn(move || send.send(check(&certificate)));
    assert_eq!(receive.recv_timeout(BOUND), Ok(false), "{name}");
}

/// The N + 1 data from big factors.
fn plus_big(factors: Vec<(BigInt, u32)>, d: i64, pairs: &[Pair], bound: Option<(u32, Pair)>) -> NPlus1 {
    NPlus1 {
        factors,
        ..plus(&[], d, pairs, bound)
    }
}

#[test]
fn hostile_steps() {
    let shl = |x: i64, k: u64| big(x).shl(k);
    let one = BigInt::ONE;
    // N = 3·2^32766 − 1 (32,768 bits, N + 1 = 2^32766·3), and N = M·2^32640 − 1 with M = 2^127 − 1 prime (32,767
    // bits, R₂ = M when F₂ = 2^32640; this N is divisible by 3).
    let n = &shl(3, 32_766) - &one;
    let m127 = &shl(1, 127) - &one;
    let n_m = &(&m127 * &shl(1, 32_640)) - &one;
    let two = |e: u32| vec![(big(2), e)];
    let full = || vec![(big(2), 32_766), (big(3), 1)];
    let pairs = [(4, 5), (4, 5)];
    let mor = |n: &BigInt, f, b| morrison(n.clone(), plus_big(f, -4, &pairs[..1], b));
    let cub = |n: &BigInt, m, f, b| cube(n.clone(), m, plus_big(f, -4, &pairs[..1], b));
    let side = || minus(&[(2, 1)], &[3], Some((2, 2)));
    let com = |n: &BigInt, m, minus, f, b| combined(n.clone(), m, minus, plus_big(f, -4, &pairs[..1], b));
    let iv = Some((3, (4, 5)));
    refused_quickly("exponent 2^32 − 1", mor(&n, two(u32::MAX), None));
    refused_quickly("exponent 2^32 − 1, bls-cube-plus", cub(&n, 1, two(u32::MAX), None));
    refused_quickly("exponent 2^32 − 1, bls-combined", com(&n, 1, side(), two(u32::MAX), iv));
    let above = &shl(1, 32_769) - &one;
    refused_quickly("N of 32,769 bits", mor(&above, two(32_769), None));
    refused_quickly(
        "N of 32,769 bits, bls-combined",
        com(&above, 1, side(), two(32_768), iv),
    );
    let far_above = &shl(1, 100_001) - &one;
    refused_quickly("N of 100,001 bits", mor(&far_above, two(100_001), None));
    // F₂ = 3^20000 odd and above √N + 1, R₂ = 2.
    let odd = &(&big(3).pow(20_000) * &big(2)) - &one;
    refused_quickly(
        "F₂ odd",
        morrison(odd, plus_big(vec![(big(3), 20_000)], -4, &pairs[..1], None)),
    );
    refused_quickly("(F₂, R₂) = 2", mor(&n, vec![(big(2), 32_765), (big(3), 1)], None));
    refused_quickly(
        "R₂ = 1, Corollary 10",
        morrison(n.clone(), plus_big(full(), -4, &pairs, iv)),
    );
    refused_quickly(
        "R₂ = 1, Theorem 17",
        cube(n.clone(), 1, plus_big(full(), -4, &pairs, None)),
    );
    refused_quickly(
        "R₂ = 1, Theorem 19",
        cube(n.clone(), 1, plus_big(full(), -4, &pairs, iv)),
    );
    refused_quickly(
        "R₂ = 1, Theorem 20",
        combined(n.clone(), 1, side(), plus_big(full(), -4, &pairs, iv)),
    );
    // R₂ = M is prime, so a trial division up to B₂ would run to B₂.
    let half = || two(32_640);
    for b in [u32::MAX, CAP + 1] {
        let bound = Some((b, (4, 5)));
        refused_quickly("B₂ out of range, Corollary 10", mor(&n_m, half(), bound));
        refused_quickly("B₂ out of range, Theorem 19", cub(&n_m, 1, half(), bound));
        refused_quickly("B₂ out of range, Theorem 20", com(&n_m, 1, side(), half(), bound));
        refused_quickly(
            "B₁ out of range, Theorem 20",
            com(&n_m, 1, minus(&[(2, 1)], &[3], Some((b, 2))), half(), iv),
        );
    }
    refused_quickly("m = 0", cub(&n_m, 0, half(), None));
    refused_quickly("m = 2^32 − 1", cub(&n_m, u32::MAX, half(), None));
    refused_quickly("m = 2^32 − 1, Theorem 20", com(&n_m, u32::MAX, side(), half(), iv));
    // (D/N) = +1 (D = 4) and (D/N) = 0 (D = −3, as 3 | N), another D in (III), Q = 0, and 3 | Q with 3 | N.
    refused_quickly(
        "(D/N) = +1",
        morrison(n.clone(), plus_big(two(32_766), 4, &[(4, 3)], None)),
    );
    refused_quickly(
        "(D/N) = 0",
        morrison(n_m.clone(), plus_big(half(), -3, &[(1, 1)], None)),
    );
    refused_quickly(
        "P² − 4Q ≠ D",
        morrison(n.clone(), plus_big(two(32_766), 5, &[(1, 1)], None)),
    );
    refused_quickly("Q = 0", morrison(n.clone(), plus_big(two(32_766), 4, &[(2, 0)], None)));
    refused_quickly(
        "(N, Q) = 3",
        morrison(n_m.clone(), plus_big(half(), -11, &[(1, 3)], None)),
    );
    // P of 2^24 bits and Q to match its square's size: refused before P is squared.
    let mut huge = plus_big(two(32_766), -4, &pairs[..1], None);
    huge.pairs[0] = (BigInt::ONE.shl(1 << 24), BigInt::ONE.shl((1 << 25) - 2));
    refused_quickly("P of 2^24 bits", morrison(n.clone(), huge));
    // A cited prime q of 991 bits with exponent 32767 < bits(N + 1): q^32767 would have 32 million bits.
    let q = &(&big(1185) * &shl(1, 980)) + &one;
    let q_step = Node::Pocklington {
        p: q.clone(),
        minus: minus(&[(2, 980)], &[13], None),
    };
    assert!(check(&alone(q_step.clone())));
    let target = mor(&(&shl(1, 32_767) - &one), vec![(big(2), 1), (q, 32_767)], None);
    let mut nodes = vec![q_step];
    nodes.extend(target.nodes);
    refused_quickly("q^e far above N", Certificate { nodes });
    // Every prime below 2^16, each to the largest exponent the bound allows: the product passes N + 1 at the second
    // factor, and continued it would reach hundreds of millions of bits.
    let primes: Vec<(BigInt, u32)> = (2..i64::from(CAP))
        .map(big)
        .filter(trial_prime)
        .map(|q| {
            let e = 32_768 / (q.bit_len() - 1);
            (q, u32::try_from(e).expect("e"))
        })
        .collect();
    let count = primes.len();
    refused_quickly(
        "F₂ far past N + 1",
        morrison(n.clone(), plus_big(primes, -4, &vec![(4, 5); count], None)),
    );
}
