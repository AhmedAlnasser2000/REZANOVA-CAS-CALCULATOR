// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Primality certificates and their canonical text form (PRIMES1 §3, `cert.rs`). Whether a certificate proves
//! anything is decided by [`check`](fn@crate::check) alone; nothing here checks the mathematics.
//!
//! **The text form**, exactly:
//! - the first line is `rezanova-primes certificate v2` if any step is a version 2 step, and
//!   `rezanova-primes certificate v1` otherwise;
//! - then one line per node. Version 1's are `pratt <p> <a> <q1>^<e1> <q2>^<e2> …` and `small <p>`, which is only ever
//!   a certificate's single line. Version 2's are:
//!
//!   ```text
//!   pocklington <p> f <q>^<e> … w <a> … [b <B1> <aR>]
//!   bls-cube <p> m <m> f <q>^<e> … w <a> … [b <B1> <aR>]
//!   morrison <p> f <q>^<e> … d <D> l <P>,<Q> … [b <B2> <P>,<Q>]
//!   bls-cube-plus <p> m <m> f <q>^<e> … d <D> l <P>,<Q> … [b <B2> <P>,<Q>]
//!   bls-combined <p> m <m> f <q>^<e> … w <a> … b <B1> <aR> f <q>^<e> … d <D> l <P>,<Q> … b <B2> <P>,<Q>
//!   strong-bases <p>
//!   ```
//!
//!   where `[…]` is optional, and each `w` and `l` section has one entry per factor of the `f` section before it;
//! - the factors of each `f` section in strictly ascending order, at least one, and every exponent written, `^1`
//!   included;
//! - the nodes in strictly ascending order of p, so each p appears once and the last line names the prime proved;
//! - numbers in decimal with no leading zero; D, P and Q may have a leading `-`, but there is no `-0`, and no other
//!   number has a sign. Every exponent is from 1 to 2^32 − 1, and every m and B below 2^32. The numbers of `pratt` and
//!   `small` lines are below 2^128. In a version 2 step, p has at most [`MAX_PROOF_BITS`] bits, and no number has more
//!   than 9,865 digits, the length of 2^32768;
//! - one space between fields, lines separated by `\n`, with no space at the end of a line and no final newline.
//!
//! [`Certificate::from_text`] accepts exactly these texts and [`Certificate::to_text`] writes them, so for every
//! certificate that [`check`](fn@crate::check) accepts, every certificate the provers return among them,
//! `from_text(to_text(c))` is `c` again.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;
use core::iter::Peekable;
use core::str::Split;

use rezanova_bigint::BigInt;

/// The first line of the text of a certificate with version 1 steps only.
const HEADER_V1: &str = "rezanova-primes certificate v1";

/// The first line of the text of a certificate with a version 2 step.
const HEADER_V2: &str = "rezanova-primes certificate v2";

/// The most bits the p of a version 2 step may have.
pub const MAX_PROOF_BITS: u32 = 1 << 15;

/// The decimal length of 2^[`MAX_PROOF_BITS`]. No number of a valid version 2 step is larger than its p, so a longer
/// token is refused before anything converts it.
const MAX_DIGITS: usize = 9_865;

// `MAX_DIGITS` is written for this limit; changing either alone fails the build.
const _: () = assert!(MAX_PROOF_BITS == 1 << 15);

/// A primality certificate: proof steps, the last of which names the prime it proves.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Certificate {
    /// The proof steps, in strictly ascending order of the prime each proves.
    pub nodes: Vec<Node>,
}

/// What an N − 1 step knows about N − 1 = F₁R₁, F₁ the factored part (BLS 1975).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct NMinus1 {
    /// F₁ as (prime, exponent) pairs in ascending order.
    pub factors: Vec<(BigInt, u32)>,
    /// Condition (I)'s bases: `witnesses[i]` belongs to `factors[i]`.
    pub witnesses: Vec<BigInt>,
    /// The bound on R₁'s prime factors, for the forms that use one.
    pub bound: Option<Bound1>,
}

