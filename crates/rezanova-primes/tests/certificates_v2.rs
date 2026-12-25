// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Version 2 certificates, data model and text form (PRIMES2 §5, `cert.rs`): round trips of hand-built steps of every
//! variant, PRIMES1's golden certificates read and written back, and malformed or non-canonical text. Nothing here
//! checks mathematics: the numbers are random and need not be prime.

use rezanova_bigint::BigInt;
use rezanova_primes::Stream;
use rezanova_primes::cert::{Bound1, Bound2, Certificate, MAX_PROOF_BITS, NMinus1, NPlus1, Node};

const GOLDEN: &str = include_str!("../../rezanova-primes-check/golden/expected.txt");

const V1: &str = "rezanova-primes certificate v1";
const V2: &str = "rezanova-primes certificate v2";

/// The variants `step` builds, 0 to 5.
const VARIANTS: u32 = 6;
const STEPS: u64 = 200;

fn big(x: i64) -> BigInt {
    BigInt::from(x)
}

/// A random number of 0 to 4 words.
fn natural(s: &mut Stream) -> BigInt {
    let mut x = BigInt::ZERO;
    for _ in 0..s.below(5) {
        x = &x.shl(64) + &BigInt::from(s.next_u64());
    }
    x
}

fn signed(s: &mut Stream) -> BigInt {
    let x = natural(s);
    if s.below(2) == 0 { x } else { &BigInt::ZERO - &x }
}

/// Zero, one, the largest value or any value.
fn word(s: &mut Stream) -> u32 {
    match s.below(4) {
        0 => 0,
        1 => 1,
        2 => u32::MAX,
        _ => s.next_u64() as u32,
    }
}

/// 1 to 6 factors, strictly ascending, with exponents of at least 1.
fn factors(s: &mut Stream) -> Vec<(BigInt, u32)> {
    let mut q = BigInt::ZERO;
    (0..1 + s.below(6))
        .map(|_| {
            q = &(&q + &natural(s)) + &BigInt::ONE;
            (q.clone(), word(s).max(1))
        })
        .collect()
}

fn minus(s: &mut Stream, bounded: bool) -> NMinus1 {
    let factors = factors(s);
    let witnesses = factors.iter().map(|_| natural(s)).collect();
    let bound = bounded.then(|| Bound1 {
        b: word(s),
        r_witness: natural(s),
    });
    NMinus1 {
        factors,
        witnesses,
        bound,
    }
}

fn plus(s: &mut Stream, bounded: bool) -> NPlus1 {
    let factors = factors(s);
    let d = signed(s);
    let pairs = factors.iter().map(|_| (signed(s), signed(s))).collect();
    let bound = bounded.then(|| Bound2 {
        b: word(s),
        r_pair: (signed(s), signed(s)),
    });
    NPlus1 {
        factors,
        d,
        pairs,
        bound,
    }
}

fn step(s: &mut Stream, variant: u32, p: BigInt) -> Node {
    let bounded = s.below(2) == 0;
    match variant {
        0 => Node::Pocklington {
            p,
            minus: minus(s, bounded),
        },
        1 => Node::BlsCube {
            p,
            minus: minus(s, bounded),
            m: word(s),
        },
        2 => Node::Morrison {
            p,
            plus: plus(s, bounded),
        },
        3 => Node::BlsCubePlus {
            p,
            plus: plus(s, bounded),
            m: word(s),
        },
        4 => Node::BlsCombined {
            p,
            minus: minus(s, true),
            plus: plus(s, true),
            m: word(s),
        },
        _ => Node::StrongBases { p },
    }
}

fn assert_round_trip(c: &Certificate, header: &str) {
    let text = c.to_text();
    assert_eq!(text.lines().next(), Some(header), "{text}");
    assert_eq!(Certificate::from_text(&text).as_ref(), Some(c), "{text}");
}

#[test]
fn v2_round_trip() {
    for variant in 0..VARIANTS {
        let mut s = Stream::new(&[0x5EED], 6, u64::from(variant));
        let mut p = BigInt::ZERO;
        let mut nodes = Vec::new();
        for _ in 0..STEPS {
            p = &(&p + &natural(&mut s)) + &BigInt::ONE;
            let node = step(&mut s, variant, p.clone());
            assert_round_trip(
                &Certificate {
                    nodes: vec![node.clone()],
                },
                V2,
            );
            nodes.push(node);
        }
        assert_round_trip(&Certificate { nodes }, V2);
    }
}

#[test]
fn v2_mixes_with_pratt_steps() {
    let mut s = Stream::new(&[0x5EED], 6, 99);
    let pratt = Node::Pratt {
        p: big(65_537),
        a: big(3),
        factors: vec![(big(2), 16)],
    };
    let mut nodes = vec![pratt];
    for variant in 0..VARIANTS {
        nodes.push(step(&mut s, variant, BigInt::ONE.shl(200 + u64::from(variant))));
    }
    assert_round_trip(&Certificate { nodes }, V2);
}

