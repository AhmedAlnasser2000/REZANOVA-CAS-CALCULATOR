// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PARI/GP's N − 1 primality certificates, `primecert(N, 1)` (PARI 2.15.4, `??primecert`).
//!
//! **The format.** A certificate for N is N itself when N < 2^64, or the pair `[N, C]`, where each element of the list
//! C is a prime p of N − 1: bare p when p < 2^64, and the triple `[p, a, <certificate of p>]` above, with
//! a^(N−1) ≡ 1 and (a^((N−1)/p) − 1, N) = 1 (mod N). PARI needs F, the full part of N − 1 in the listed primes, to be
//! above N^(1/3), with the Brillhart–Lehmer–Selfridge square test.
//!
//! **Import** ([`Certificate::from_pari`]). The text gives no witness for a bare prime, so one is searched; each bare
//! prime from 2^16 up is proved by a Pratt tree (the checker proves those below by trial division). The step for N is
//! `pocklington` (BLS Theorem 4, Corollary 1) when F² > N, and otherwise `bls-cube` with m = 1 (Theorem 5), which is
//! PARI's own cube-root criterion. No `strong-bases` step is ever made.
//!
//! **PARI's verdict is not trusted.** For a bare prime of the list, `primecertisvalid` 2.15.4 appears to check no
//! pseudoprime condition: it applies the size bound and the square test, and checks the witness inside a triple, and
//! otherwise accepts essentially any composite of this shape (`tests/data/README.md`).
//!
//! **Export** ([`Certificate::to_pari`]) writes the text as PARI prints it.

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt::Write;

use rezanova_bigint::cost::{self, Cost};
use rezanova_bigint::{BigInt, MontgomeryCtx};

use crate::cert::{Certificate, MAX_PROOF_BITS, NMinus1, Node};
use crate::check::check;
use crate::meter::{Meter, gcd_cost, isqrt_cost, modpow_cost, trial_cost};
use crate::outcome::Primality;
use crate::word::pratt::prove_u64;

/// The decimal length of 2^[`MAX_PROOF_BITS`]: a longer number is refused before anything converts it.
const MAX_DIGITS: usize = 9_865;

/// The most certificates nested in one another, the outermost included. It bounds the recursion of both directions.
const MAX_LEVELS: u32 = 128;

/// The largest witness candidate tried for a bare prime. For a prime N, a candidate fails for p only if it is a p-th
/// power modulo N; a prime that needs a larger one is left undecided.
const LAST_WITNESS: u64 = 1 << 10;

/// Trial divisions the checker makes, at most, for a factor below 2^16.
const LEAF_DIVISIONS: u64 = 254;

/// Bare primes are below 2^`BARE_BITS`, primes with a certificate of their own from there up.
const BARE_BITS: u64 = 64;

/// Factors below 2^`LEAF_BITS` need no node.
const LEAF_BITS: u64 = 16;

impl Certificate {
    /// The certificate as PARI/GP's N − 1 certificate, `primecert(N, 1)`'s format, or `None` if PARI's format cannot
    /// hold it:
    /// - it has a `morrison`, `bls-cube-plus`, `bls-combined` or `strong-bases` step;
    /// - a step's factored part of N − 1 is not above N^(1/3), which PARI's criterion needs (only a step with a bound,
    ///   or `bls-cube` with m > 1, can be such);
    /// - its steps are nested more than 128 deep, which [`Certificate::from_pari`] does not read;
    /// - [`check`](fn@crate::check) does not accept it.
    ///
    /// For N < 2^64 the text is N alone, which is PARI's certificate of such a prime. A bound and an m are not written:
    /// PARI's criterion does not use them.
    pub fn to_pari(&self) -> Option<String> {
        // Every kind is named, so that a new one has to be decided here.
        for node in &self.nodes {
            match node {
                Node::Pratt { .. } | Node::Small { .. } | Node::Pocklington { .. } | Node::BlsCube { .. } => {}
                Node::Morrison { .. }
                | Node::BlsCubePlus { .. }
                | Node::BlsCombined { .. }
                | Node::StrongBases { .. } => return None,
            }
        }
        // A checked certificate has no cycle, and its expansion into a tree is small: the factors a step cites have
        // no more bits together than its prime.
        if !check(self) {
            return None;
        }
        let last = self.nodes.len().checked_sub(1)?;
        let p = self.nodes[last].prime();
        if p.bit_len() <= BARE_BITS {
            return Some(p.to_string());
        }
        let mut text = String::new();
        write_step(&self.nodes, last, 1, &mut text)?;
        Some(text)
    }