/// A bound on the prime factors of R₁.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Bound1 {
    /// B₁: R₁ has no prime factor below it.
    pub b: u32,
    /// Condition (II)'s base for R₁.
    pub r_witness: BigInt,
}

/// What an N + 1 step knows about N + 1 = F₂R₂, F₂ the factored part (BLS 1975, Morrison 1975).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct NPlus1 {
    /// F₂ as (prime, exponent) pairs in ascending order.
    pub factors: Vec<(BigInt, u32)>,
    /// The discriminant D that every Lucas pair of the step has.
    pub d: BigInt,
    /// Condition (III)'s Lucas pairs (P, Q): `pairs[i]` belongs to `factors[i]`.
    pub pairs: Vec<(BigInt, BigInt)>,
    /// The bound on R₂'s prime factors, for the forms that use one.
    pub bound: Option<Bound2>,
}

/// A bound on the prime factors of R₂.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Bound2 {
    /// B₂: R₂ has no prime factor below it.
    pub b: u32,
    /// Condition (IV)'s Lucas pair (P, Q) for R₂.
    pub r_pair: (BigInt, BigInt),
}

/// One proof step.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Node {
    /// Lucas's theorem, as Pratt's certificates use it: if p − 1 = ∏ qᵢ^eᵢ with every qᵢ prime, a^(p−1) ≡ 1 and
    /// a^((p−1)/qᵢ) ≢ 1 (mod p) for every i, then a has order p − 1 modulo p, so p is prime.
    Pratt {
        /// The prime the step proves.
        p: BigInt,
        /// The witness, an element of order p − 1.
        a: BigInt,
        /// p − 1 as (prime, exponent) pairs in ascending order; each prime is below 2^16 or proved by an earlier node.
        factors: Vec<(BigInt, u32)>,
    },
    /// A prime below 2^16, which the checker proves by trial division. Only ever a certificate's single node: inside a
    /// tree, primes below 2^16 are plain factors.
    Small {
        /// The prime.
        p: BigInt,
    },
    /// BLS Theorem 4 with Corollary 1, or with Corollary 3 when there is a bound.
    Pocklington {
        /// The prime the step proves.
        p: BigInt,
        /// The N − 1 data.
        minus: NMinus1,
    },
    /// BLS Theorem 5, or Theorem 7 when there is a bound.
    BlsCube {
        /// The prime the step proves.
        p: BigInt,
        /// The N − 1 data.
        minus: NMinus1,
        /// The theorem's parameter m.
        m: u32,
    },
    /// Morrison's theorem (BLS Theorem 16) with BLS Corollary 8, or with Corollary 10 when there is a bound.
    Morrison {
        /// The prime the step proves.
        p: BigInt,
        /// The N + 1 data.
        plus: NPlus1,
    },
    /// BLS Theorem 17, or Theorem 19 when there is a bound.
    BlsCubePlus {
        /// The prime the step proves.
        p: BigInt,
        /// The N + 1 data.
        plus: NPlus1,
        /// The theorem's parameter m.
        m: u32,
    },
    /// BLS Theorem 20, which uses both sides and requires both bounds.
    BlsCombined {
        /// The prime the step proves.
        p: BigInt,
        /// The N − 1 data.
        minus: NMinus1,
        /// The N + 1 data.
        plus: NPlus1,
        /// The theorem's parameter m.
        m: u32,
    },
    /// Thirteen strong tests, to the prime bases 2 to 41: an odd p with 41 < p < ψ13 =
    /// 3,317,044,064,679,887,385,961,981 that is a strong probable prime to each of them is prime (J. Sorenson and
    /// J. Webster, "Strong pseudoprimes to twelve prime bases", Math. Comp. 86, 2017, Theorem 1.1). That theorem rests
    /// on a published exhaustive computation, not on an argument the checker can repeat.
    ///
    /// Neither PARI's nor Primo's certificate format can express this step, so the conversions to them give `None`
    /// for a certificate that holds one.
    StrongBases {
        /// The prime the step proves.
        p: BigInt,
    },
}

