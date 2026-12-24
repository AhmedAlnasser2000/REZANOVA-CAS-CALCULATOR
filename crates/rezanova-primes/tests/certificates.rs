// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Certificates, the checker and Pratt proofs (PRIMES1 §3, `cert.rs`, `check.rs` and `word/pratt.rs`): proofs of
//! the frozen primes in `tests/data/`, exact text round trips, hand-built forgeries, non-canonical certificates,
//! malformed text, and budgets that run out at every point.
//!
//! The known certificates below were worked out with PARI/GP 2.19.1 (`factor`, `znprimroot`) and are checked here
//! again with `rezanova-bigint` arithmetic written in this file, which shares nothing with the code under test.
//!
//! Every 10th frozen row is used, as in `word_factor.rs`: every prime a sampled row lists is proved, the factors of
//! its factorization included (about 8 s unoptimized for the rows above 64 bits, 1 s optimized).

use std::collections::BTreeSet;

use rezanova_bigint::BigInt;
use rezanova_primes::cert::{Certificate, Node};
use rezanova_primes::{
    Attempt, Budget, Counting, Effort, FactorStatus, Meter, Method, Primality, ProbableTest, Stop, Unmetered, check,
    factor_u64, is_prime_u128, prove_u64, prove_u128,
};

const U64_RANDOM: &str = include_str!("data/u64-random.tsv");
const U64_SMALL_RANDOM: &str = include_str!("data/u64-small-random.tsv");
const U64_BOUNDARY: &str = include_str!("data/u64-boundary.tsv");
const U64_SEMIPRIMES: &str = include_str!("data/u64-semiprimes.tsv");
const U96_SEMIPRIMES: &str = include_str!("data/u96-semiprimes.tsv");
const U128_RANDOM: &str = include_str!("data/u128-random.tsv");
const U128_BOUNDARY: &str = include_str!("data/u128-boundary.tsv");
const U128_SEMIPRIMES: &str = include_str!("data/u128-semiprimes.tsv");

const HEADER: &str = "rezanova-primes certificate v1";

/// 2^64 − 59, the largest prime below 2^64: p − 1 = 2²·11·137·547·Q41, and its smallest primitive root is 2.
const P64: u128 = (1 << 64) - 59;

/// Q41 − 1 = 2³·3·5·1427·2131·15331; its smallest primitive root is 13.
const Q41: u128 = 5_594_472_617_641;

/// 2^61 − 1: p − 1 = 2·3²·5²·7·11·13·31·41·61·151·331·1321, every factor a leaf; smallest primitive root 37.
const M61: u128 = (1 << 61) - 1;

const M61_FACTORS: [(u128, u32); 12] = [
    (2, 1),
    (3, 2),
    (5, 2),
    (7, 1),
    (11, 1),
    (13, 1),
    (31, 1),
    (41, 1),
    (61, 1),
    (151, 1),
    (331, 1),
    (1321, 1),
];

fn big(x: u128) -> BigInt {
    BigInt::from(x)
}

fn pratt(p: u128, a: u128, factors: &[(u128, u32)]) -> Node {
    Node::Pratt {
        p: big(p),
        a: big(a),
        factors: factors.iter().map(|&(q, e)| (big(q), e)).collect(),
    }
}

fn small(p: u128) -> Node {
    Node::Small { p: big(p) }
}

fn cert(nodes: Vec<Node>) -> Certificate {
    Certificate { nodes }
}

/// 65537 = 2^16 + 1, the smallest prime that needs a node; its smallest primitive root is 3.
fn f4() -> Node {
    pratt(65_537, 3, &[(2, 16)])
}

/// 917519 = 2·7·65537 + 1, smallest primitive root 7: it cites 65537's node.
fn n917519() -> Node {
    pratt(917_519, 7, &[(2, 1), (7, 1), (65_537, 1)])
}

fn q41() -> Node {
    pratt(Q41, 13, &[(2, 3), (3, 1), (5, 1), (1427, 1), (2131, 1), (15331, 1)])
}

fn p64() -> Node {
    pratt(P64, 2, &[(2, 2), (11, 1), (137, 1), (547, 1), (Q41, 1)])
}