    /// The certificate of a PARI/GP N − 1 certificate (`primecert(N, 1)`), or `None` if it is not accepted or not
    /// decided. The text is untrusted: a certificate is returned only if [`check`](fn@crate::check) accepts it and it
    /// proves the N the text names. Every step of the work, the check included, is charged to `m` before it runs.
    ///
    /// `None` covers a text that is not a PARI N − 1 certificate, numbers above 2^[`MAX_PROOF_BITS`], certificates
    /// nested more than 128 deep, a certificate that does not prove its N, a factored part too small for the two
    /// theorems used, a witness above 1024 for a bare prime, and a refused charge.
    pub fn from_pari(s: &str, m: &mut dyn Meter) -> Option<Certificate> {
        let mut parser = Parser {
            rest: s.as_bytes(),
            meter: &mut *m,
        };
        let tree = parser.certificate(1)?;
        if parser.peek().is_some() {
            return None;
        }
        let (n, certificate) = match &tree {
            Tree::Bare(n) => match prove_u64(n.to_u64()?, m) {
                Primality::Prime(c) => (n, c),
                _ => return None,
            },
            Tree::Listed(n, entries) => {
                let mut nodes = BTreeMap::new();
                build(n, entries, &mut nodes, m)?;
                let nodes = nodes.into_values().collect();
                (n, Certificate { nodes })
            }
        };
        charge_check(&certificate, m)?;
        (check(&certificate) && certificate.prime() == Some(n)).then_some(certificate)
    }
}

/// A certificate as the text nests it.
enum Tree {
    /// N alone.
    Bare(BigInt),
    /// `[N, C]`.
    Listed(BigInt, Vec<Entry>),
}

/// One element of the list C: a bare prime, or `[p, a, <certificate of p>]`.
struct Entry {
    p: BigInt,
    proof: Option<(BigInt, Box<Tree>)>,
}

/// A reader of the text. Each call reads past the white space before it.
struct Parser<'a, 'm> {
    rest: &'a [u8],
    meter: &'m mut dyn Meter,
}

impl Parser<'_, '_> {
    /// The next byte that is not white space.
    fn peek(&mut self) -> Option<u8> {
        self.rest = self.rest.trim_ascii_start();
        self.rest.first().copied()
    }

    /// Reads `byte`, if it comes next.
    fn eat(&mut self, byte: u8) -> bool {
        let found = self.peek() == Some(byte);
        if found {
            self.rest = &self.rest[1..];
        }
        found
    }

    fn expect(&mut self, byte: u8) -> Option<()> {
        self.eat(byte).then_some(())
    }

    /// A decimal numeral with no sign and no leading zero, of at most [`MAX_PROOF_BITS`] bits.
    fn number(&mut self) -> Option<BigInt> {
        self.peek()?;
        // At most one byte past the longest numeral is looked at.
        let length = self
            .rest
            .iter()
            .take(MAX_DIGITS + 1)
            .take_while(|b| b.is_ascii_digit())
            .count();
        let (digits, rest) = self.rest.split_at(length);
        if length == 0 || length > MAX_DIGITS || (length > 1 && digits[0] == b'0') {
            return None;
        }
        self.meter.charge(cost::from_decimal(length as u64)).ok()?;
        self.rest = rest;
        let value: BigInt = core::str::from_utf8(digits).ok()?.parse().ok()?;
        (value.bit_len() <= u64::from(MAX_PROOF_BITS)).then_some(value)
    }

