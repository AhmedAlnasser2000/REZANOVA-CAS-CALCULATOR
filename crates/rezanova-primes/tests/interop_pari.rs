// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PARI/GP's N − 1 certificates, `primecert(N, 1)`: import and export (PRIMES2 Task 11). The data is frozen; its
//! provenance is in `data/README.md`.

use rezanova_bigint::BigInt;
use rezanova_primes::cert::{Bound1, Certificate, NMinus1, NPlus1, Node};
use rezanova_primes::{Budget, Counting, Unmetered, check, prove_u64};

const PARI_N1: &str = include_str!("data/big/pari-n1.txt");
const FORGERIES: &str = include_str!("data/big/pari-forgeries.txt");
const SPECIAL: &str = include_str!("data/big/special.tsv");
const EXPORTS: &str = include_str!("data/big/pari-exports.tsv");

fn big(x: u64) -> BigInt {
    BigInt::from(x)
}

/// The N a PARI certificate's text names: its first number.
fn named(text: &str) -> BigInt {
    let digits: String = text
        .trim_start()
        .trim_start_matches('[')
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse().expect("N")
}

fn import(text: &str) -> Option<Certificate> {
    Certificate::from_pari(text, &mut Unmetered)
}

#[track_caller]
fn imported(text: &str) -> Certificate {
    let c = import(text).unwrap_or_else(|| panic!("not imported: {text}"));
    assert!(check(&c), "{text}");
    assert_eq!(c.prime(), Some(&named(text)), "{text}");
    assert!(
        !c.nodes.iter().any(|node| matches!(node, Node::StrongBases { .. })),
        "{text}"
    );
    c
}

#[test]
fn pari_import_checks() {
    assert_eq!(PARI_N1.lines().count(), 33);
    for line in PARI_N1.lines() {
        imported(line);
    }
    // special.tsv's third column, those of the cube-root theorem among them; its 1,000-digit rows are the next test's.
    assert_eq!(import_special(|digits| digits <= 500), 14);
}

/// The 1,000-digit certificates have up to hundreds of factors, and a witness search and a check each take a power of
/// N's size per factor: minutes without optimisation.
#[test]
#[ignore = "minutes in a debug build; run with --release -- --include-ignored"]
fn pari_import_checks_1000_digits() {
    assert_eq!(import_special(|digits| digits > 500), 4);
}

/// Imports every certificate in `special.tsv` whose N has a number of digits `wanted`, and returns how many.
fn import_special(wanted: fn(usize) -> bool) -> usize {
    let mut count = 0;
    for line in SPECIAL.lines() {
        let [n, _, text] = line.split('\t').collect::<Vec<_>>()[..] else {
            panic!("{line}")
        };
        if text != "-" && wanted(n.len()) {
            imported(text);
            count += 1;
        }
    }
    count
}

#[test]
fn pari_round_trip() {
    // PARI's own witnesses, order and nesting come back byte for byte.
    for line in PARI_N1.lines() {
        assert_eq!(imported(line).to_pari().as_deref(), Some(line));
    }
}

#[test]
fn pari_forgeries_rejected() {
    assert_eq!(FORGERIES.lines().count(), 3);
    for line in FORGERIES.lines() {
        assert_eq!(import(line), None, "{line}");
    }
}

#[test]
fn pari_partial() {
    // 3·2^189 + 1: F₁ = 2^189 > √N, so Corollary 1 applies; the witness is the smallest that meets (I).
    let n = &(&big(3) * &BigInt::ONE.shl(189)) + &BigInt::ONE;
    let c = imported(&format!("[{n}, [2]]"));
    let [Node::Pocklington { p, minus }] = c.nodes.as_slice() else {
        panic!("{}", c.to_text())
    };
    assert_eq!((p, minus.factors.as_slice()), (&n, &[(big(2), 189)][..]));
    assert_eq!(minus.bound, None);
    // Between the cube and the square root: Theorem 5 with m = 1 (special.tsv line 10).
    let row = SPECIAL.lines().nth(9).expect("row");
    let c = imported(row.split('\t').nth(2).expect("cert"));
    assert!(
        matches!(c.nodes.last(), Some(Node::BlsCube { m: 1, .. })),
        "{}",
        c.to_text()
    );
    // F₁ = 2^3 of N − 1 = 2^3·5·7·…, below the cube root: no theorem applies.
    assert_eq!(import("[18895744350916522613, [2]]"), None);
}