/// 306802103 = 2·31·151·32771 + 1, smallest primitive root 5.
fn n306802103() -> Node {
    pratt(306_802_103, 5, &[(2, 1), (31, 1), (151, 1), (32_771, 1)])
}

/// The composite 65537·65539 = 2·7·306802103 + 1 as a prime with a = 2: it fails only Fermat's condition.
fn fermat_forgery() -> Node {
    pratt(65_537 * 65_539, 2, &[(2, 1), (7, 1), (306_802_103, 1)])
}

/// Lucas's conditions for one node, in arithmetic written here: the factors multiply to p − 1, a^(p−1) ≡ 1 and
/// a^((p−1)/q) ≢ 1 (mod p) for every q. Whether each q is prime is not checked.
fn lucas_conditions(p: &BigInt, a: &BigInt, factors: &[(BigInt, u32)]) -> bool {
    let p_minus_1 = p - &BigInt::ONE;
    let product = factors
        .iter()
        .fold(BigInt::ONE, |acc, (q, e)| &acc * &q.pow(u64::from(*e)));
    product == p_minus_1
        && a.mod_pow(&p_minus_1, p).unwrap().is_one()
        && factors.iter().all(|(q, _)| {
            let (quotient, rest) = p_minus_1.div_rem_trunc(q);
            rest.is_zero() && !a.mod_pow(&quotient, p).unwrap().is_one()
        })
}

/// A `pratt` node's p, a and factors.
type PrattFields<'a> = (&'a BigInt, &'a BigInt, &'a [(BigInt, u32)]);

/// The fields of a `pratt` node, for the tests; `Node` is non-exhaustive.
fn fields(node: &Node) -> Option<PrattFields<'_>> {
    match node {
        Node::Pratt { p, a, factors } => Some((p, a, factors)),
        _ => None,
    }
}

/// Checks that each node's witness is the smallest a ≥ 2: every b below it fails one of the conditions.
fn smallest_witnesses(c: &Certificate) {
    for (p, a, factors) in c.nodes.iter().filter_map(fields) {
        assert!(lucas_conditions(p, a, factors), "{p}");
        let a = a.to_u64().unwrap();
        for b in 2..a {
            assert!(
                !lucas_conditions(p, &BigInt::from(b), factors),
                "{p}: {b} is a smaller witness than {a}"
            );
        }
    }
}

/// Proves p with both functions when it fits a `u64` (answers and work must agree), and checks the certificate: it
/// names p, the checker accepts it, and each witness is the smallest.
fn proved(p: u128) -> Certificate {
    let mut wide = Counting::default();
    let answer = prove_u128(p, &mut wide);
    if let Ok(narrow_p) = u64::try_from(p) {
        let mut narrow = Counting::default();
        assert_eq!(prove_u64(narrow_p, &mut narrow), answer, "{p}");
        assert_eq!((narrow.work, narrow.words), (wide.work, wide.words), "{p}");
    }
    let Primality::Prime(c) = answer else {
        panic!("{p}: {answer:?}");
    };
    assert_eq!(c.prime(), Some(&big(p)), "{p}");
    assert!(check(&c), "{p}: {}", c.to_text());
    smallest_witnesses(&c);
    c
}

/// Every 10th row of a frozen `.tsv` file: n and the remaining columns.
fn sampled_rows(text: &str) -> impl Iterator<Item = (u128, Vec<&str>)> {
    text.lines().step_by(10).map(|line| {
        let mut cols = line.split('\t');
        let n = cols.next().unwrap().parse().unwrap();
        (n, cols.collect())
    })
}

/// The primes a sampled row lists: n when its isprime column is 1 and every factor of its factorization; both
/// primes of a semiprime row.
fn row_primes(text: &str, semiprimes: bool, rows: usize) -> BTreeSet<u128> {
    let mut primes = BTreeSet::new();
    for (n, cols) in sampled_rows(text).take(rows) {
        if semiprimes {
            primes.insert(cols[0].parse().unwrap());
            primes.insert(cols[1].parse().unwrap());
            continue;
        }
        if cols[0] == "1" {
            primes.insert(n);
        }
        for factor in cols[1].split('*') {
            let base = factor.split_once('^').map_or(factor, |(q, _)| q);
            primes.insert(base.parse().unwrap());
        }
    }
    primes
}