    /// The certificate at depth `level`, from 1.
    fn certificate(&mut self, level: u32) -> Option<Tree> {
        if level > MAX_LEVELS {
            return None;
        }
        if !self.eat(b'[') {
            return Some(Tree::Bare(self.number()?));
        }
        let n = self.number()?;
        self.expect(b',')?;
        self.expect(b'[')?;
        let mut entries = Vec::new();
        loop {
            // N − 1 has fewer distinct primes than N has bits.
            if entries.len() as u64 >= n.bit_len() {
                return None;
            }
            entries.push(self.entry(level)?);
            if !self.eat(b',') {
                break;
            }
        }
        self.expect(b']')?;
        self.expect(b']')?;
        Some(Tree::Listed(n, entries))
    }

    /// One element of the list of the certificate at depth `level`.
    fn entry(&mut self, level: u32) -> Option<Entry> {
        if !self.eat(b'[') {
            let p = self.number()?;
            return Some(Entry { p, proof: None });
        }
        let p = self.number()?;
        self.expect(b',')?;
        let a = self.number()?;
        self.expect(b',')?;
        let tree = self.certificate(level + 1)?;
        self.expect(b']')?;
        Some(Entry {
            p,
            proof: Some((a, Box::new(tree))),
        })
    }
}

/// Adds to `nodes` the N − 1 step for `n` with the listed primes, and before it the steps of those primes that are not
/// there yet. `None` if no step can be made. Whether the steps are valid is the checker's decision.
///
/// The recursion is as deep as the text's nesting, at most [`MAX_LEVELS`]; each listed prime is below `n`.
fn build(n: &BigInt, entries: &[Entry], nodes: &mut BTreeMap<BigInt, Node>, m: &mut dyn Meter) -> Option<()> {
    if !n.is_odd() || n.is_negative() || n.is_one() {
        return None;
    }
    let n_minus_1 = n - &BigInt::ONE;
    let mut sorted: Vec<&Entry> = entries.iter().collect();
    sorted.sort_by(|x, y| x.p.cmp(&y.p));
    if sorted.windows(2).any(|w| w[0].p == w[1].p) {
        return None;
    }
    // N − 1 = F₁R₁: divide each listed prime out.
    let mut r1 = n_minus_1.clone();
    let mut factors = Vec::with_capacity(sorted.len());
    for entry in &sorted {
        let p = &entry.p;
        if *p <= BigInt::ONE || p >= n || entry.proof.is_some() != (p.bit_len() > BARE_BITS) {
            return None;
        }
        // Each pass but the last takes a factor of at least 2 from r1.
        let mut exponent = 0u32;
        loop {
            m.charge(cost::div_rem(&r1, p)).ok()?;
            let Some(quotient) = r1.div_exact(p) else {
                break;
            };
            r1 = quotient;
            exponent += 1;
        }
        if exponent == 0 {
            return None;
        }
        factors.push((p.clone(), exponent));
    }
    let mut witnesses = Vec::with_capacity(sorted.len());
    for entry in &sorted {
        let p = &entry.p;
        match &entry.proof {
            Some((a, tree)) => {
                let Tree::Listed(named, listed) = tree.as_ref() else {
                    return None;
                };
                if named != p {
                    return None;
                }
                if !nodes.contains_key(p) {
                    build(p, listed, nodes, m)?;
                }
                witnesses.push(a.clone());
            }
            None => {
                if p.bit_len() > LEAF_BITS && !nodes.contains_key(p) {
                    let Primality::Prime(c) = prove_u64(p.to_u64()?, m) else {
                        return None;
                    };
                    for node in c.nodes {
                        nodes.entry(node.prime().clone()).or_insert(node);
                    }
                }
                witnesses.push(witness(n, p, m)?);
            }
        }
    }
    m.charge(cost::div_rem(&n_minus_1, &r1)).ok()?;
    let f1 = n_minus_1.div_exact(&r1)?;
    m.charge(cost::mul(&f1, &f1)).ok()?;
    let above_root = f1.square() > *n;
    let minus = NMinus1 {
        factors,
        witnesses,
        bound: None,
    };
    let p = n.clone();
    let node = if above_root {
        Node::Pocklington { p, minus }
    } else {
        Node::BlsCube { p, minus, m: 1 }
    };
    nodes.insert(n.clone(), node);
    Some(())
}