#[test]
fn v2_text_is_exactly_the_grammar() {
    let minus = |bound| NMinus1 {
        factors: vec![(big(2), 3), (big(5), 1)],
        witnesses: vec![big(3), big(7)],
        bound,
    };
    let plus = |bound| NPlus1 {
        factors: vec![(big(2), 1)],
        d: big(-7),
        pairs: vec![(big(-1), big(2))],
        bound,
    };
    let b1 = || {
        Some(Bound1 {
            b: 100,
            r_witness: big(11),
        })
    };
    let b2 = || {
        Some(Bound2 {
            b: 200,
            r_pair: (big(3), big(-4)),
        })
    };
    let nodes = vec![
        Node::Pocklington {
            p: big(101),
            minus: minus(None),
        },
        Node::BlsCube {
            p: big(103),
            minus: minus(b1()),
            m: 4,
        },
        Node::Morrison {
            p: big(107),
            plus: plus(None),
        },
        Node::BlsCubePlus {
            p: big(109),
            plus: plus(b2()),
            m: 0,
        },
        Node::BlsCombined {
            p: big(113),
            minus: minus(b1()),
            plus: plus(b2()),
            m: 2,
        },
        Node::StrongBases { p: big(127) },
    ];
    let text = [
        V2,
        "pocklington 101 f 2^3 5^1 w 3 7",
        "bls-cube 103 m 4 f 2^3 5^1 w 3 7 b 100 11",
        "morrison 107 f 2^1 d -7 l -1,2",
        "bls-cube-plus 109 m 0 f 2^1 d -7 l -1,2 b 200 3,-4",
        "bls-combined 113 m 2 f 2^3 5^1 w 3 7 b 100 11 f 2^1 d -7 l -1,2 b 200 3,-4",
        "strong-bases 127",
    ]
    .join("\n");
    let c = Certificate { nodes };
    assert_eq!(c.to_text(), text);
    assert_eq!(Certificate::from_text(&text), Some(c.clone()));
    assert_eq!(c.prime(), Some(&big(127)));
}

#[test]
fn v1_still_reads() {
    let mut read = 0;
    for line in GOLDEN.lines() {
        let Some(case) = line.strip_prefix("prime ").filter(|case| case.starts_with(V1)) else {
            continue;
        };
        let text = case.split('\t').next().unwrap().replace(" | ", "\n");
        let c = Certificate::from_text(&text).unwrap_or_else(|| panic!("{text}"));
        assert_eq!(c.to_text(), text);
        read += 1;
    }
    assert_eq!(read, 25);
}

/// One good line of each v2 step, without and with its optional bound.
const GOOD: [&str; 10] = [
    "pocklington 101 f 2^2 5^2 w 2 3",
    "pocklington 101 f 2^2 5^2 w 2 3 b 7 2",
    "bls-cube 101 m 1 f 2^2 5^2 w 2 3",
    "bls-cube 101 m 1 f 2^2 5^2 w 2 3 b 7 2",
    "morrison 101 f 2^1 17^1 d 5 l 1,-1 -3,1",
    "morrison 101 f 2^1 17^1 d 5 l 1,-1 -3,1 b 7 1,-1",
    "bls-cube-plus 101 m 1 f 2^1 17^1 d 5 l 1,-1 3,1",
    "bls-cube-plus 101 m 1 f 2^1 17^1 d 5 l 1,-1 3,1 b 7 1,-1",
    "bls-combined 101 m 1 f 2^2 5^2 w 2 3 b 7 2 f 2^1 17^1 d 5 l 1,-1 3,1 b 7 1,-1",
    "strong-bases 101",
];

fn refused(text: &str) {
    assert_eq!(Certificate::from_text(text), None, "{text:?}");
}

#[test]
fn v2_good_lines_read_back() {
    for line in GOOD {
        let text = format!("{V2}\n{line}");
        let c = Certificate::from_text(&text).unwrap_or_else(|| panic!("{text}"));
        assert_eq!(c.to_text(), text);
    }
}