/// The primes of the 64-bit sets' sampled rows.
fn narrow_primes() -> BTreeSet<u128> {
    let mut primes = row_primes(U64_RANDOM, false, usize::MAX);
    primes.extend(row_primes(U64_SMALL_RANDOM, false, usize::MAX));
    primes.extend(row_primes(U64_BOUNDARY, false, usize::MAX));
    primes.extend(row_primes(U64_SEMIPRIMES, true, usize::MAX));
    primes
}

/// The primes of the first `rows` sampled rows of each set above 64 bits.
fn wide_primes(rows: usize) -> BTreeSet<u128> {
    let mut primes = row_primes(U96_SEMIPRIMES, true, rows);
    primes.extend(row_primes(U128_RANDOM, false, rows));
    primes.extend(row_primes(U128_BOUNDARY, false, rows));
    primes.extend(row_primes(U128_SEMIPRIMES, true, rows));
    primes
}

#[test]
fn proves_frozen_primes() {
    let primes = narrow_primes();
    assert!(primes.len() > 1000, "{}", primes.len());
    for p in primes {
        proved(p);
    }
}

#[test]
fn proves_frozen_primes_wide() {
    let primes = wide_primes(usize::MAX);
    assert!(primes.len() > 400, "{}", primes.len());
    for p in primes {
        proved(p);
    }
}

#[test]
fn round_trip() {
    // 200 proved primes: the 80 smallest and the 100 largest of the 64-bit sets' sampled rows, and the 20 largest of
    // the first two sampled rows of each set above 64 bits.
    let narrow: Vec<u128> = narrow_primes().into_iter().collect();
    let mut primes: Vec<u128> = narrow[..80].to_vec();
    primes.extend(&narrow[narrow.len() - 100..]);
    primes.extend(wide_primes(2).into_iter().rev().take(20));
    assert_eq!(primes.len(), 200);
    let mut pratt_nodes = 0;
    for p in primes {
        let c = proved(p);
        let text = c.to_text();
        assert_eq!(Certificate::from_text(&text), Some(c.clone()), "{text}");
        let lines: Vec<&str> = text.split('\n').collect();
        assert_eq!(lines[0], HEADER);
        assert_eq!(lines.len(), c.nodes.len() + 1);
        assert!(
            lines.iter().all(|line| !line.ends_with(' ') && !line.contains("  ")),
            "{text}"
        );
        pratt_nodes += c.nodes.iter().filter_map(fields).count();
    }
    assert!(pratt_nodes > 200, "{pratt_nodes}");
}

#[test]
fn known_certificates() {
    for c in [
        cert(vec![f4()]),
        cert(vec![f4(), n917519()]),
        cert(vec![q41(), p64()]),
        cert(vec![pratt(M61, 37, &M61_FACTORS)]),
        cert(vec![small(2)]),
        cert(vec![small(65_521)]),
    ] {
        assert!(check(&c), "{}", c.to_text());
        smallest_witnesses(&c);
        // The prover gives exactly these, smallest witnesses included.
        let p = c.prime().unwrap().to_u128().unwrap();
        assert_eq!(proved(p), c, "{p}");
    }
    assert_eq!(
        cert(vec![q41(), p64()]).to_text(),
        "rezanova-primes certificate v1\n\
         pratt 5594472617641 13 2^3 3^1 5^1 1427^1 2131^1 15331^1\n\
         pratt 18446744073709551557 2 2^2 11^1 137^1 547^1 5594472617641^1"
    );
    assert_eq!(
        cert(vec![small(3)]).to_text(),
        "rezanova-primes certificate v1\nsmall 3"
    );
}