impl Node {
    /// The prime this node claims to prove.
    pub fn prime(&self) -> &BigInt {
        match self {
            Node::Pratt { p, .. }
            | Node::Small { p }
            | Node::Pocklington { p, .. }
            | Node::BlsCube { p, .. }
            | Node::Morrison { p, .. }
            | Node::BlsCubePlus { p, .. }
            | Node::BlsCombined { p, .. }
            | Node::StrongBases { p } => p,
        }
    }

    /// Whether the step is one that version 1 has.
    fn is_v1(&self) -> bool {
        matches!(self, Node::Pratt { .. } | Node::Small { .. })
    }
}

impl Certificate {
    /// The prime the certificate claims to prove: its last node's. `None` if it has no nodes. The claim is not checked
    /// here (see [`check`](fn@crate::check)).
    pub fn prime(&self) -> Option<&BigInt> {
        self.nodes.last().map(Node::prime)
    }

    /// The canonical text form (see the module documentation). Every certificate has a text; one that does not keep
    /// the form's rules (an unsorted list, a negative number) gets a text that [`Certificate::from_text`] refuses.
    pub fn to_text(&self) -> String {
        let v1 = self.nodes.iter().all(Node::is_v1);
        let mut text = String::from(if v1 { HEADER_V1 } else { HEADER_V2 });
        // One pass per node, and per entry of its lists; writing to a `String` cannot fail, so the results are dropped.
        for node in &self.nodes {
            match node {
                Node::Pratt { p, a, factors } => {
                    let _ = write!(text, "\npratt {p} {a}");
                    write_factors(&mut text, factors);
                }
                Node::Small { p } => {
                    let _ = write!(text, "\nsmall {p}");
                }
                Node::Pocklington { p, minus } => {
                    let _ = write!(text, "\npocklington {p}");
                    write_minus(&mut text, minus);
                }
                Node::BlsCube { p, minus, m } => {
                    let _ = write!(text, "\nbls-cube {p} m {m}");
                    write_minus(&mut text, minus);
                }
                Node::Morrison { p, plus } => {
                    let _ = write!(text, "\nmorrison {p}");
                    write_plus(&mut text, plus);
                }
                Node::BlsCubePlus { p, plus, m } => {
                    let _ = write!(text, "\nbls-cube-plus {p} m {m}");
                    write_plus(&mut text, plus);
                }
                Node::BlsCombined { p, minus, plus, m } => {
                    let _ = write!(text, "\nbls-combined {p} m {m}");
                    write_minus(&mut text, minus);
                    write_plus(&mut text, plus);
                }
                Node::StrongBases { p } => {
                    let _ = write!(text, "\nstrong-bases {p}");
                }
            }
        }
        text
    }

    /// Reads a certificate's canonical text form, or `None` for any other text: another header or version, an unknown
    /// tag, a truncated or empty line, a missing section, a count of witnesses or pairs that differs from the count of
    /// factors, a sign where the form has none, `-0`, a leading zero, a number past its limit (see the module
    /// documentation), an exponent of 0, factors or nodes not in strictly ascending order, a `small` line beside
    /// another line, a header that does not match the steps, no node at all, extra spaces, `\r`, or a final newline. A
    /// text that is read can still fail [`check`](fn@crate::check).
    pub fn from_text(s: &str) -> Option<Certificate> {
        let mut lines = s.split('\n');
        let v1 = match lines.next()? {
            HEADER_V1 => true,
            HEADER_V2 => false,
            _ => return None,
        };
        let mut nodes: Vec<Node> = Vec::new();
        // One pass per line of the text.
        for line in lines {
            let node = parse_node(line)?;
            if nodes.last().is_some_and(|last| last.prime() >= node.prime()) {
                return None;
            }
            nodes.push(node);
        }
        let small_alone = nodes.len() == 1 || !nodes.iter().any(|node| matches!(node, Node::Small { .. }));
        // The header is the one `to_text` writes; this also refuses a text with no node under the second header.
        let header_fits = v1 == nodes.iter().all(Node::is_v1);
        (!nodes.is_empty() && small_alone && header_fits).then_some(Certificate { nodes })
    }
}

