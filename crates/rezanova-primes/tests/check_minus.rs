// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The checker's N − 1 steps, `pocklington` and `bls-cube` (PRIMES2 Task 7): Brillhart, Lehmer and Selfridge,
//! *Math. Comp.* 29 (1975), Theorem 4 with Corollary 1 or 3, and Theorems 5 and 7.
//!
//! - `minus_accepts_*`: steps of known primes are accepted: `special.tsv`'s k·2^n + 1 primes, with each form built by
//!   hand, five of PARI's N − 1 certificates translated by hand, and the edges of every range.
//! - `minus_forgeries_*`: each forgery breaks one condition and keeps every other. [`failing`], this file's own
//!   statement of every condition, confirms which one, and the forgery is a composite (its factors are asserted) or,
//!   where no composite can break that condition alone, an invalid step on a prime.
//! - `hostile_steps`: Review Focus 3's certificates are refused before any power is formed, at the size limit.

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use rezanova_bigint::BigInt;
use rezanova_primes::cert::{Bound1, Certificate, NMinus1, Node};
use rezanova_primes::check;

const SPECIAL: &str = include_str!("data/big/special.tsv");
const PARI_N1: &str = include_str!("data/big/pari-n1.txt");

/// The largest B₁ and m the checker takes, and the bound below which factors are proved by trial division.
const CAP: u32 = 1 << 16;

fn big(x: i64) -> BigInt {
    BigInt::from(x)
}

/// A step's theorem: `pocklington` (Corollary 1, or 3 with a bound) or `bls-cube` with its m (Theorem 5, or 7).
#[derive(Clone, Copy)]
enum Form {
    Pock,
    Cube(u32),
}

fn step(
    n: BigInt,
    form: Form,
    factors: Vec<(BigInt, u32)>,
    witnesses: Vec<BigInt>,
    bound: Option<(u32, BigInt)>,
) -> Node {
    let minus = NMinus1 {
        factors,
        witnesses,
        bound: bound.map(|(b, r_witness)| Bound1 { b, r_witness }),
    };
    match form {
        Form::Pock => Node::Pocklington { p: n, minus },
        Form::Cube(m) => Node::BlsCube { p: n, minus, m },
    }
}

/// A certificate of one step on small numbers.
fn small(n: i64, form: Form, factors: &[(i64, u32)], witnesses: &[i64], bound: Option<(u32, i64)>) -> Certificate {
    let factors = factors.iter().map(|&(q, e)| (big(q), e)).collect();
    let witnesses = witnesses.iter().map(|&a| big(a)).collect();
    Certificate {
        nodes: vec![step(big(n), form, factors, witnesses, bound.map(|(b, a)| (b, big(a))))],
    }
}

/// Whether q is a prime below 2^16, by trial division.
fn trial_prime(q: &BigInt) -> bool {
    q.to_u64()
        .filter(|&q| (2..u64::from(CAP)).contains(&q))
        .is_some_and(|q| (2..).take_while(|d| d * d <= q).all(|d| q % d != 0))
}

/// This file's own statement of every condition of the certificate's last node, an N − 1 step, independent of the
/// checker: the names of those that fail. Where a condition's quantities do not exist (no R₁ when F₁ ∤ N − 1), it
/// takes the floor quotient, as a checker without the failed condition would.
fn failing(c: &Certificate) -> Vec<&'static str> {
    broken(c, true)
}