/// The smallest a from 2 to [`LAST_WITNESS`], a < N − 1, with a^(N−1) ≡ 1 and (a^((N−1)/q) − 1, N) = 1 (mod N), for q
/// dividing N − 1; N odd. `None` if there is none in that range, if N is shown composite, or if a charge is refused.
fn witness(n: &BigInt, q: &BigInt, m: &mut dyn Meter) -> Option<BigInt> {
    let n_minus_1 = n - &BigInt::ONE;
    m.charge(cost::div_rem(&n_minus_1, q)).ok()?;
    let e = n_minus_1.div_exact(q)?;
    m.charge(montgomery_cost(n)).ok()?;
    let ctx = MontgomeryCtx::new(n)?;
    // At most LAST_WITNESS − 1 candidates.
    for a in (2..=LAST_WITNESS).map(BigInt::from).take_while(|a| *a < n_minus_1) {
        m.charge(modpow_cost(&e, n)).ok()?;
        let x = ctx.mod_pow(&a, &e)?;
        m.charge(modpow_cost(q, n)).ok()?;
        if !ctx.mod_pow(&x, q)?.is_one() {
            return None;
        }
        // x = 1: a is a q-th power, the next one may not be.
        if x.is_one() {
            continue;
        }
        m.charge(gcd_cost(n, n)).ok()?;
        // Another common divisor of x − 1 and N is a proper factor of N.
        return (&x - &BigInt::ONE).gcd(n).is_one().then_some(a);
    }
    None
}

/// The cost of [`MontgomeryCtx::new`] modulo `n`, of w words: its two divisions, of at most 2w + 1 words by w.
fn montgomery_cost(n: &BigInt) -> Cost {
    let w = cost::words(n);
    Cost {
        work: w.saturating_add(2).saturating_mul(w).saturating_mul(2),
        words: w.saturating_mul(2).saturating_add(3),
    }
}

