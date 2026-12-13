// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The wire primitives of Rust's proof formats: canonical by construction, and decoded within bounds.
//!
//! - **Counts and lengths:** minimal LEB128 varints.
//! - **Integers:** a sign byte (0 or 1), a varint length, then the magnitude's little-endian bytes, minimal (the
//!   last byte nonzero). Zero is sign 0 with length 0.
//! - **Rationals:** the numerator, then the positive denominator; reduced.
//! - **Polynomials:** a count, then the coefficients from low to high; trimmed (the last coefficient nonzero).
//!   Nested polynomials and polynomials over Q(x) are written the same way.
//! - **Fractions in Q(x):** the numerator, then the denominator, in canonical form (coprime, monic denominator).
//! - **Elements of Q(x)(t)** (PORT2): the numerator, then the denominator, polynomials in t over Q(x), in canonical
//!   form; polynomials over Q(x)(t) as above.
//! - **Text** (PORT2, a condition's path): a varint length, then UTF-8 bytes.
//!
//! The reader rejects every non-canonical form, so one value has exactly one encoding.

use alloc::string::String;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::admission::{FirstElement, FirstField};
use crate::execution::{Code, Ctx, Res, demand};
use crate::field::RationalField;
use crate::normalize::QFraction;
use crate::poly::{Poly, PolyRing};
use crate::rational::Rational;
use crate::rational_function::FractionField;

/// The decoding bounds of a saved proof (the TypeScript kernel's `MAX_INTEGRATION_ARTIFACT_BYTES` and
/// `INTEGRATION_BOUNDS`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounds {
    /// The most bytes a proof may have.
    pub bytes: usize,
    /// The most values (integers, rationals, polynomials, fractions) it may hold.
    pub nodes: u64,
    /// The deepest nesting it may have.
    pub depth: u32,
}

/// Today's bounds: 16 MiB, 100,000 values, depth 64.
pub const DEFAULT_BOUNDS: Bounds = Bounds {
    bytes: 16 * 1024 * 1024,
    nodes: 100_000,
    depth: 64,
};

/// Writes canonical values.
#[derive(Default)]
pub struct Writer {
    /// The bytes so far.
    pub bytes: Vec<u8>,
}

impl Writer {
    /// Raw bytes (headers).
    pub fn raw(&mut self, bytes: &[u8]) {
        self.bytes.extend_from_slice(bytes);
    }
    /// A minimal varint.
    pub fn varint(&mut self, mut n: u64) {
        loop {
            let low = (n & 0x7f) as u8;
            n >>= 7;
            if n == 0 {
                self.bytes.push(low);
                return;
            }
            self.bytes.push(low | 0x80);
        }
    }
    /// An integer.
    pub fn integer(&mut self, n: &BigInt) {
        let (negative, magnitude) = n.to_le_bytes();
        self.bytes.push(u8::from(negative));
        self.varint(magnitude.len() as u64);
        self.bytes.extend_from_slice(&magnitude);
    }
    /// A rational.
    pub fn rational(&mut self, q: &Rational) {
        self.integer(q.numerator());
        self.integer(q.denominator());
    }
    /// A polynomial over Q.
    pub fn poly(&mut self, p: &Poly<Rational>) {
        self.varint(p.coefficients().len() as u64);
        for c in p.coefficients() {
            self.rational(c);
        }
    }
    /// A polynomial over Q[a].
    pub fn poly2(&mut self, p: &Poly<Poly<Rational>>) {
        self.varint(p.coefficients().len() as u64);
        for c in p.coefficients() {
            self.poly(c);
        }
    }
    /// A fraction in Q(x).
    pub fn fraction(&mut self, f: &QFraction) {
        self.poly(f.numerator());
        self.poly(f.denominator());
    }
    /// A polynomial over Q(x).
    pub fn fraction_poly(&mut self, p: &Poly<QFraction>) {
        self.varint(p.coefficients().len() as u64);
        for c in p.coefficients() {
            self.fraction(c);
        }
    }

    /// A polynomial over Q(x)[z] (the residue resultant's chain).
    pub fn fraction_poly2(&mut self, p: &Poly<Poly<QFraction>>) {
        self.varint(p.coefficients().len() as u64);
        for c in p.coefficients() {
            self.fraction_poly(c);
        }
    }

    /// An element of Q(x)(t).
    pub fn exp(&mut self, e: &FirstElement) {
        self.fraction_poly(e.numerator());
        self.fraction_poly(e.denominator());
    }

    /// A polynomial over Q(x)(t).
    pub fn exp_poly(&mut self, p: &Poly<FirstElement>) {
        self.varint(p.coefficients().len() as u64);
        for c in p.coefficients() {
            self.exp(c);
        }
    }

    /// UTF-8 text.
    pub fn text(&mut self, t: &str) {
        self.varint(t.len() as u64);
        self.raw(t.as_bytes());
    }
}