#[test]
fn v2_malformed() {
    for line in GOOD {
        // Under the v1 header, which has no v2 step.
        refused(&format!("{V1}\n{line}"));
        // Truncated lines: every shorter run of words, but for a line cut just before its optional bound.
        let words: Vec<&str> = line.split(' ').collect();
        for n in 0..words.len() {
            let cut = words[..n].join(" ");
            if !GOOD.contains(&cut.as_str()) {
                refused(&format!("{V2}\n{cut}"));
            }
        }
        for tail in [" ", " 1", " x", " w", " f", " b", " l", " d", "\n", "\r", "\t", "  "] {
            refused(&format!("{V2}\n{line}{tail}"));
        }
        refused(&format!("{V2}\n{line}\n{line}"));
        refused(&format!("{V2}\n {line}"));
        refused(&format!("{V2}\n{}", line.replacen(' ', "  ", 1)));
    }
    let bad = [
        // `-0`.
        "morrison 101 f 2^1 d -0 l 1,1",
        "morrison 101 f 2^1 d 5 l -0,1",
        "morrison 101 f 2^1 d 5 l 1,-0",
        "morrison 101 f 2^1 d 5 l 1,1 b 7 -0,1",
        // Other forms of a signed number.
        "morrison 101 f 2^1 d +5 l 1,1",
        "morrison 101 f 2^1 d - l 1,1",
        "morrison 101 f 2^1 d --5 l 1,1",
        "morrison 101 f 2^1 d -05 l 1,1",
        "morrison 101 f 2^1 d 5 l 1",
        "morrison 101 f 2^1 d 5 l 1,",
        "morrison 101 f 2^1 d 5 l ,1",
        "morrison 101 f 2^1 d 5 l 1,1,1",
        // Signs where none are allowed.
        "pocklington -101 f 2^2 w 2",
        "pocklington 101 f -2^2 w 2",
        "pocklington 101 f 2^-2 w 2",
        "pocklington 101 f 2^+2 w 2",
        "pocklington 101 f 2^2 w -2",
        "pocklington 101 f 2^2 w 2 b -7 2",
        "pocklington 101 f 2^2 w 2 b 7 -2",
        "bls-cube 101 m -1 f 2^2 w 2",
        "morrison 101 f 2^1 d 5 l 1,1 b -7 1,1",
        // Missing sections.
        "pocklington 101 2^2 w 2",
        "pocklington 101 w 2",
        "pocklington 101 f w 2",
        "pocklington 101 f 2^2",
        "pocklington 101 f 2^2 2",
        "bls-cube 101 f 2^2 w 2",
        "bls-cube 101 1 f 2^2 w 2",
        "morrison 101 f 2^1 l 1,1",
        "morrison 101 f 2^1 d l 1,1",
        "morrison 101 f 2^1 d 5 1,1",
        "morrison 101 f 2^1 d 5",
        "morrison 101 f d 5 l",
        "pocklington 101 f w",
        // Sections of the other side.
        "pocklington 101 f 2^2 d 5 l 1,1",
        "morrison 101 f 2^1 w 2",
        "pocklington 101 m 1 f 2^2 w 2",
        "morrison 101 m 1 f 2^1 d 5 l 1,1",
        // Counts of witnesses or pairs differing from the factors.
        "pocklington 101 f 2^2 5^2 w 2",
        "pocklington 101 f 2^2 w 2 3",
        "morrison 101 f 2^1 17^1 d 5 l 1,1",
        "morrison 101 f 2^1 d 5 l 1,1 3,3",
        // Numbers with leading zeros, B and m among them, and values past 2^32 − 1.
        "pocklington 0101 f 2^2 w 2",
        "pocklington 101 f 02^2 w 2",
        "pocklington 101 f 2^02 w 2",
        "pocklington 101 f 2^2 w 02",
        "pocklington 101 f 2^2 w 2 b 07 2",
        "pocklington 101 f 2^2 w 2 b 7 02",
        "morrison 101 f 2^1 d 05 l 1,1",
        "morrison 101 f 2^1 d 5 l 1,1 b 07 1,1",
        "bls-cube 101 m 01 f 2^2 w 2",
        "pocklington 101 f 2^2 w 2 b 4294967296 2",
        "bls-cube 101 m 4294967296 f 2^2 w 2",
        // Factors.
        "pocklington 101 f 2^0 w 2",
        "pocklington 101 f 2 w 2",
        "pocklington 101 f 2^ w 2",
        "pocklington 101 f ^2 w 2",
        "pocklington 101 f 2^2^2 w 2",
        "pocklington 101 f 5^2 2^2 w 2 3",
        "pocklington 101 f 2^2 2^2 w 2 3",
        "pocklington 101 f 2^4294967296 w 2",
        // `bls-combined` needs both bounds.
        "bls-combined 101 m 1 f 2^2 w 2 f 2^1 d 5 l 1,1 b 7 1,1",
        "bls-combined 101 m 1 f 2^2 w 2 b 7 2 f 2^1 d 5 l 1,1",
        "bls-combined 101 m 1 f 2^2 w 2 f 2^1 d 5 l 1,1",
        "Pocklington 101 f 2^2 w 2",
        // `strong-bases` has p alone.
        "strong-bases -101",
        "strong-bases +101",
        "strong-bases 0101",
        "strong-bases 101 2",
        "strong-bases 101 f 2^2",
        "strong-bases 101^1",
        "strong_bases 101",
        "Strong-bases 101",
    ];
    for line in bad {
        refused(&format!("{V2}\n{line}"));
    }
}