/// ` <q>^<e>` for each factor.
fn write_factors(text: &mut String, factors: &[(BigInt, u32)]) {
    for (q, e) in factors {
        let _ = write!(text, " {q}^{e}");
    }
}

/// ` f … w … [b <B1> <aR>]`.
fn write_minus(text: &mut String, minus: &NMinus1) {
    text.push_str(" f");
    write_factors(text, &minus.factors);
    text.push_str(" w");
    for a in &minus.witnesses {
        let _ = write!(text, " {a}");
    }
    if let Some(Bound1 { b, r_witness }) = &minus.bound {
        let _ = write!(text, " b {b} {r_witness}");
    }
}

/// ` f … d <D> l … [b <B2> <P>,<Q>]`.
fn write_plus(text: &mut String, plus: &NPlus1) {
    text.push_str(" f");
    write_factors(text, &plus.factors);
    let _ = write!(text, " d {} l", plus.d);
    for (p, q) in &plus.pairs {
        let _ = write!(text, " {p},{q}");
    }
    if let Some(Bound2 { b, r_pair: (p, q) }) = &plus.bound {
        let _ = write!(text, " b {b} {p},{q}");
    }
}

/// A line's words, split at single spaces. An empty word, from a doubled or trailing space, is no number and no
/// keyword, so every parser below refuses it.
type Words<'a> = Peekable<Split<'a, char>>;

/// One node line.
fn parse_node(line: &str) -> Option<Node> {
    let mut words = line.split(' ').peekable();
    let tag = words.next()?;
    let node = match tag {
        "pratt" => {
            let p = number(words.next()?)?;
            let a = number(words.next()?)?;
            // A `pratt` line's factors are the rest of the line, each below 2^128.
            let factors = parse_factors(&mut words, number)?;
            Node::Pratt { p, a, factors }
        }
        "small" => Node::Small {
            p: number(words.next()?)?,
        },
        "pocklington" => Node::Pocklington {
            p: step_p(words.next()?)?,
            minus: parse_minus(&mut words)?,
        },
        "bls-cube" => {
            let p = step_p(words.next()?)?;
            let m = parse_m(&mut words)?;
            let minus = parse_minus(&mut words)?;
            Node::BlsCube { p, minus, m }
        }
        "morrison" => Node::Morrison {
            p: step_p(words.next()?)?,
            plus: parse_plus(&mut words)?,
        },
        "bls-cube-plus" => {
            let p = step_p(words.next()?)?;
            let m = parse_m(&mut words)?;
            let plus = parse_plus(&mut words)?;
            Node::BlsCubePlus { p, plus, m }
        }
        "bls-combined" => {
            let p = step_p(words.next()?)?;
            let m = parse_m(&mut words)?;
            let minus = parse_minus(&mut words)?;
            let plus = parse_plus(&mut words)?;
            if minus.bound.is_none() || plus.bound.is_none() {
                return None;
            }
            Node::BlsCombined { p, minus, plus, m }
        }
        "strong-bases" => Node::StrongBases {
            p: step_p(words.next()?)?,
        },
        _ => return None,
    };
    words.next().is_none().then_some(node)
}

/// The word `keyword`.
fn expect(words: &mut Words, keyword: &str) -> Option<()> {
    (words.next()? == keyword).then_some(())
}

/// `m <m>`.
fn parse_m(words: &mut Words) -> Option<u32> {
    expect(words, "m")?;
    word32(words.next()?)
}