/// Reads canonical values within bounds, charging the context as it goes.
pub struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
    nodes: u64,
    depth: u32,
    bounds: Bounds,
}

fn invalid(reason: &str) -> crate::execution::Error {
    crate::execution::Error {
        code: Code::InvalidInput,
        reason: reason.into(),
    }
}

impl<'a> Reader<'a> {
    /// A reader over `bytes`; fails when they exceed the byte bound.
    pub fn new(bytes: &'a [u8], bounds: Bounds) -> Res<Reader<'a>> {
        demand(
            bytes.len() <= bounds.bytes,
            Code::InvalidInput,
            "proof exceeds its byte bound",
        )?;
        Ok(Reader {
            bytes,
            at: 0,
            nodes: 0,
            depth: 0,
            bounds,
        })
    }

    fn remaining(&self) -> usize {
        self.bytes.len() - self.at
    }

    fn node(&mut self) -> Res<()> {
        self.nodes += 1;
        demand(
            self.nodes <= self.bounds.nodes,
            Code::InvalidInput,
            "proof exceeds its value bound",
        )
    }

    fn enter(&mut self) -> Res<()> {
        self.depth += 1;
        demand(
            self.depth <= self.bounds.depth,
            Code::InvalidInput,
            "proof exceeds its depth bound",
        )
    }

    fn leave(&mut self) {
        self.depth -= 1;
    }

    /// `n` raw bytes.
    pub fn raw(&mut self, ctx: &mut Ctx, n: usize) -> Res<&'a [u8]> {
        demand(n <= self.remaining(), Code::InvalidInput, "truncated proof")?;
        ctx.tick(n as u64)?;
        let out = &self.bytes[self.at..self.at + n];
        self.at += n;
        Ok(out)
    }

    fn byte(&mut self, ctx: &mut Ctx) -> Res<u8> {
        Ok(self.raw(ctx, 1)?[0])
    }

    /// A minimal varint.
    pub fn varint(&mut self, ctx: &mut Ctx) -> Res<u64> {
        let (mut value, mut shift) = (0u64, 0u32);
        loop {
            let b = self.byte(ctx)?;
            demand(
                shift < 64 && (shift < 63 || b <= 1),
                Code::InvalidInput,
                "varint overflow",
            )?;
            value |= u64::from(b & 0x7f) << shift;
            if b & 0x80 == 0 {
                demand(b != 0 || shift == 0, Code::InvalidInput, "non-minimal varint")?;
                return Ok(value);
            }
            shift += 7;
        }
    }

    /// A count of values that follow, each at least one byte long.
    pub fn count(&mut self, ctx: &mut Ctx) -> Res<usize> {
        let n = self.varint(ctx)?;
        demand(
            n <= self.remaining() as u64,
            Code::InvalidInput,
            "count exceeds the proof's bytes",
        )?;
        Ok(n as usize)
    }

    /// An integer.
    pub fn integer(&mut self, ctx: &mut Ctx) -> Res<BigInt> {
        self.node()?;
        let sign = self.byte(ctx)?;
        demand(sign <= 1, Code::InvalidInput, "integer sign")?;
        let n = self.count(ctx)?;
        let magnitude = self.raw(ctx, n)?;
        let minimal = if n == 0 { sign == 0 } else { magnitude[n - 1] != 0 };
        demand(minimal, Code::InvalidInput, "non-minimal integer")?;
        ctx.allocate(n as u64 / 8 + 1)?;
        Ok(BigInt::from_le_bytes(sign == 1, magnitude))
    }

    /// A reduced rational.
    pub fn rational(&mut self, ctx: &mut Ctx) -> Res<Rational> {
        self.node()?;
        let (n, d) = (self.integer(ctx)?, self.integer(ctx)?);
        demand(d.is_positive(), Code::InvalidInput, "rational denominator")?;
        let q = Rational::new(ctx, &n, &d)?;
        demand(
            *q.numerator() == n && *q.denominator() == d,
            Code::InvalidInput,
            "unreduced rational",
        )?;
        Ok(q)
    }

    /// A trimmed polynomial over Q.
    pub fn poly(&mut self, ctx: &mut Ctx, r: &PolyRing<RationalField>) -> Res<Poly<Rational>> {
        self.node()?;
        self.enter()?;
        let n = self.count(ctx)?;
        ctx.allocate(n as u64)?;
        let mut cs = Vec::with_capacity(n);
        for _ in 0..n {
            cs.push(self.rational(ctx)?);
        }
        demand(
            cs.last().is_none_or(|c| !c.is_zero()),
            Code::InvalidInput,
            "untrimmed polynomial",
        )?;
        self.leave();
        r.make(ctx, cs)
    }