#[test]
fn v2_malformed_past_the_size_limit() {
    assert_eq!(MAX_PROOF_BITS, 32_768);
    let top = BigInt::ONE.shl(u64::from(MAX_PROOF_BITS));
    // The largest p: 32,768 bits and 9,865 digits.
    let largest = (&top - &BigInt::ONE).to_string();
    assert_eq!(largest.len(), 9_865);
    let parses = |line: String| {
        let text = format!("{V2}\n{line}");
        let c = Certificate::from_text(&text).unwrap_or_else(|| panic!("{}", &line[..40]));
        assert_eq!(c.to_text(), text);
    };
    parses(format!("pocklington {largest} f 2^1 w 2"));
    parses(format!("strong-bases {largest}"));
    parses(format!(
        "morrison 101 f {largest}^1 d -{largest} l -{largest},{largest}"
    ));
    // A p of 32,769 bits, in every step that has one.
    for p in [top.to_string(), "9".repeat(9_865)] {
        for line in GOOD {
            refused(&format!("{V2}\n{}", line.replacen("101", &p, 1)));
        }
    }
    // A token of 9,866 digits, in every place a number of any size has.
    let long = "1".repeat(9_866);
    for line in [
        "pocklington # f 2^1 w 2",
        "pocklington 101 f #^1 w 2",
        "pocklington 101 f 2^1 w #",
        "pocklington 101 f 2^1 w 2 b 7 #",
        "morrison 101 f 2^1 d # l 1,1",
        "morrison 101 f 2^1 d -# l 1,1",
        "morrison 101 f 2^1 d 5 l #,1",
        "morrison 101 f 2^1 d 5 l 1,-#",
        "morrison 101 f 2^1 d 5 l 1,1 b 7 #,1",
        "morrison 101 f 2^1 d 5 l 1,1 b 7 1,#",
    ] {
        refused(&format!("{V2}\n{}", line.replace('#', &long)));
    }
}

#[test]
fn v2_header_and_order() {
    let pratt = "pratt 65537 3 2^16";
    let v2 = "pocklington 101 f 2^2 w 2";
    let later = "pocklington 103 f 2^1 w 2";
    assert!(Certificate::from_text(&format!("{V2}\n{v2}\n{later}")).is_some());
    assert!(Certificate::from_text(&format!("{V2}\n{v2}\n{pratt}")).is_some());
    for text in [
        V2.to_string(),
        format!("{V2}\n"),
        format!("{V2}\n{pratt}"),
        format!("{V2}\nsmall 101"),
        format!("{V2}\nsmall 97\n{v2}"),
        format!("{V2}\n{later}\n{v2}"),
        format!("{V2}\n{pratt}\n{v2}"),
        format!("rezanova-primes certificate v3\n{v2}"),
        // A `pratt` line keeps version 1's rules: numbers below 2^128.
        format!("{V2}\n{v2}\npratt 340282366920938463463374607431768211456 3 2^1"),
    ] {
        refused(&text);
    }
}

/// Whatever is read writes back as the same text, and nothing panics.
fn canonical_or_refused(text: &str) {
    if let Some(c) = Certificate::from_text(text) {
        assert_eq!(c.to_text(), text);
    }
}

#[test]
fn v2_hostile_input() {
    // Every prefix, and every single-character change from this alphabet, of a certificate of every step.
    for line in GOOD {
        let text = format!("{V2}\n{line}");
        for n in 0..=text.len() {
            canonical_or_refused(&text[..n]);
            for c in [
                "", " ", "\n", "-", "0", "1", "9", "^", ",", "f", "w", "d", "l", "b", "m", "é",
            ] {
                if n < text.len() {
                    canonical_or_refused(&format!("{}{c}{}", &text[..n], &text[n + 1..]));
                }
                canonical_or_refused(&format!("{}{c}{}", &text[..n], &text[n..]));
            }
        }
    }
    let nines = "9".repeat(20_000);
    refused(&format!("{V2}\npocklington 101 f 2^{nines} w 2"));
    refused(&format!("{V2}\nbls-cube 101 m {nines} f 2^1 w 2"));
    refused(&format!("{V2}\npocklington 101 f 2^1 w 2 b {nines} 2"));
    canonical_or_refused(&format!("{V2}\npocklington {nines} f {nines}^4294967295 w {nines}"));
    refused(&format!("{V2}\npocklington 101 f{} w 2", " 2^1".repeat(100_000)));
    refused(&format!("{V2}\npocklington 101 f 2^1 w{}", " 2".repeat(100_000)));
    refused(&format!("{V2}\n{}", " ".repeat(100_000)));
    refused(&format!("{V2}{}", "\n".repeat(100_000)));
}