/// A composite k·2^60 + 1 above 2^64 with all of N − 1 = 2^60·3·7^2·103 listed, which PARI 2.15.4's
/// `primecertisvalid` accepts (`data/README.md`); no witness exists for it here.
#[test]
fn pari_large_composite_rejected() {
    // k = 15141: N = 73975084243·235976541019.
    let n = &(&big(15_141) * &BigInt::ONE.shl(60)) + &BigInt::ONE;
    assert_eq!(n, &big(73_975_084_243) * &big(235_976_541_019));
    assert_eq!(n.to_string(), "17456384501252270063617");
    assert_eq!(import("[17456384501252270063617, [2, 3, 7, 103]]"), None);
}

#[test]
fn pari_bare_primes() {
    // A bare N < 2^64 is a PARI certificate by itself; the prover's Pratt tree is the answer.
    for n in [2, 41, 65_537, 18_446_744_073_709_551_557] {
        let c = imported(&n.to_string());
        assert_eq!(
            rezanova_primes::Primality::Prime(c),
            prove_u64(n, &mut Unmetered),
            "{n}"
        );
    }
    for text in ["0", "1", "4", "341", "18446744073709551616"] {
        assert_eq!(import(text), None, "{text}");
    }
    // 2^64 + 13, the first prime above 2^64, is no bare certificate.
    assert_eq!(import("18446744073709551629"), None);
}

#[test]
fn pari_hostile_text() {
    let long = "7".repeat(9_866);
    let longest = "7".repeat(9_865);
    let zeros = "0".repeat(1 << 20);
    let brackets = "[".repeat(1 << 20);
    let nested = "[23, [[23, 2, ".repeat(1 << 16);
    let list = format!("[23, [{}2]]", "2, ".repeat(1 << 16));
    let texts = [
        "",
        " ",
        "[",
        "]",
        "[]",
        "[23]",
        "[23, []]",
        "[23, [2, 11]",
        "[23, [2, 11]]]",
        "[23, [2, 11]] x",
        "[23, [2, 11],]",
        "[23, [2, 11,]]",
        "[23 [2, 11]]",
        "[23, 2]",
        "[-23, [2, 11]]",
        "-7",
        "+7",
        "07",
        "7.0",
        "[23, [2, 2, 11]]",
        "[23, [0, 2]]",
        "[23, [1, 2]]",
        "[23, [2, 23]]",
        "[23, [2, 7]]",
        "[22, [3, 7]]",
        "[1, [2]]",
        "[2, [2]]",
        "[3, [2]]",
        // A triple below 2^64, and a bare prime above it.
        "[23, [2, [11, 2, [11, [2, 5]]]]]",
        "[36893488147419103259, [2, 18446744073709551629]]",
        "Infinity",
        "[\u{00e9}]",
        &long,
        &longest,
        &zeros,
        &brackets,
        &nested,
        &list,
    ];
    for text in texts {
        assert_eq!(import(text), None, "{}", &text[..text.len().min(80)]);
    }
    // A real certificate with one number changed: a nested N, a witness, a factor.
    let line = PARI_N1.lines().next().expect("line");
    let nested = PARI_N1.lines().nth(29).expect("line");
    imported("[23, [2, 11]]");
    imported(" [23,[11 , 2]]\n");
    let q = named(&nested[nested.find("[161397").expect("triple")..]);
    let other = &q + &big(2);
    assert_eq!(import(&nested.replacen(&q.to_string(), &other.to_string(), 1)), None);
    assert_eq!(import(&nested.replacen(", 911, ", ", 913, ", 1)), None);
    assert_eq!(import(&nested.replacen(", 2, [1613", ", 1, [1613", 1)), None);
    assert_eq!(import(&line.replacen(", [2, ", ", [", 1)), None);
}