    /// A trimmed polynomial over Q[a].
    pub fn poly2(&mut self, ctx: &mut Ctx, r: &PolyRing<PolyRing<RationalField>>) -> Res<Poly<Poly<Rational>>> {
        self.node()?;
        self.enter()?;
        let n = self.count(ctx)?;
        ctx.allocate(n as u64)?;
        let mut cs = Vec::with_capacity(n);
        for _ in 0..n {
            cs.push(self.poly(ctx, &r.base)?);
        }
        demand(
            cs.last().is_none_or(|c| !c.is_zero()),
            Code::InvalidInput,
            "untrimmed polynomial",
        )?;
        self.leave();
        r.make(ctx, cs)
    }

    /// A canonical fraction in Q(x).
    pub fn fraction(&mut self, ctx: &mut Ctx, k: &FractionField<RationalField>) -> Res<QFraction> {
        self.node()?;
        self.enter()?;
        let (n, d) = (self.poly(ctx, &k.ring)?, self.poly(ctx, &k.ring)?);
        demand(!d.is_zero(), Code::InvalidInput, "zero denominator")?;
        let f = k.make(ctx, &n, &d)?;
        demand(
            *f.numerator() == n && *f.denominator() == d,
            Code::InvalidInput,
            "non-canonical fraction",
        )?;
        self.leave();
        Ok(f)
    }

    /// A trimmed polynomial over Q(x).
    pub fn fraction_poly(&mut self, ctx: &mut Ctx, r: &PolyRing<FractionField<RationalField>>) -> Res<Poly<QFraction>> {
        self.node()?;
        self.enter()?;
        let n = self.count(ctx)?;
        ctx.allocate(n as u64)?;
        let mut cs = Vec::with_capacity(n);
        for _ in 0..n {
            cs.push(self.fraction(ctx, &r.base)?);
        }
        demand(
            cs.last().is_none_or(|c| !c.numerator().is_zero()),
            Code::InvalidInput,
            "untrimmed polynomial",
        )?;
        self.leave();
        r.make(ctx, cs)
    }

    /// A trimmed polynomial over Q(x)[z].
    pub fn fraction_poly2(
        &mut self,
        ctx: &mut Ctx,
        r: &PolyRing<PolyRing<FractionField<RationalField>>>,
    ) -> Res<Poly<Poly<QFraction>>> {
        self.node()?;
        self.enter()?;
        let n = self.count(ctx)?;
        ctx.allocate(n as u64)?;
        let mut cs = Vec::with_capacity(n);
        for _ in 0..n {
            cs.push(self.fraction_poly(ctx, &r.base)?);
        }
        demand(
            cs.last().is_none_or(|c| !c.is_zero()),
            Code::InvalidInput,
            "untrimmed polynomial",
        )?;
        self.leave();
        r.make(ctx, cs)
    }

    /// A canonical element of Q(x)(t).
    pub fn exp(&mut self, ctx: &mut Ctx, field: &FirstField) -> Res<FirstElement> {
        self.node()?;
        self.enter()?;
        let n = self.fraction_poly(ctx, field.ring())?;
        let d = self.fraction_poly(ctx, field.ring())?;
        demand(!d.is_zero(), Code::InvalidInput, "zero denominator")?;
        let e = field.make(ctx, &n, &d)?;
        demand(
            *e.numerator() == n && *e.denominator() == d,
            Code::InvalidInput,
            "non-canonical element of Q(x)(t)",
        )?;
        self.leave();
        Ok(e)
    }

    /// A trimmed polynomial over Q(x)(t).
    pub fn exp_poly(&mut self, ctx: &mut Ctx, field: &FirstField, r: &PolyRing<FirstField>) -> Res<Poly<FirstElement>> {
        self.node()?;
        self.enter()?;
        let n = self.count(ctx)?;
        ctx.allocate(n as u64)?;
        let mut cs = Vec::with_capacity(n);
        for _ in 0..n {
            cs.push(self.exp(ctx, field)?);
        }
        demand(
            cs.last().is_none_or(|c| !c.numerator().is_zero()),
            Code::InvalidInput,
            "untrimmed polynomial",
        )?;
        self.leave();
        r.make(ctx, cs)
    }

    /// UTF-8 text.
    pub fn text(&mut self, ctx: &mut Ctx) -> Res<String> {
        self.node()?;
        let n = self.count(ctx)?;
        let bytes = self.raw(ctx, n)?;
        ctx.allocate(n as u64 / 8 + 1)?;
        core::str::from_utf8(bytes)
            .map(String::from)
            .map_err(|_| invalid("text is not UTF-8"))
    }

    /// Fails unless every byte was read.
    pub fn finish(&self) -> Res<()> {
        if self.at == self.bytes.len() {
            Ok(())
        } else {
            Err(invalid("trailing bytes after the proof"))
        }
    }
}
