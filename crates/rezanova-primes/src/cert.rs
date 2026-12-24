// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Primality certificates and their canonical text form (PRIMES1 §3, `cert.rs`). Whether a certificate proves
//! anything is decided by [`check`](fn@crate::check) alone; nothing here checks the mathematics.
//!
//! **The text form**, exactly:
//! - the first line is `rezanova-primes certificate v1`;
//! - then one line per node: `pratt <p> <a> <q1>^<e1> <q2>^<e2> …`, with the factors in strictly ascending order and
//!   every exponent written, `^1` included; or `small <p>`, which is only ever a certificate's single line;
//! - the nodes in strictly ascending order of p, so each p appears once and the last line names the prime proved;
//! - numbers in decimal with no sign and no leading zero, every p, a and q below 2^128 and every exponent from 1 to
//!   2^32 − 1;
//! - one space between fields, lines separated by `\n`, with no space at the end of a line and no final newline.
//!
//! [`Certificate::from_text`] accepts exactly these texts and [`Certificate::to_text`] writes them, so for every
//! certificate that [`check`](fn@crate::check) accepts, every certificate the provers return among them,
//! `from_text(to_text(c))` is `c` again.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;

use rezanova_bigint::BigInt;

/// The first line of every certificate's text.
const HEADER: &str = "rezanova-primes certificate v1";

/// A primality certificate: proof steps, the last of which names the prime it proves.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Certificate {
    /// The proof steps, in strictly ascending order of the prime each proves.
    pub nodes: Vec<Node>,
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
}

impl Node {
    /// The prime this node claims to prove.
    pub fn prime(&self) -> &BigInt {
        match self {
            Node::Pratt { p, .. } | Node::Small { p } => p,
        }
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
        let mut text = String::from(HEADER);
        // One pass per node, and per factor of each; writing to a `String` cannot fail, so the results are dropped.
        for node in &self.nodes {
            match node {
                Node::Pratt { p, a, factors } => {
                    let _ = write!(text, "\npratt {p} {a}");
                    for (q, e) in factors {
                        let _ = write!(text, " {q}^{e}");
                    }
                }
                Node::Small { p } => {
                    let _ = write!(text, "\nsmall {p}");
                }
            }
        }
        text
    }

    /// Reads a certificate's canonical text form, or `None` for any other text: another header or version, an
    /// unknown tag, a truncated or empty line, a sign, a leading zero, a value of 2^128 or more, an exponent of 0 or of
    /// 2^32 or more, factors or nodes not in strictly ascending order, a `small` line beside another line, no node at
    /// all, extra spaces, `\r`, or a final newline. A text that is read can still fail [`check`](fn@crate::check).
    pub fn from_text(s: &str) -> Option<Certificate> {
        let mut lines = s.split('\n');
        if lines.next()? != HEADER {
            return None;
        }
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
        (!nodes.is_empty() && small_alone).then_some(Certificate { nodes })
    }
}

/// One node line, `pratt <p> <a> <q>^<e> …` or `small <p>`.
fn parse_node(line: &str) -> Option<Node> {
    let mut words = line.split(' ');
    match words.next()? {
        "pratt" => {
            let p = number(words.next()?)?;
            let a = number(words.next()?)?;
            let mut factors: Vec<(BigInt, u32)> = Vec::new();
            // One pass per word of the line.
            for word in words {
                let (q, e) = word.split_once('^')?;
                let (q, e) = (number(q)?, digits(e)?.parse::<u32>().ok()?);
                if e == 0 || factors.last().is_some_and(|(previous, _)| *previous >= q) {
                    return None;
                }
                factors.push((q, e));
            }
            (!factors.is_empty()).then_some(Node::Pratt { p, a, factors })
        }
        "small" => {
            let p = number(words.next()?)?;
            words.next().is_none().then_some(Node::Small { p })
        }
        _ => None,
    }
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