#[test]
fn forgeries_rejected() {
    // The valid certificates the forgeries are made from.
    let leaves_131071 = [(2, 1), (3, 1), (5, 1), (17, 1), (257, 1)];
    for valid in [
        cert(vec![q41(), p64()]),
        cert(vec![f4(), n917519()]),
        cert(vec![pratt(131_071, 3, &leaves_131071)]),
    ] {
        assert!(check(&valid), "{}", valid.to_text());
    }
    let p64_factors = [(2, 2), (11, 1), (137, 1), (547, 1), (Q41, 1)];
    let forgeries = [
        // 1. A wrong factorization of p − 1.
        (
            "2^3 for 2^2",
            cert(vec![
                q41(),
                pratt(P64, 2, &[(2, 3), (11, 1), (137, 1), (547, 1), (Q41, 1)]),
            ]),
        ),
        // 2. A missing factor.
        (
            "137 missing",
            cert(vec![q41(), pratt(P64, 2, &[(2, 2), (11, 1), (547, 1), (Q41, 1)])]),
        ),
        // 3. Witnesses of too small an order: 4 = 2² is a square, so 4^((p−1)/2) ≡ 1; 2 has order 32 modulo 65537.
        ("4 is a square", cert(vec![q41(), pratt(P64, 4, &p64_factors)])),
        ("2 has order 32", cert(vec![pratt(65_537, 2, &[(2, 16)])])),
        // 4. A composite leaf: 65535 = 3·5·17·257, listed as a prime factor of 131070.
        ("65535 as a leaf", cert(vec![pratt(131_071, 3, &[(2, 1), (65_535, 1)])])),
        // 5. The 2^16 border: 65536 as a leaf, and the prime 65537 as a leaf with no node of its own.
        ("65536 as a leaf", cert(vec![pratt(65_537, 3, &[(65_536, 1)])])),
        ("65537 as a leaf", cert(vec![n917519()])),
        // 6. A certificate relabelled as p + 2 (65539 is prime, 2^64 − 57 composite).
        ("65537 as 65539", cert(vec![pratt(65_539, 3, &[(2, 16)])])),
        (
            "2^64 − 59 as 2^64 − 57",
            cert(vec![q41(), pratt(P64 + 2, 2, &p64_factors)]),
        ),
        // 7. A node citing itself.
        (
            "65537 cites itself",
            cert(vec![pratt(65_537, 3, &[(2, 16), (65_537, 1)])]),
        ),
        (
            "Q41 cites itself",
            cert(vec![pratt(
                Q41,
                13,
                &[(2, 3), (3, 1), (5, 1), (1427, 1), (2131, 1), (Q41, 1)],
            )]),
        ),
        // 8. The nodes out of order.
        ("nodes swapped", cert(vec![p64(), q41()])),
        ("nodes swapped", cert(vec![n917519(), f4()])),
        // 9. A composite that fails only Fermat's condition (below).
        ("65537·65539 as a prime", cert(vec![n306802103(), fermat_forgery()])),
    ];
    for (what, forgery) in forgeries {
        assert!(!check(&forgery), "{what}: {}", forgery.to_text());
    }
    // 65537·65539 − 1 = 2·7·306802103, with 306802103 proved by a valid node, and 2^((n−1)/q) ≢ 1 for every q: every
    // rule holds but a^(n−1) ≡ 1, since 2^(n−1) ≡ 1610833927 (PARI/GP). Only Fermat's condition rejects it.
    assert_eq!(proved(306_802_103), cert(vec![n306802103()]));
    let n = 65_537u128 * 65_539;
    let forged = fermat_forgery();
    let (p, a, factors) = fields(&forged).unwrap();
    let n_minus_1 = big(n - 1);
    let product = factors
        .iter()
        .fold(BigInt::ONE, |acc, (q, e)| &acc * &q.pow(u64::from(*e)));
    assert_eq!((p, &product), (&big(n), &n_minus_1));
    assert!(*a > BigInt::ONE && a < p);
    for (q, _) in factors {
        let quotient = n_minus_1.div_exact(q).unwrap();
        assert!(!a.mod_pow(&quotient, p).unwrap().is_one(), "{q}");
    }
    assert_eq!(a.mod_pow(&n_minus_1, p).unwrap(), BigInt::from(1_610_833_927u64));
    // The leaf forgeries meet Lucas's conditions: only the leaf rules reject them.
    for (p, a, factors) in [
        (131_071, 3, &[(2, 1), (65_535, 1)][..]),
        (65_537, 3, &[(65_536, 1)][..]),
        (917_519, 7, &[(2, 1), (7, 1), (65_537, 1)][..]),
    ] {
        let factors: Vec<(BigInt, u32)> = factors.iter().map(|&(q, e)| (big(q), e)).collect();
        assert!(lucas_conditions(&big(p), &big(a), &factors), "{p}");
    }
}