#[test]
fn pari_import_is_metered() {
    let line = PARI_N1.lines().nth(29).expect("line");
    let mut meter = Counting::default();
    let c = Certificate::from_pari(line, &mut meter).expect("imports");
    // The same figure on 32- and 64-bit digits.
    assert_eq!(meter.work, 319_884);
    let budget = |work_left| {
        let mut budget = Budget {
            work_left,
            words_left: u64::MAX,
        };
        Certificate::from_pari(line, &mut budget)
    };
    assert_eq!(budget(meter.work), Some(c));
    for work in [0, 1, meter.work / 4, meter.work / 2, meter.work - 1] {
        assert_eq!(budget(work), None, "{work}");
    }
}

/// `special.tsv`'s k·2^n + 1 rows as hand-built certificates of one step: the line, N − 1's factors beside 2 (with
/// their witnesses) and 2's witness. Lines 1 to 9 factor N − 1 completely. Lines 10 and 11, with large k, have PARI's
/// part of it, below √N, and take Theorem 5.
type Special = (usize, u64, &'static [(u64, u32, u64)]);

const SPECIALS: [Special; 11] = [
    (1, 3, &[(7, 1, 5)]),
    (2, 3, &[(5, 1, 2), (89, 1, 2)]),
    (3, 3, &[(100_003, 1, 2)]),
    (4, 13, &[(3, 1, 2), (5, 1, 3), (79, 1, 2)]),
    (5, 3, &[(5, 2, 2), (7, 2, 2)]),
    (6, 7, &[(3, 1, 2), (5, 1, 3), (11, 2, 2), (19, 1, 2), (29, 1, 2)]),
    (7, 7, &[(3, 2, 2), (5, 1, 2), (23, 1, 2)]),
    (8, 5, &[(3, 1, 3), (7, 1, 5), (11, 1, 2), (31, 1, 2)]),
    (9, 3, &[(106_957, 1, 2)]),
    (10, 5, &[(3, 1, 2), (73, 1, 2)]),
    (11, 3, &[(5, 2, 3), (59, 1, 2), (983, 1, 2), (10_957, 1, 2)]),
];

/// The row's certificate: a `pratt` tree for each factor above 2^16, then the step.
fn special(&(line, two, odd): &Special) -> Certificate {
    let row = SPECIAL.lines().nth(line - 1).expect("row");
    let mut columns = row.split('\t');
    let n: BigInt = columns.next().expect("n").parse().expect("n");
    let form = columns.next().expect("form");
    let exponent = form.split_once("*2^").expect("k·2^n + 1").1;
    let exponent: u32 = exponent.strip_suffix("+1").expect("+1").parse().expect("n");
    let mut nodes = Vec::new();
    let mut factors = vec![(big(2), exponent)];
    let mut witnesses = vec![big(two)];
    for &(q, e, a) in odd {
        if q >= 1 << 16 {
            let rezanova_primes::Primality::Prime(c) = prove_u64(q, &mut Unmetered) else {
                panic!("{q}")
            };
            nodes.extend(c.nodes);
        }
        factors.push((big(q), e));
        witnesses.push(big(a));
    }
    let minus = NMinus1 {
        factors,
        witnesses,
        bound: None,
    };
    nodes.sort();
    nodes.push(if line < 10 {
        Node::Pocklington { p: n, minus }
    } else {
        Node::BlsCube { p: n, minus, m: 1 }
    });
    let c = Certificate { nodes };
    assert!(check(&c), "line {line}");
    c
}

#[test]
fn pari_export_frozen() {
    assert_eq!(EXPORTS.lines().count(), SPECIALS.len());
    for (row, line) in SPECIALS.iter().zip(EXPORTS.lines()) {
        let c = special(row);
        let [n, text, verdict, isprime] = line.split('\t').collect::<Vec<_>>()[..] else {
            panic!("{line}")
        };
        assert_eq!(c.prime().map(ToString::to_string).as_deref(), Some(n));
        assert_eq!(c.to_pari().as_deref(), Some(text), "line {}", row.0);
        // `primecertisvalid`'s 1 says little here (`data/README.md`): `isprime` is PARI's word on N.
        assert_eq!((verdict, isprime), ("1", "1"), "line {}", row.0);
        imported(text);
    }
}

#[test]
fn pari_export_cube_with_m_above_1() {
    // Line 10's Theorem 5 certificate with m = 2: still valid, and PARI's text has no m, so it is the frozen one.
    let mut c = special(&SPECIALS[9]);
    let Some(Node::BlsCube { m, .. }) = c.nodes.last_mut() else {
        panic!("{}", c.to_text())
    };
    *m = 2;
    assert!(check(&c));
    let text = EXPORTS
        .lines()
        .nth(9)
        .and_then(|line| line.split('\t').nth(1))
        .expect("line 10");
    assert_eq!(c.to_pari().as_deref(), Some(text));
}

#[test]
fn pari_export_pratt() {
    // p = 44·(2^64 + 13) + 1: the prover's Pratt tree has a factor above 2^64, so the export nests a triple with the
    // `pratt` step's one witness.
    let q = (1u128 << 64) + 13;
    let rezanova_primes::Primality::Prime(c) = rezanova_primes::prove_u128(44 * q + 1, &mut Unmetered) else {
        panic!("p")
    };
    assert!(c.to_text().starts_with("rezanova-primes certificate v1\n"));
    let text = c.to_pari().expect("export");
    // `primecertisvalid` and `isprime` give 1 on it (`data/README.md`).
    assert_eq!(
        text,
        "[811656739243220271677, [2, 11, [18446744073709551629, 2, \
         [18446744073709551629, [2, 7, 658812288346769701]]]]]"
    );
    let again = imported(&text);
    assert_eq!(again.to_pari(), Some(text));
}

#[test]
fn pari_export_word_prime() {
    // Below 2^64 PARI's certificate is N itself, whatever steps ours has: `primecert` prints 65537, not a list.
    for n in [65_537_u64, 16_832_323_814_788_171_061] {
        let text = n.to_string();
        let c = imported(&text);
        assert!(matches!(c.nodes.last(), Some(Node::Pratt { .. })), "{n}");
        assert_eq!(c.to_pari(), Some(text));
    }
    // A listed certificate of a prime below 2^64 comes out bare too.
    assert_eq!(imported("[23, [2, 11]]").to_pari().as_deref(), Some("23"));
}

#[test]
fn pari_export_refuses() {
    let minus = || NMinus1 {
        factors: vec![(big(2), 1), (big(11), 1)],
        witnesses: vec![big(2), big(2)],
        bound: None,
    };
    let plus = || NPlus1 {
        factors: vec![(big(2), 3), (big(3), 1)],
        d: big(5),
        pairs: vec![(BigInt::ONE, BigInt::from(-1)), (BigInt::ONE, BigInt::from(-1))],
        bound: None,
    };
    let one = |node| Certificate { nodes: vec![node] };
    let p = || big(23);
    // PARI's format has no such steps.
    for node in [
        Node::Morrison { p: p(), plus: plus() },
        Node::BlsCubePlus {
            p: p(),
            plus: plus(),
            m: 1,
        },
        Node::BlsCombined {
            p: p(),
            minus: minus(),
            plus: plus(),
            m: 1,
        },
        Node::StrongBases { p: big(43) },
    ] {
        assert_eq!(one(node).to_pari(), None);
    }
    // An invalid certificate, and the empty one.
    assert_eq!(Certificate { nodes: Vec::new() }.to_pari(), None);
    assert_eq!(
        one(Node::Pocklington {
            p: big(25),
            minus: minus()
        })
        .to_pari(),
        None
    );
    assert_eq!(one(Node::Small { p: big(41) }).to_pari().as_deref(), Some("41"));
    // Corollary 3 with F₁ = 2^20 below the cube root of N = 2^20·35184372089731 + 1 > 2^64: our checker accepts, but
    // PARI's format needs F₁ > N^(1/3) and has nowhere to put the bound. The cofactor is a prime above B₁ = 2^16.
    let r = 35_184_372_089_731;
    let rezanova_primes::Primality::Prime(mut c) = prove_u64(r, &mut Unmetered) else {
        panic!("{r}")
    };
    c.nodes = vec![Node::Pocklington {
        p: &(&big(r) * &BigInt::ONE.shl(20)) + &BigInt::ONE,
        minus: NMinus1 {
            factors: vec![(big(2), 20)],
            witnesses: vec![big(3)],
            bound: Some(Bound1 {
                b: 1 << 16,
                r_witness: big(2),
            }),
        },
    }];
    assert!(check(&c));
    assert_eq!(c.to_pari(), None);
}