/// As [`failing`], leaving out the conditions that need modular powers ((I) and (II)) unless `powers`.
fn broken(c: &Certificate, powers: bool) -> Vec<&'static str> {
    let (last, before) = c.nodes.split_last().expect("a node");
    let earlier: Vec<&BigInt> = before.iter().map(Node::prime).collect();
    let (n, minus, m) = match last {
        Node::Pocklington { p, minus } => (p, minus, None),
        Node::BlsCube { p, minus, m } => (p, minus, Some(*m)),
        _ => panic!("not an N − 1 step"),
    };
    let NMinus1 {
        factors,
        witnesses,
        bound,
    } = minus;
    let bound = bound.as_ref().map(|Bound1 { b, r_witness }| (*b, r_witness));
    let (one, two, leaf) = (BigInt::ONE, big(2), BigInt::from(CAP));
    let bits = n.bit_len();
    let n1 = n - &one;
    // Whether N is a psp base a and (a^((N−1)/d) − 1, N) = 1, apart.
    let psp = |a: &BigInt| a.mod_pow(&n1, n).is_some_and(|x| x.is_one());
    let coprime = |a: &BigInt, d: &BigInt| {
        let power = (!d.is_zero()).then(|| a.mod_pow(&(&n1 / d), n)).flatten();
        power.is_some_and(|x| (&x - &one).gcd(n).is_one())
    };
    let mut bad = Vec::new();
    let mut need = |name: &'static str, holds: bool| {
        if !holds {
            bad.push(name);
        }
    };
    need("N odd, N > 1", n.is_odd() && *n > one);
    need("N bits", bits <= 32_768);
    let ascending = factors.windows(2).all(|w| w[0].0 < w[1].0);
    let canonical = !factors.is_empty() && ascending && factors.iter().all(|&(_, e)| e >= 1);
    need("canonical factors", canonical && witnesses.len() == factors.len());
    let small_power = |(q, e): &(BigInt, u32)| u64::from(*e) < bits && (q.bit_len() - 1) * u64::from(*e) < bits;
    need("exponent bound", factors.iter().all(|f| f.0 < two || small_power(f)));
    let proved = |q: &BigInt| {
        if *q < leaf {
            trial_prime(q)
        } else {
            earlier.contains(&q)
        }
    };
    need("factor primes", factors.iter().all(|(q, _)| proved(q)));
    let f1 = factors.iter().fold(one.clone(), |f, (q, e)| &f * &q.pow(u64::from(*e)));
    need("F1 even", f1.is_even());
    need("F1 R1 = N-1", n1.div_exact(&f1).is_some());
    let r1 = if f1.is_zero() { BigInt::ZERO } else { &n1 / &f1 };
    need("(F1,R1)=1", f1.gcd(&r1).is_one());
    let corollary_1 = m.is_none() && bound.is_none();
    need("R1 > 1", if corollary_1 { r1 >= one } else { r1 > one });
    let mut all_witnesses = witnesses.iter().chain(bound.map(|(_, a)| a));
    need("witness range", all_witnesses.all(|a| *a >= two && *a < n1));
    if powers {
        need("(I) psp", witnesses.iter().take(factors.len()).all(psp));
        let condition_1 = |((q, _), a): (&(BigInt, u32), &BigInt)| n1.div_exact(q).is_some() && coprime(a, q);
        need("(I) gcd", factors.iter().zip(witnesses).all(condition_1));
    }
    if let Some((b, a_r)) = bound {
        if powers {
            need("(II) psp", psp(a_r));
            need("(II) gcd", coprime(a_r, &r1));
        }
        need("B1 range", (2..=CAP).contains(&b));
        need(
            "R1 trial",
            (2..b.min(CAP + 1)).all(|d| r1.rem_euclid_u64(u64::from(d)) != Some(0)),
        );
    }
    match (m, bound) {
        (None, None) => need("Cor 1", f1.square() > *n),
        (None, Some((b, _))) => need("Cor 3", (&BigInt::from(b) * &f1).square() > *n),
        (Some(m), _) => {
            if bound.is_some() {
                need("m range", m == 1);
            } else {
                need("m range", (1..=CAP).contains(&m));
                let divides = |l: u32| n.div_exact(&(&(&BigInt::from(l) * &f1) + &one)).is_some();
                need("lambda", !(1..m.min(CAP + 1)).any(divides));
            }
            let two_f1 = f1.shl(1);
            let (s, r) = r1
                .checked_div_rem_euclid(&two_f1)
                .unwrap_or((BigInt::ZERO, BigInt::ZERO));
            need("r range", r >= one && r < two_f1 && !s.is_negative());
            let k = BigInt::from(bound.map_or(m, |(b, _)| b));
            let right = &(&(&f1.square().shl(1) + &(&(&r - &k) * &f1)) + &one) * &(&(&k * &f1) + &one);
            need(if bound.is_none() { "(4)" } else { "(10)" }, *n < right);
            let t = &r.square() - &s.shl(3);
            need("square", s.is_zero() || t.isqrt().is_none_or(|x| x.square() != t));
        }
    }
    bad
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