#[test]
fn non_canonical_certificates_rejected() {
    let leaves = [(2, 1), (3, 1), (5, 1), (17, 1), (257, 1)];
    for (what, c) in [
        ("no nodes", cert(Vec::new())),
        (
            "factors not ascending",
            cert(vec![pratt(131_071, 3, &[(3, 1), (2, 1), (5, 1), (17, 1), (257, 1)])]),
        ),
        ("a repeated factor", cert(vec![pratt(65_537, 3, &[(2, 8), (2, 8)])])),
        ("an exponent of 0", cert(vec![pratt(65_537, 3, &[(2, 16), (3, 0)])])),
        ("a = 0", cert(vec![pratt(131_071, 0, &leaves)])),
        ("a = 1", cert(vec![pratt(131_071, 1, &leaves)])),
        ("a = p", cert(vec![pratt(131_071, 131_071, &leaves)])),
        ("a = p + 3", cert(vec![pratt(131_071, 131_074, &leaves)])),
        ("a repeated node", cert(vec![f4(), f4()])),
        ("a repeated node", cert(vec![f4(), f4(), n917519()])),
        ("nodes not ascending", cert(vec![n917519(), f4()])),
        ("the last node not the largest", cert(vec![f4(), n917519(), f4()])),
        ("a node no later node cites", cert(vec![f4(), q41(), p64()])),
        (
            "a node no later node cites",
            cert(vec![f4(), pratt(131_071, 3, &leaves)]),
        ),
        ("small beside pratt", cert(vec![small(7), f4()])),
        ("small beside pratt", cert(vec![f4(), small(65_521)])),
        ("two small nodes", cert(vec![small(3), small(5)])),
        (
            "a pratt node below 2^16",
            cert(vec![pratt(65_521, 17, &[(2, 4), (3, 2), (5, 1), (7, 1), (13, 1)])]),
        ),
    ] {
        assert!(!check(&c), "{what}: {}", c.to_text());
    }
    // 65521 − 1 = 2⁴·3²·5·7·13 and 17 is a witness: the node is sound, but primes below 2^16 are `small`.
    let factors = [(2, 4), (3, 2), (5, 1), (7, 1), (13, 1)].map(|(q, e)| (big(q), e));
    assert!(lucas_conditions(&big(65_521), &big(17), &factors));
    // a = p + 3 ≡ 3 meets Lucas's conditions: only the range rule rejects it.
    let factors = leaves.map(|(q, e)| (big(q), e));
    assert!(lucas_conditions(&big(131_071), &big(131_074), &factors));
    for p in [0, 1, 4, 65_535, 65_536, 65_537, 917_519] {
        assert!(!check(&cert(vec![small(p)])), "small {p}");
    }
    for p in [2, 3, 5, 251, 257, 65_519, 65_521] {
        assert!(check(&cert(vec![small(p)])), "small {p}");
    }
    let negative = Node::Small { p: BigInt::from(-7) };
    assert!(!check(&cert(vec![negative])));
}

#[test]
fn word_certificates_stop_at_2_128() {
    // 2^128 + 51, the smallest prime above 2^128: p − 1 = 2·3⁵·17·89·6481·5816689·12275703273579557140363, with the
    // smallest primitive root 2. The tree is sound, but this version checks word certificates only.
    let p = (BigInt::ONE.shl(128)) + BigInt::from(51u64);
    let factors: Vec<(BigInt, u32)> = [(2u128, 1), (3, 5), (17, 1), (89, 1), (6481, 1), (5_816_689, 1)]
        .iter()
        .map(|&(q, e)| (big(q), e))
        .chain([(big(12_275_703_273_579_557_140_363), 1)])
        .collect();
    assert!(lucas_conditions(&p, &BigInt::from(2u64), &factors));
    let mut nodes = proved(5_816_689).nodes;
    nodes.extend(proved(12_275_703_273_579_557_140_363).nodes);
    nodes.sort();
    nodes.dedup();
    let below = cert(nodes.clone());
    assert!(!check(&below), "the two sub-certificates are not one tree");
    nodes.push(Node::Pratt {
        p: p.clone(),
        a: BigInt::from(2u64),
        factors,
    });
    assert!(!check(&cert(nodes)));
    let text = format!("{HEADER}\nsmall {p}");
    assert_eq!(Certificate::from_text(&text), None);
}