/// The words with a `^` that come next, as factors: at least one, in strictly ascending order, each q read by `read`
/// and each exponent at least 1.
fn parse_factors(words: &mut Words, read: fn(&str) -> Option<BigInt>) -> Option<Vec<(BigInt, u32)>> {
    let mut factors: Vec<(BigInt, u32)> = Vec::new();
    // One pass per word of the line.
    while let Some(word) = words.next_if(|word| word.contains('^')) {
        let (q, e) = word.split_once('^')?;
        let (q, e) = (read(q)?, word32(e)?);
        if e == 0 || factors.last().is_some_and(|(previous, _)| *previous >= q) {
            return None;
        }
        factors.push((q, e));
    }
    (!factors.is_empty()).then_some(factors)
}

/// `f … w … [b <B1> <aR>]`.
fn parse_minus(words: &mut Words) -> Option<NMinus1> {
    expect(words, "f")?;
    let factors = parse_factors(words, natural)?;
    expect(words, "w")?;
    // One witness per factor; a missing one ends the reading, and an extra one is left for the caller to refuse.
    let witnesses = factors
        .iter()
        .map(|_| natural(words.next()?))
        .collect::<Option<Vec<_>>>()?;
    let bound = match words.next_if_eq(&"b") {
        Some(_) => Some(Bound1 {
            b: word32(words.next()?)?,
            r_witness: natural(words.next()?)?,
        }),
        None => None,
    };
    Some(NMinus1 {
        factors,
        witnesses,
        bound,
    })
}

/// `f … d <D> l … [b <B2> <P>,<Q>]`.
fn parse_plus(words: &mut Words) -> Option<NPlus1> {
    expect(words, "f")?;
    let factors = parse_factors(words, natural)?;
    expect(words, "d")?;
    let d = integer(words.next()?)?;
    expect(words, "l")?;
    // One pair per factor, as for the witnesses.
    let pairs = factors
        .iter()
        .map(|_| pair(words.next()?))
        .collect::<Option<Vec<_>>>()?;
    let bound = match words.next_if_eq(&"b") {
        Some(_) => Some(Bound2 {
            b: word32(words.next()?)?,
            r_pair: pair(words.next()?)?,
        }),
        None => None,
    };
    Some(NPlus1 {
        factors,
        d,
        pairs,
        bound,
    })
}

/// The word, if it is a decimal numeral with no sign and no leading zero.
fn digits(word: &str) -> Option<&str> {
    let canonical = word == "0" || !word.starts_with('0');
    (!word.is_empty() && canonical && word.bytes().all(|b| b.is_ascii_digit())).then_some(word)
}

/// A canonical decimal numeral below 2^128.
fn number(word: &str) -> Option<BigInt> {
    digits(word)?.parse::<u128>().ok().map(BigInt::from)
}

/// A canonical decimal numeral below 2^32.
fn word32(word: &str) -> Option<u32> {
    digits(word)?.parse().ok()
}

/// A canonical decimal numeral of at most `MAX_DIGITS` digits.
fn natural(word: &str) -> Option<BigInt> {
    if word.len() > MAX_DIGITS {
        return None;
    }
    digits(word)?.parse().ok()
}

/// The p of a version 2 step: a canonical decimal numeral of at most `MAX_PROOF_BITS` bits.
fn step_p(word: &str) -> Option<BigInt> {
    natural(word).filter(|p| p.bit_len() <= u64::from(MAX_PROOF_BITS))
}

/// As [`natural`], with a `-` before it if the value is negative; the `-` does not count against `MAX_DIGITS`.
fn integer(word: &str) -> Option<BigInt> {
    let magnitude = word.strip_prefix('-');
    if magnitude == Some("0") {
        return None;
    }
    let value = natural(magnitude.unwrap_or(word))?;
    Some(if magnitude.is_some() {
        &BigInt::ZERO - &value
    } else {
        value
    })
}

/// `<P>,<Q>`.
fn pair(word: &str) -> Option<(BigInt, BigInt)> {
    let (p, q) = word.split_once(',')?;
    Some((integer(p)?, integer(q)?))
}