/// Charges for [`check`](fn@crate::check), which is unmetered, before it runs: an upper bound, in bigint's figures, on
/// the work it does on a certificate that import builds.
///
/// It mirrors the checker's `pratt_node`, `minus_step` (with `cube_theorem`), `factored_part` and `psp_coprime`
/// (`check.rs`), and **they must change together**. Additions, shifts and comparisons are left out: each is linear in
/// p's size, beside products that are quadratic. `None`, as for a refused charge, for a step import does not make.
fn charge_check(c: &Certificate, m: &mut dyn Meter) -> Option<()> {
    for node in &c.nodes {
        // `contexts`: the Montgomery setups; `theorem`: what the step does once, beside its factors.
        let (p, factors, contexts, theorem) = match node {
            // `BigInt::mod_pow` sets one up for a^(p−1) and for each factor.
            Node::Pratt { p, factors, .. } => (p, factors, factors.len() as u64 + 1, [None, None]),
            // Import makes no bound, whose trial division of R₁ is not counted here.
            Node::Pocklington { p, minus } if minus.bound.is_none() => {
                // F₁² > N.
                (p, &minus.factors, 1, [Some(cost::mul(p, p)), None])
            }
            Node::BlsCube { p, minus, m: 1 } if minus.bound.is_none() => {
                // Theorem 5: a division, five products and the square root of r² − 8s < 4N. m = 1 has no λ test.
                let product = cost::mul(p, p);
                let products = Cost {
                    work: product.work.saturating_mul(6),
                    words: product.words,
                };
                (p, &minus.factors, 1, [Some(products), Some(isqrt_cost(&p.shl(2)))])
            }
            // Its trial division is a few hundred word operations.
            Node::Small { .. } => continue,
            Node::Pocklington { .. }
            | Node::BlsCube { .. }
            | Node::Morrison { .. }
            | Node::BlsCubePlus { .. }
            | Node::BlsCombined { .. }
            | Node::StrongBases { .. } => return None,
        };
        // A product of numbers of at most p's size, and so a bound on any division of one of them by another, whose
        // figure is (quotient words)·(divisor words).
        let product = cost::mul(p, p);
        // (F₁, R₁) = 1 and F₁R₁ = N − 1.
        m.charge(gcd_cost(p, p)).ok()?;
        m.charge(product).ok()?;
        for _ in 0..contexts {
            m.charge(montgomery_cost(p)).ok()?;
        }
        for cost in theorem.into_iter().flatten() {
            m.charge(cost).ok()?;
        }
        // Pratt's a^(p−1) ≡ 1.
        m.charge(modpow_cost(p, p)).ok()?;
        for (q, e) in factors {
            // `factored_part`: q's trial division, q^e and the running product.
            if q.bit_len() <= LEAF_BITS {
                m.charge(trial_cost(q, LEAF_DIVISIONS)).ok()?;
            }
            m.charge(cost::pow(q, u64::from(*e))).ok()?;
            m.charge(product).ok()?;
            // `psp_coprime` (or `pratt_node`'s power): (p − 1)/q, the two powers and the gcd.
            m.charge(cost::div_rem(p, q)).ok()?;
            // (p − 1)/q has at most bits(p) − bits(q) + 1 bits: p >> (bits(q) − 1) is that long.
            m.charge(modpow_cost(&p.shr_floor(q.bit_len().saturating_sub(1)), p))
                .ok()?;
            m.charge(modpow_cost(q, p)).ok()?;
            m.charge(gcd_cost(p, p)).ok()?;
        }
    }
    Some(())
}

/// Writes `[p, […]]` for the step `nodes[i]`, at depth `level`; `nodes` is a certificate that the checker accepted.
/// `None` if the format cannot hold it.
fn write_step(nodes: &[Node], i: usize, level: u32, text: &mut String) -> Option<()> {
    if level > MAX_LEVELS {
        return None;
    }
    let (p, factors, witnesses): (_, _, &[BigInt]) = match &nodes[i] {
        Node::Pratt { p, a, factors } => (p, factors, core::slice::from_ref(a)),
        Node::Pocklington { p, minus } | Node::BlsCube { p, minus, .. } => (p, &minus.factors, &minus.witnesses),
        Node::Small { .. }
        | Node::Morrison { .. }
        | Node::BlsCubePlus { .. }
        | Node::BlsCombined { .. }
        | Node::StrongBases { .. } => return None,
    };
    // PARI's criterion: F > N^(1/3).
    let f = factors.iter().fold(BigInt::ONE, |f, (q, e)| &f * &q.pow(u64::from(*e)));
    if f.pow(3) <= *p {
        return None;
    }
    write!(text, "[{p}, [").ok()?;
    for (k, (q, _)) in factors.iter().enumerate() {
        if k > 0 {
            text.push_str(", ");
        }
        if q.bit_len() <= BARE_BITS {
            write!(text, "{q}").ok()?;
        } else {
            // A `pratt` step has one witness for all its factors.
            let a = witnesses.get(k).or_else(|| witnesses.first())?;
            let j = nodes[..i].binary_search_by(|node| node.prime().cmp(q)).ok()?;
            write!(text, "[{q}, {a}, ").ok()?;
            write_step(nodes, j, level + 1, text)?;
            text.push(']');
        }
    }
    text.push_str("]]");
    Some(())
}