#[test]
fn malformed_text_rejected() {
    let valid = format!("{HEADER}\npratt 65537 3 2^16\npratt 917519 7 2^1 7^1 65537^1");
    assert_eq!(Certificate::from_text(&valid), Some(cert(vec![f4(), n917519()])));
    let node = "pratt 65537 3 2^16";
    let bad = [
        // Empty input, and a header with nothing after it or the wrong version.
        String::new(),
        HEADER.into(),
        format!("{HEADER}\n"),
        format!("rezanova-primes certificate v2\n{node}"),
        format!("rezanova-primes certificate\n{node}"),
        format!("REZANOVA-PRIMES CERTIFICATE V1\n{node}"),
        node.into(),
        // Truncated lines.
        format!("{HEADER}\npratt 65537 3 2^"),
        format!("{HEADER}\npratt 65537 3 2"),
        format!("{HEADER}\npratt 65537 3"),
        format!("{HEADER}\npratt 65537"),
        format!("{HEADER}\npratt"),
        format!("{HEADER}\nsmall"),
        format!("{HEADER}\npratt 65537 3 ^16"),
        format!("{HEADER}\n{node}\npratt 917519 7 2^1 7^1 65537^"),
        // A duplicate node.
        format!("{HEADER}\n{node}\n{node}"),
        // Leading zeros.
        format!("{HEADER}\npratt 065537 3 2^16"),
        format!("{HEADER}\npratt 65537 03 2^16"),
        format!("{HEADER}\npratt 65537 3 02^16"),
        format!("{HEADER}\npratt 65537 3 2^016"),
        format!("{HEADER}\nsmall 03"),
        // Signs and negative numbers.
        format!("{HEADER}\npratt -65537 3 2^16"),
        format!("{HEADER}\npratt 65537 -3 2^16"),
        format!("{HEADER}\npratt 65537 3 2^-16"),
        format!("{HEADER}\npratt +65537 3 2^16"),
        format!("{HEADER}\npratt 65537 3 2^+16"),
        format!("{HEADER}\nsmall -7"),
        // Unknown tags.
        format!("{HEADER}\npocklington 65537 3 2^16"),
        format!("{HEADER}\nPratt 65537 3 2^16"),
        format!("{HEADER}\nSMALL 7"),
        // Spacing and line ends.
        format!("{HEADER}\n{node}\n"),
        format!("{HEADER}\n{node} "),
        format!("{HEADER} \n{node}"),
        format!("{HEADER}\n pratt 65537 3 2^16"),
        format!("{HEADER}\npratt  65537 3 2^16"),
        format!("{HEADER}\npratt\t65537 3 2^16"),
        format!("{HEADER}\r\n{node}"),
        format!("{HEADER}\n{node}\r"),
        format!("{HEADER}\n\n{node}"),
        format!("{HEADER}\nsmall 7 11"),
        // Values at or above 2^128, and exponents at or above 2^32.
        format!("{HEADER}\npratt 340282366920938463463374607431768211456 3 2^128"),
        format!("{HEADER}\npratt 65537 340282366920938463463374607431768211459 2^16"),
        format!("{HEADER}\nsmall 340282366920938463463374607431768211507"),
        format!("{HEADER}\npratt 65537 3 2^4294967296"),
        // Digits that are not ASCII, and other characters.
        format!("{HEADER}\npratt 6５537 3 2^16"),
        format!("{HEADER}\npratt 65537 3 2^16^1"),
        format!("{HEADER}\npratt 65537 3 2*16"),
        format!("{HEADER}\npratt 65,537 3 2^16"),
        // Order: factors not strictly ascending, an exponent of 0, nodes not ascending, small beside pratt.
        format!("{HEADER}\npratt 131071 3 3^1 2^1 5^1 17^1 257^1"),
        format!("{HEADER}\npratt 65537 3 2^8 2^8"),
        format!("{HEADER}\npratt 65537 3 2^16 3^0"),
        format!("{HEADER}\npratt 917519 7 2^1 7^1 65537^1\n{node}"),
        format!("{HEADER}\nsmall 7\n{node}"),
        format!("{HEADER}\n{node}\nsmall 65521"),
        format!("{HEADER}\nsmall 3\nsmall 5"),
    ];
    for text in &bad {
        assert_eq!(Certificate::from_text(text), None, "{text:?}");
    }
    // A text that parses can still be invalid: the checker decides.
    let unsound = format!("{HEADER}\npratt 65537 2 2^16");
    assert!(!check(&Certificate::from_text(&unsound).unwrap()));
}