/// One of `special.tsv`'s k·2^n + 1 rows: its line, F₁'s factors (q, e, witness), how many of them from the first
/// make the partial F₁, and B₁ with R₁'s witness for (II) on the partial F₁. Where the count is 1, k is factored: the
/// factors are all of N − 1, and the partial F₁ = 2^n > √N meets Corollaries 1 and 3. Lines 10 and 11, with large k,
/// list PARI's F₁, which is below √N: only Theorems 5 and 7 hold.
type Special = (usize, &'static [(u64, u32, u64)], usize, (u32, u64));

const SPECIALS: [Special; 11] = [
    (1, &[(2, 320, 3), (7, 1, 5)], 1, (7, 5)),
    (2, &[(2, 316, 3), (5, 1, 2), (89, 1, 2)], 1, (5, 2)),
    (3, &[(2, 300, 3), (100_003, 1, 2)], 1, (CAP, 2)),
    (4, &[(2, 980, 13), (3, 1, 2), (5, 1, 3), (79, 1, 2)], 1, (3, 2)),
    (5, &[(2, 970, 3), (5, 2, 2), (7, 2, 2)], 1, (5, 2)),
    (
        6,
        &[(2, 950, 7), (3, 1, 2), (5, 1, 3), (11, 2, 2), (19, 1, 2), (29, 1, 2)],
        1,
        (3, 2),
    ),
    (7, &[(2, 3310, 7), (3, 2, 2), (5, 1, 2), (23, 1, 2)], 1, (3, 2)),
    (
        8,
        &[(2, 3300, 5), (3, 1, 3), (7, 1, 5), (11, 1, 2), (31, 1, 2)],
        1,
        (3, 2),
    ),
    (9, &[(2, 3290, 3), (106_957, 1, 2)], 1, (CAP, 2)),
    (10, &[(2, 133, 5), (3, 1, 2), (73, 1, 2)], 3, (CAP, 2)),
    (
        11,
        &[(2, 399, 3), (5, 2, 3), (59, 1, 2), (983, 1, 2), (10_957, 1, 2)],
        5,
        (CAP, 2),
    ),
];

/// A Pratt step on small numbers: (p, witness, p − 1's factors).
type Leaf = (u64, u64, &'static [(u64, u32)]);

/// Pratt steps for the factors of k above 2^16.
const PRATT: [Leaf; 2] = [
    (100_003, 2, &[(2, 1), (3, 1), (7, 1), (2381, 1)]),
    (106_957, 5, &[(2, 2), (3, 2), (2971, 1)]),
];

/// Every step of one `special.tsv` row, each with whether it must be accepted.
fn special_steps(&(line, row, part, (b1, a_r)): &Special) -> Vec<(Certificate, bool)> {
    let text = SPECIAL.lines().nth(line - 1).expect("row");
    let [n, form, _] = text.split('\t').collect::<Vec<_>>()[..] else {
        panic!("{text}")
    };
    let n: BigInt = n.parse().expect("n");
    let (k, rest) = form.split_once("*2^").expect("k·2^n + 1");
    let exponent: u32 = rest.strip_suffix("+1").expect("+1").parse().expect("n");
    let k: BigInt = k.parse().expect("k");
    assert_eq!(n, &(&k * &BigInt::ONE.shl(exponent.into())) + &BigInt::ONE);
    assert_eq!(row[0], (2, exponent, row[0].2));
    let factors = |count: usize| row[..count].iter().map(|&(q, e, _)| (BigInt::from(q), e)).collect();
    let witnesses = |count: usize| row[..count].iter().map(|&(_, _, a)| BigInt::from(a)).collect();
    let on = |count, form, bound| step(n.clone(), form, factors(count), witnesses(count), bound);
    let bound = || Some((b1, BigInt::from(a_r)));
    let alone = |node| Certificate { nodes: vec![node] };
    let k_factored = part < row.len();
    let mut steps = vec![
        (alone(on(part, Form::Pock, None)), k_factored),
        (alone(on(part, Form::Pock, bound())), k_factored),
        (alone(on(part, Form::Cube(1), None)), true),
        (alone(on(part, Form::Cube(1), bound())), true),
    ];
    if k_factored {
        let product = row
            .iter()
            .fold(BigInt::ONE, |f, &(q, e, _)| &f * &BigInt::from(q).pow(e.into()));
        assert_eq!(n, &product + &BigInt::ONE);
        let leaves = PRATT.iter().filter(|(p, _, _)| row.iter().any(|f| f.0 == *p));
        let mut nodes: Vec<Node> = leaves
            .map(|&(p, a, pf)| Node::Pratt {
                p: BigInt::from(p),
                a: BigInt::from(a),
                factors: pf.iter().map(|&(q, e)| (BigInt::from(q), e)).collect(),
            })
            .collect();
        nodes.push(on(row.len(), Form::Pock, None));
        steps.push((Certificate { nodes }, true));
    }
    steps
}

fn special_rows(rows: impl Iterator<Item = usize>) {
    for row in rows.map(|i| &SPECIALS[i]) {
        for (certificate, valid) in special_steps(row) {
            assert_eq!(check(&certificate), valid, "line {}: {}", row.0, certificate.to_text());
        }
    }
}

#[test]
fn minus_accepts_special() {
    // Lines 1–6 and the two large k, up to 1,000 bits; Corollaries 1 and 3 do not reach lines 10 and 11.
    special_rows([0, 1, 2, 3, 4, 5, 9, 10].into_iter());
}

#[test]
#[ignore = "3,300 bits: run by the optimized CI step"]
fn minus_accepts_special_3300_bits() {
    special_rows(6..9);
}

/// Five of `pari-n1.txt`'s certificates, translated by hand: (line, our certificate). PARI's bare primes from 2^16 up
/// get Pratt steps, its nested certificates `[q, a, [q, [...]]]` get N − 1 steps of their own, and each step takes
/// Corollary 1 when F₁² > N, else Theorem 5 with m = 1; the witnesses are the smallest that work.
const PARI_TRANSLATED: [(usize, &str); 5] = [
    (
        1,
        "rezanova-primes certificate v2
pratt 21165409 13 2^5 3^3 11^1 17^1 131^1
pocklington 18895744350916522613 f 2^2 61^1 21165409^1 w 2 2 2",
    ),
    (
        7,
        "rezanova-primes certificate v2
pratt 83311 12 2^1 3^1 5^1 2777^1
bls-cube 944700838532358538711 m 1 f 2^1 3^1 5^1 1597^1 83311^1 w 3 2 2 2 2
pocklington 173693412255795048455176802939 f 2^1 19^1 23^1 211^1 997^1 944700838532358538711^1 w 2 3 3 2 2 2",
    ),
    (
        22,
        "rezanova-primes certificate v2
pratt 178643 2 2^1 179^1 499^1
pratt 3936727 5 2^1 3^2 23^1 37^1 257^1
pratt 34722421 2 2^2 3^1 5^1 53^1 61^1 179^1
pratt 1839553792561 19 2^4 3^2 5^1 11^1 59^1 3936727^1
bls-cube 80415783880930206664847923314095130442200424038945927616129957372100423157480997 m 1 \
f 2^2 3^5 7^1 178643^1 34722421^1 1839553792561^1 w 2 5 7 2 2 2",
    ),
    (
        23,
        "rezanova-primes certificate v2
pratt 95233 5 2^10 3^1 31^1
pratt 9416809 7 2^3 3^2 31^1 4219^1
pratt 37667237 2 2^2 9416809^1
pratt 44744113 5 2^4 3^2 7^1 44389^1
pratt 62045441 3 2^8 5^1 48473^1
pratt 27462340211 2 2^1 5^1 28837^1 95233^1
pratt 7232706889999 13 2^1 3^1 29^1 929^1 44744113^1
pocklington 108146402727747948631 f 2^1 3^2 5^1 11^1 127^1 31321^1 27462340211^1 w 3 5 3 2 2 2 2
pocklington 60849208772159324851268379024136364092386656257057427324279 \
f 2^1 13^1 83^1 37667237^1 62045441^1 7232706889999^1 w 11 2 2 2 2 2
pocklington 52644984300310044905378074021128967577643528573254921027585155566115275768896393 \
f 2^3 108146402727747948631^1 60849208772159324851268379024136364092386656257057427324279^1 w 3 2 2",
    ),
    (
        31,
        "rezanova-primes certificate v2
pocklington 2353913150770005286438421033702874906038383291674012942337 f 2^189 3^1 w 5 2",
    ),
];

/// PARI's line `[N, [p1, …]]`: N and the primes of its top level, bare or the first entry of a nested `[q, a, …]`.
fn pari_top(line: &str) -> (BigInt, Vec<BigInt>) {
    let inner = line
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix("]]"))
        .expect("[N, [...]]");
    let (n, list) = inner.split_once(", [").expect("N, [");
    let (mut depth, mut start, mut primes) = (0, 0, Vec::new());
    // One pass over the characters of the list, splitting at commas outside nested brackets.
    for (i, ch) in list.char_indices().chain([(list.len(), ',')]) {
        match ch {
            '[' => depth += 1,
            ']' => depth -= 1,
            ',' if depth == 0 => {
                let entry = list[start..i].trim().trim_start_matches('[');
                primes.push(entry.split(',').next().expect("q").trim().parse().expect("q"));
                start = i + 1;
            }
            _ => {}
        }
    }
    (n.parse().expect("N"), primes)
}

#[test]
fn minus_accepts_pari() {
    for (line, text) in PARI_TRANSLATED {
        let certificate = Certificate::from_text(text).expect("canonical text");
        assert!(check(&certificate), "line {line}");
        let (n, primes) = pari_top(PARI_N1.lines().nth(line - 1).expect("line"));
        let last = certificate.nodes.last().expect("a node");
        assert_eq!(last.prime(), &n);
        let (Node::Pocklington { minus, .. } | Node::BlsCube { minus, .. }) = last else {
            panic!("line {line}")
        };
        let ours: Vec<&BigInt> = minus.factors.iter().map(|(q, _)| q).collect();
        assert!(primes.iter().all(|q| ours.contains(&q)), "line {line}");
    }
}

#[test]
fn minus_accepts_edges() {
    // Witnesses at both ends of 2 ≤ a ≤ N − 2: 21 = N − 2 is a quadratic non-residue of 23.
    accepted(&small(23, Form::Pock, &[(2, 1), (11, 1)], &[21, 2], None));
    accepted(&small(23, Form::Pock, &[(2, 1), (11, 1)], &[5, 2], None));
    // B₁ = 2, the smallest, and B₁ = 2^16, the largest, with R₁ = 65633 prime.
    accepted(&small(61, Form::Pock, &[(2, 2), (3, 1)], &[2, 2], Some((2, 2))));
    accepted(&small(61, Form::Cube(1), &[(2, 2), (3, 1)], &[2, 2], Some((2, 2))));
    accepted(&small(131_267, Form::Pock, &[(2, 1)], &[2], Some((CAP, 2))));
    // m = 2^16, the largest; R₁ = 65559 ≥ m keeps N itself out of the λ test.
    accepted(&small(8_592_949_249, Form::Cube(CAP), &[(2, 17)], &[7], None));
    // r² − 8s = 1 − 8 = −7 < 0 is not a square, so 11 is prime by Theorem 5 (R₁ = 5 = 2·2·1 + 1).
    accepted(&small(11, Form::Cube(1), &[(2, 1)], &[2], None));
    // A step may prove a prime below 2^16 (R₁ = 1 here).
    accepted(&small(7, Form::Pock, &[(2, 1), (3, 1)], &[3, 2], None));
}

#[test]
fn minus_forgeries_composite_small_factors() {
    // A composite below 2^16 posing as a prime factor: Theorem 4 then gives only one of its primes per n | N.
    composite(230_011, 67, 3433);
    refused(
        &small(230_011, Form::Pock, &[(2, 1), (561, 1)], &[34, 34], None),
        &["factor primes"],
    );
    refused(
        &small(230_011, Form::Cube(1), &[(2, 1), (561, 1)], &[34, 34], None),
        &["factor primes"],
    );
    composite(987_871, 131, 7541);
    refused(
        &small(987_871, Form::Pock, &[(2, 1), (1105, 1)], &[318, 69], None),
        &["factor primes"],
    );
    composite(12_713_791, 307, 41_413);
    refused(
        &small(12_713_791, Form::Pock, &[(2, 1), (65_535, 1)], &[204, 204], None),
        &["factor primes"],
    );
}

#[test]
fn minus_forgeries_unproved_factors() {
    // 65553 = 3·21851 ≥ 2^16 is cited with no step to prove it.
    composite(1_442_167, 331, 4357);
    composite(65_553, 3, 21_851);
    refused(
        &small(1_442_167, Form::Pock, &[(2, 1), (65_553, 1)], &[1486, 757], None),
        &["factor primes"],
    );
    // A forward reference: the factor's step comes after the step that cites it; in order, the pair is accepted.
    let pari = Certificate::from_text(PARI_TRANSLATED[0].1).expect("canonical text");
    accepted(&pari);
    let forward = Certificate {
        nodes: pari.nodes.iter().rev().cloned().collect(),
    };
    assert!(!check(&forward));
    let alone = Certificate {
        nodes: pari.nodes[1..].to_vec(),
    };
    refused(&alone, &["factor primes"]);
    // A self reference: N among its own factors. No earlier step proves it, and as N ∤ N − 1, F₁ is past N − 1 (the
    // floor quotient R₁ is 0) and (I) for N has no exponent: a self reference cannot keep the other conditions.
    let Node::Pocklington { p, minus } = &pari.nodes[1] else {
        panic!()
    };
    let mut factors = minus.factors.clone();
    factors.push((p.clone(), 1));
    let mut witnesses = minus.witnesses.clone();
    witnesses.push(big(2));
    let mut nodes = vec![pari.nodes[0].clone()];
    nodes.push(step(p.clone(), Form::Pock, factors, witnesses, None));
    let broken = ["factor primes", "F1 R1 = N-1", "(F1,R1)=1", "R1 > 1", "(I) gcd"];
    refused(&Certificate { nodes }, &broken);
}

#[test]
fn minus_forgeries_factor_list() {
    // A factor without a witness: only 2's is given, and 85 = 5·17 fails (I) for 3. Checked, F₁ = 12 > √85.
    composite(85, 5, 17);
    refused(
        &small(85, Form::Pock, &[(2, 2), (3, 1)], &[13], None),
        &["canonical factors"],
    );
    composite(91, 7, 13);
    refused(
        &small(91, Form::Pock, &[(2, 1), (5, 1)], &[10], Some((2, 3))),
        &["canonical factors"],
    );
    // Non-canonical lists on primes: an extra witness, an exponent of 0, a duplicate or split prime, unsorted, empty.
    refused(
        &small(61, Form::Pock, &[(2, 2), (3, 1)], &[2, 2, 2], None),
        &["canonical factors"],
    );
    refused(
        &small(61, Form::Pock, &[(2, 2), (3, 1), (5, 0)], &[2, 2, 2], None),
        &["canonical factors"],
    );
    accepted(&small(37, Form::Pock, &[(2, 2), (3, 2)], &[2, 2], None));
    refused(
        &small(37, Form::Pock, &[(2, 2), (3, 1), (3, 1)], &[2, 2, 2], None),
        &["canonical factors"],
    );
    refused(
        &small(37, Form::Pock, &[(2, 1), (2, 1), (3, 2)], &[2, 2, 2], None),
        &["canonical factors"],
    );
    refused(
        &small(61, Form::Pock, &[(3, 1), (2, 2)], &[2, 2], None),
        &["canonical factors"],
    );
    refused(
        &small(61, Form::Pock, &[], &[], None),
        &["canonical factors", "F1 even", "Cor 1"],
    );
}

#[test]
#[ignore = "34,352 bits: refused at once, but one power of that size without the size limit"]
fn minus_forgeries_size_limit() {
    // N = 3·2^34350 + 1 (34,352 bits) is prime, by Proth's theorem with 5^((N−1)/2) ≡ −1, checked outside the tests
    // (PARI's `ispseudoprime` agrees). 5 is a non-residue, as N ≡ 3 (mod 5) and 5 ≡ 1 (mod 4), so (I) holds with
    // F₁ = 2^34350 > √N and R₁ = 3: a valid Corollary 1 step on a prime past the size limit. Its other conditions are
    // asserted without the powers, which the checker would form only without the limit.
    let n = &big(3).shl(34_350) + &BigInt::ONE;
    assert_eq!((n.bit_len(), n.rem_euclid_u64(5)), (34_352, Some(3)));
    let c = Certificate {
        nodes: vec![step(n, Form::Pock, vec![(big(2), 34_350)], vec![big(5)], None)],
    };
    assert_eq!(broken(&c, false), ["N bits"]);
    assert!(!check(&c));
}

#[test]
fn minus_forgeries_n() {
    // N even: no even F₁ divides the odd N − 1, so F₁ is odd too (N odd is implied by the other conditions).
    refused(
        &small(22, Form::Pock, &[(3, 1), (7, 1)], &[2, 2], None),
        &["N odd, N > 1", "F1 even", "(I) psp"],
    );
    for n in [1, 0, -7] {
        assert!(!check(&small(n, Form::Pock, &[(2, 1)], &[2], None)), "{n}");
    }
}

#[test]
fn minus_forgeries_f1_even() {
    // F₁ = 3^4 odd, R₁ = 2 (163 = 2·81 + 1 is prime). No composite breaks this alone: the gcds of (I) make every
    // prime n | N ≡ 1 (mod F₁), so c and d of N = (cF₁ + 1)(dF₁ + 1) are even and the proofs go through.
    refused(&small(163, Form::Pock, &[(3, 4)], &[2], None), &["F1 even"]);
    refused(&small(163, Form::Cube(1), &[(3, 4)], &[2], None), &["F1 even"]);
}

#[test]
fn minus_forgeries_product() {
    // 2^4 does not divide 84 = 85 − 1; with R₁ = ⌊84/16⌋ = 5, Corollary 1 would see F₁ = 16 > √85.
    refused(&small(85, Form::Pock, &[(2, 4)], &[13], None), &["F1 R1 = N-1"]);
    refused(&small(85, Form::Cube(1), &[(2, 4)], &[13], None), &["F1 R1 = N-1"]);
}

#[test]
fn minus_forgeries_coprime() {
    // R₁ = 2 shares 2 with F₁ = 6 (13 − 1 = 12), and R₁ = 3 shares 3 with F₁ = 6 (19 − 1 = 18). As for F₁ even,
    // no composite breaks this alone (Theorem 4's proof gives p^v | n − 1, v the full power of p in N − 1), so these
    // are primes.
    refused(&small(13, Form::Pock, &[(2, 1), (3, 1)], &[2, 2], None), &["(F1,R1)=1"]);
    refused(
        &small(13, Form::Cube(1), &[(2, 1), (3, 1)], &[2, 2], None),
        &["(F1,R1)=1"],
    );
    refused(&small(19, Form::Pock, &[(2, 1), (3, 1)], &[2, 2], None), &["(F1,R1)=1"]);
}

#[test]
fn minus_forgeries_r1() {
    // R₁ = 1 (23 − 1 = 2·11): allowed in Corollary 1 only. Under Corollary 3 and Theorem 7, (II) fails as well, since
    // a^(N−1) − 1 ≡ 0.
    accepted(&small(23, Form::Pock, &[(2, 1), (11, 1)], &[5, 2], None));
    refused(
        &small(23, Form::Cube(1), &[(2, 1), (11, 1)], &[5, 2], None),
        &["R1 > 1"],
    );
    refused(
        &small(23, Form::Pock, &[(2, 1), (11, 1)], &[5, 2], Some((2, 5))),
        &["R1 > 1", "(II) gcd"],
    );
    refused(
        &small(23, Form::Cube(1), &[(2, 1), (11, 1)], &[5, 2], Some((2, 5))),
        &["R1 > 1", "(II) gcd"],
    );
}

#[test]
fn minus_forgeries_witness_range() {
    // 23 − 1 = 2·11; 5 is the witness for 2. N − 1 = 22, 5 + 23, −1 and 5 − 23 meet (I) and break only the range.
    let n = 23;
    for a in [n - 1, 5 + n, -1, 5 - n] {
        refused(
            &small(n, Form::Pock, &[(2, 1), (11, 1)], &[a, 2], None),
            &["witness range"],
        );
    }
    refused(
        &small(n, Form::Pock, &[(2, 1), (11, 1)], &[0, 2], None),
        &["witness range", "(I) psp"],
    );
    refused(
        &small(n, Form::Pock, &[(2, 1), (11, 1)], &[1, 2], None),
        &["witness range", "(I) gcd"],
    );
    refused(
        &small(n, Form::Pock, &[(2, 1), (11, 1)], &[n, 2], None),
        &["witness range", "(I) psp"],
    );
    refused(
        &small(n, Form::Pock, &[(2, 1), (11, 1)], &[n + 1, 2], None),
        &["witness range", "(I) gcd"],
    );
    // R₁'s witness: 2 + 61 for 2.
    refused(
        &small(61, Form::Pock, &[(2, 2), (3, 1)], &[2, 2], Some((5, 63))),
        &["witness range"],
    );
}

#[test]
fn minus_forgeries_condition_1() {
    composite(9, 3, 3);
    refused(&small(9, Form::Pock, &[(2, 3)], &[3], None), &["(I) psp"]);
    composite(21, 3, 7);
    refused(&small(21, Form::Cube(1), &[(2, 2)], &[3], None), &["(I) psp"]);
    composite(25, 5, 5);
    refused(&small(25, Form::Pock, &[(2, 3)], &[7], None), &["(I) gcd"]);
    refused(&small(21, Form::Cube(1), &[(2, 2)], &[8], None), &["(I) gcd"]);
    composite(49, 7, 7);
    refused(&small(49, Form::Pock, &[(2, 4)], &[18], Some((2, 18))), &["(I) gcd"]);
    refused(&small(49, Form::Cube(1), &[(2, 4)], &[18], Some((2, 18))), &["(I) gcd"]);
    // Why (I) takes a gcd and not a^((N−1)/pᵢ) ≢ 1 (mod N): the Carmichael numbers 561 = 3·11·17 (F₁ = 2^4·5 > √561)
    // and 2821 = 7·13·31 meet the weaker test with every witness, and each power shares a factor with N.
    composite(561, 3, 187);
    composite(2821, 7, 403);
    for (n, d, a, x, g) in [
        (561, 280, 5, 67, 33),
        (561, 112, 2, 103, 51),
        (2821, 1410, 2, 1520, 217),
        (2821, 564, 2, 729, 91),
    ] {
        assert_eq!(big(a).mod_pow(&big(d), &big(n)), Some(big(x)));
        assert_eq!(big(x - 1).gcd(&big(n)), big(g));
    }
    refused(&small(561, Form::Pock, &[(2, 4), (5, 1)], &[5, 2], None), &["(I) gcd"]);
    refused(
        &small(561, Form::Cube(1), &[(2, 4), (5, 1)], &[5, 2], None),
        &["(I) gcd"],
    );
    refused(
        &small(2821, Form::Pock, &[(2, 2), (5, 1)], &[2, 2], Some((3, 3))),
        &["(I) gcd"],
    );
    refused(
        &small(2821, Form::Cube(1), &[(2, 2), (5, 1)], &[2, 2], Some((2, 3))),
        &["(I) gcd"],
    );
}

#[test]
fn minus_forgeries_condition_2() {
    composite(85, 5, 17);
    refused(&small(85, Form::Pock, &[(2, 2)], &[13], Some((3, 5))), &["(II) psp"]);
    refused(&small(85, Form::Pock, &[(2, 2)], &[13], Some((3, 4))), &["(II) gcd"]);
    composite(205, 5, 41);
    refused(
        &small(205, Form::Cube(1), &[(2, 2)], &[32], Some((2, 5))),
        &["(II) psp"],
    );
    refused(
        &small(205, Form::Cube(1), &[(2, 2)], &[32], Some((2, 9))),
        &["(II) gcd"],
    );
}

#[test]
fn minus_forgeries_corollaries() {
    composite(85, 5, 17);
    refused(&small(85, Form::Pock, &[(2, 2)], &[13], None), &["Cor 1"]);
    composite(91, 7, 13);
    refused(&small(91, Form::Pock, &[(2, 1)], &[10], Some((2, 3))), &["Cor 3"]);
    // F₁ is even and N odd, so F₁² = N and (B₁F₁)² = N never hold: the strict inequalities have no equality case.
}

#[test]
fn minus_forgeries_bound() {
    // 5 ≥ B₁ but 5 | R₁ = 45 (91 − 1 = 2·45) and 5 | R₁ = 2805 (5611 − 1 = 10·561).
    composite(91, 7, 13);
    refused(&small(91, Form::Pock, &[(2, 1)], &[10], Some((5, 3))), &["R1 trial"]);
    composite(5611, 31, 181);
    refused(
        &small(5611, Form::Cube(1), &[(2, 1), (5, 1)], &[46, 27], Some((4, 5))),
        &["R1 trial"],
    );
    // B₁ outside 2 ≤ B₁ ≤ 2^16, on primes: 0 and 1 (vacuous bounds), and 2^16 + 1 with R₁ = 65633 prime.
    refused(
        &small(61, Form::Pock, &[(2, 2), (3, 1)], &[2, 2], Some((1, 2))),
        &["B1 range"],
    );
    refused(
        &small(61, Form::Pock, &[(2, 2), (3, 1)], &[2, 2], Some((0, 2))),
        &["B1 range", "Cor 3"],
    );
    refused(
        &small(61, Form::Cube(1), &[(2, 2), (3, 1)], &[2, 2], Some((0, 2))),
        &["B1 range"],
    );
    refused(
        &small(131_267, Form::Pock, &[(2, 1)], &[2], Some((CAP + 1, 2))),
        &["B1 range"],
    );
}

#[test]
fn minus_forgeries_theorem_5() {
    // m = 0 and m = 2^16 + 1, on primes (the m = 2^16 step on the same N is accepted in `minus_accepts_edges`).
    refused(
        &small(61, Form::Cube(0), &[(2, 2), (3, 1)], &[2, 2], None),
        &["m range"],
    );
    refused(
        &small(8_592_949_249, Form::Cube(CAP + 1), &[(2, 17)], &[7], None),
        &["m range"],
    );
    // 205 = 5·41 with F₁ = 4: λF₁ + 1 = 5 divides N for λ = 1 < m = 2.
    composite(205, 5, 41);
    refused(&small(205, Form::Cube(2), &[(2, 2)], &[32], None), &["lambda"]);
    // At equality in (4): 205 = (1·4 + 1)(2·16 + (3 − 1)·4 + 1), and r² − 8s = 9 − 48 < 0 is not a square.
    refused(&small(205, Form::Cube(1), &[(2, 2)], &[32], None), &["(4)"]);
    // Past (4): 91 > (2 + 1)(8 + 0 + 1).
    composite(91, 7, 13);
    refused(&small(91, Form::Cube(1), &[(2, 1)], &[10], None), &["(4)"]);
    // The composite outcome: 85 − 1 = 4·21, r = 5, s = 2, r² − 8s = 9 = 3².
    composite(85, 5, 17);
    refused(&small(85, Form::Cube(1), &[(2, 2)], &[13], None), &["square"]);
    composite(221, 13, 17);
    refused(&small(221, Form::Cube(2), &[(2, 2)], &[21], None), &["square"]);
}

#[test]
fn minus_forgeries_theorem_7() {
    // m plays no part in Theorem 7: the canonical step has m = 1.
    refused(
        &small(61, Form::Cube(2), &[(2, 2), (3, 1)], &[2, 2], Some((5, 2))),
        &["m range"],
    );
    composite(91, 7, 13);
    refused(&small(91, Form::Cube(1), &[(2, 1)], &[10], Some((2, 3))), &["(10)"]);
    // At equality in (10): 5611 = (3·10 + 1)(2·100 + (1 − 3)·10 + 1).
    composite(5611, 31, 181);
    refused(
        &small(5611, Form::Cube(1), &[(2, 1), (5, 1)], &[46, 27], Some((3, 5))),
        &["(10)"],
    );
    composite(1891, 31, 61);
    refused(
        &small(1891, Form::Cube(1), &[(2, 1), (5, 1)], &[3, 3], Some((2, 5))),
        &["square"],
    );
}

/// Far above what a refusal takes on any machine, and far below one modular power at the size limit (seconds when
/// optimized, minutes when not).
const BOUND: Duration = Duration::from_secs(2);

#[track_caller]
fn refused_quickly(name: &str, certificate: Certificate) {
    let (send, receive) = mpsc::channel();
    // On its own thread, so that the bound holds even while a power is being formed.
    thread::spawn(move || send.send(check(&certificate)));
    assert_eq!(receive.recv_timeout(BOUND), Ok(false), "{name}");
}

#[test]
fn hostile_steps() {
    let shl = |x: i64, k: u64| big(x).shl(k);
    let one = BigInt::ONE;
    let alone = |node| Certificate { nodes: vec![node] };
    let w = |a: &[i64]| a.iter().map(|&a| big(a)).collect::<Vec<_>>();
    // N = 3·2^32766 + 1 (32,768 bits), and N = M·2^32640 + 1 with M = 2^127 − 1 prime (32,767 bits).
    let n = &shl(3, 32_766) + &one;
    let m127 = &shl(1, 127) - &one;
    let n_m = &(&m127 * &shl(1, 32_640)) + &one;
    let pock = |n: &BigInt, f: Vec<(BigInt, u32)>, a: &[i64], b| alone(step(n.clone(), Form::Pock, f, w(a), b));
    let cube = |n: &BigInt, m, f: Vec<(BigInt, u32)>, a: &[i64], b| alone(step(n.clone(), Form::Cube(m), f, w(a), b));
    refused_quickly("exponent 2^32 − 1", pock(&n, vec![(big(2), u32::MAX)], &[3], None));
    refused_quickly(
        "exponent 2^32 − 1, bls-cube",
        cube(&n, 1, vec![(big(2), u32::MAX)], &[3], None),
    );
    let above = &shl(1, 32_768) + &one;
    refused_quickly("N of 32,769 bits", pock(&above, vec![(big(2), 32_768)], &[3], None));
    let far_above = &shl(1, 100_000) + &one;
    refused_quickly(
        "N of 100,001 bits",
        pock(&far_above, vec![(big(2), 100_000)], &[3], None),
    );
    // F₁ = 3^20000 odd and above √N, R₁ = 2.
    let odd = &(&big(3).pow(20_000) * &big(2)) + &one;
    refused_quickly("F₁ odd", pock(&odd, vec![(big(3), 20_000)], &[2], None));
    refused_quickly(
        "(F₁, R₁) = 2",
        pock(&n, vec![(big(2), 32_765), (big(3), 1)], &[3, 2], None),
    );
    let complete = || vec![(big(2), 32_766), (big(3), 1)];
    refused_quickly("R₁ = 1, Theorem 5", cube(&n, 1, complete(), &[3, 2], None));
    refused_quickly("R₁ = 1, Corollary 3", pock(&n, complete(), &[3, 2], Some((2, big(5)))));
    refused_quickly("R₁ = 1, Theorem 7", cube(&n, 1, complete(), &[3, 2], Some((2, big(5)))));
    let half = || vec![(big(2), 32_640)];
    refused_quickly("B₁ = 2^32 − 1", pock(&n_m, half(), &[3], Some((u32::MAX, big(2)))));
    refused_quickly("B₁ = 2^16 + 1", pock(&n_m, half(), &[3], Some((CAP + 1, big(2)))));
    refused_quickly(
        "B₁ = 2^32 − 1, Theorem 7",
        cube(&n_m, 1, half(), &[3], Some((u32::MAX, big(2)))),
    );
    refused_quickly("m = 0", cube(&n_m, 0, half(), &[3], None));
    refused_quickly("m = 2^32 − 1", cube(&n_m, u32::MAX, half(), &[3], None));
    refused_quickly("witness 0", pock(&n_m, half(), &[0], None));
    refused_quickly(
        "witness N + 1",
        alone(step(n_m.clone(), Form::Pock, half(), vec![&n_m + &one], None)),
    );
    // A cited prime q of 991 bits with exponent 32767 < bits(N): q^32767 would have 32 million bits.
    let q = &(&big(1185) * &shl(1, 980)) + &one;
    let q_step = step(q.clone(), Form::Pock, vec![(big(2), 980)], w(&[13]), None);
    assert!(check(&alone(q_step.clone())));
    let target = step(
        &shl(1, 32_767) + &one,
        Form::Pock,
        vec![(big(2), 1), (q, 32_767)],
        w(&[3, 2]),
        None,
    );
    refused_quickly(
        "q^e far above N",
        Certificate {
            nodes: vec![q_step, target],
        },
    );
    // Every prime below 2^16, each to the largest exponent the bound allows: the product passes N − 1 at the second
    // factor, and continued it would reach hundreds of millions of bits.
    let primes: Vec<(BigInt, u32)> = (2..i64::from(CAP))
        .map(big)
        .filter(trial_prime)
        .map(|q| {
            let e = 32_767 / (q.bit_len() - 1);
            (q, u32::try_from(e).expect("e"))
        })
        .collect();
    let witnesses = vec![big(3); primes.len()];
    refused_quickly(
        "F₁ far past N − 1",
        alone(step(n.clone(), Form::Pock, primes, witnesses, None)),
    );
}