#[test]
fn small_primes_and_tiny_inputs() {
    // Below 2^16 a prime's certificate is `small p`, with no work; trial division is the oracle.
    for n in 0u64..1 << 16 {
        let prime = n >= 2 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0);
        let mut meter = Counting::default();
        let answer = prove_u64(n, &mut meter);
        if prime {
            assert_eq!(answer, Primality::Prime(cert(vec![small(n.into())])), "{n}");
            assert_eq!(meter.work, 0, "{n}");
        } else {
            assert!(matches!(answer, Primality::Composite(_)), "{n}: {answer:?}");
        }
    }
    for n in [0u128, 1] {
        assert_eq!(
            prove_u128(n, &mut Unmetered),
            Primality::Composite(rezanova_primes::Witness::Small)
        );
    }
    assert!(matches!(prove_u64(u64::MAX, &mut Unmetered), Primality::Composite(_)));
    assert!(matches!(prove_u128(u128::MAX, &mut Unmetered), Primality::Composite(_)));
    assert!(matches!(prove_u128(1 << 127, &mut Unmetered), Primality::Composite(_)));
    // The largest primes of each width.
    proved(P64);
    proved(u128::MAX - 158);
    proved((1 << 127) - 1);
}

#[test]
fn composites_get_the_prime_tests_witness() {
    let mut inputs = vec![
        4u128,
        561,
        41_041,
        825_265,
        2047,
        3_215_031_751,
        65_535,
        65_536,
        65_537 * 65_537,
        4_294_967_311 * 4_294_967_311,
        u64::MAX.into(),
        (1 << 64) + 1,
        u128::MAX,
        P64 * 3,
    ];
    inputs.extend(
        include_str!("data/spsp2-below-2^32.txt")
            .lines()
            .take(50)
            .map(|l| l.parse::<u128>().unwrap()),
    );
    for n in inputs {
        let (mut by_test, mut by_proof) = (Counting::default(), Counting::default());
        let expected = is_prime_u128(n, &mut by_test);
        assert!(matches!(expected, Primality::Composite(_)), "{n}");
        assert_eq!(prove_u128(n, &mut by_proof), expected, "{n}");
        assert_eq!(by_proof.work, by_test.work, "{n}");
    }
}

#[test]
fn factorizations_carry_certificates() {
    let f = factor_u64(3 * 917_519, &mut Unmetered);
    assert_eq!(f.factors[0].status, FactorStatus::Prime(cert(vec![small(3)])));
    assert_eq!(f.factors[1].status, FactorStatus::Prime(cert(vec![f4(), n917519()])));
    assert!(f.is_proved());
}

/// The trial-division bound of the cascade, from the attempt a refused factorization records ([bound, tried, 0]),
/// and how many odd primes are below it.
fn trial_division() -> (u64, u64) {
    let mut meter = Budget {
        work_left: 0,
        words_left: u64::MAX,
    };
    let f = factor_u64(M61 as u64, &mut meter);
    let FactorStatus::Undecided(effort) = &f.factors[0].status else {
        panic!("{:?}", f.factors[0].status);
    };
    let bound = effort.ledger[0].params[0];
    let odd_primes = (3..bound)
        .step_by(2)
        .filter(|&p| {
            (3..)
                .step_by(2)
                .take_while(|d| d * d <= p)
                .all(|d| !p.is_multiple_of(d))
        })
        .count() as u64;
    (bound, odd_primes)
}

#[test]
fn an_unfinished_proof_leaves_the_factor_probable() {
    let (bound, odd_primes) = trial_division();
    // The budget covers trial division of 3·M61 (one product per trial prime) and BPSW on M61 (8 products per bit),
    // not M61's proof: M61 stays probable, since BPSW passed.
    let mut meter = Budget {
        work_left: odd_primes + 8 * 61,
        words_left: u64::MAX,
    };
    let f = factor_u64(3 * M61 as u64, &mut meter);
    assert_eq!(f.factors[0].status, FactorStatus::Prime(cert(vec![small(3)])));
    assert_eq!(f.factors[1].status, FactorStatus::Probable(ProbableTest::Bpsw2021));
    assert!(!f.is_proved());
    // prove_u64 says Undecided: BPSW is charged, then trial division on M61 − 1 is refused at its first block.
    let mut meter = Budget {
        work_left: 8 * 61,
        words_left: u64::MAX,
    };
    let trial = Attempt {
        method: Method::TrialDivision,
        params: [bound, 0, 0],
        runs: 1,
    };
    let effort = Effort {
        stop: Some(Stop::Work),
        work: 8 * 61,
        ledger: vec![trial],
    };
    assert_eq!(prove_u64(M61 as u64, &mut meter), Primality::Undecided(effort));
}

/// Inputs that reach each part of a proof.
const BUDGET_INPUTS: [u128; 8] = [
    // No node.
    65_521,
    // One node with leaves only.
    65_537,
    // Two nodes, and a 61-bit prime with leaves only.
    917_519,
    M61,
    // The largest 64-bit prime, and a prime above 2^64.
    P64,
    (1 << 89) - 1,
    // A composite, and 0.
    561,
    0,
];

/// A meter that refuses every charge after the first `allowed`, and records the work it accepted.
struct Refusing {
    allowed: u32,
    work: u64,
    refused: bool,
}

impl Meter for Refusing {
    fn charge(&mut self, cost: rezanova_bigint::cost::Cost) -> Result<(), Stop> {
        if self.allowed == 0 {
            self.refused = true;
            return Err(Stop::Work);
        }
        self.allowed -= 1;
        self.work += cost.work;
        Ok(())
    }
}

#[test]
fn budgets_stop_cleanly_at_every_point() {
    for n in BUDGET_INPUTS {
        let mut counted = Counting::default();
        let full = prove_u128(n, &mut counted);
        // Exactly the counted work completes with the same answer; one unit less leaves it undecided.
        let mut exact = Budget {
            work_left: counted.work,
            words_left: u64::MAX,
        };
        assert_eq!(prove_u128(n, &mut exact), full, "{n}");
        assert_eq!(exact.work_left, 0, "{n}");
        if counted.work > 0 {
            let mut short = Budget {
                work_left: counted.work - 1,
                words_left: u64::MAX,
            };
            match prove_u128(n, &mut short) {
                Primality::Undecided(effort) => {
                    assert_eq!(effort.stop, Some(Stop::Work), "{n}");
                    assert!(effort.work < counted.work, "{n}");
                }
                other => panic!("{n}: {other:?}"),
            }
        }
        // A refusal after every number of accepted charges; the work accepted grows with the charges allowed.
        let mut previous = 0;
        for allowed in 0..=2000 {
            let mut meter = Refusing {
                allowed,
                work: 0,
                refused: false,
            };
            let answer = prove_u128(n, &mut meter);
            assert!(meter.work >= previous, "{n}: {allowed}");
            previous = meter.work;
            if !meter.refused {
                assert_eq!(answer, full, "{n}: {allowed}");
                assert_eq!(meter.work, counted.work, "{n}: {allowed}");
                break;
            }
            match answer {
                Primality::Undecided(effort) => assert_eq!(effort.stop, Some(Stop::Work), "{n}: {allowed}"),
                other => panic!("{n}: {allowed}: {other:?}"),
            }
            assert!(allowed < 2000, "{n}: more than 2,000 charges");
        }
    }
}

#[test]
fn unmetered_matches_counting() {
    for n in BUDGET_INPUTS {
        assert_eq!(
            prove_u128(n, &mut Unmetered),
            prove_u128(n, &mut Counting::default()),
            "{n}"
        );
    }
}
