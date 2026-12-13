// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G3's vectors (`tests/vectors/port4-g3.jsonl`, written by `tools/integration-port/vectors-port4-g3.mjs` from
//! G0's capture of the frozen TypeScript kernel's tests): curves over finite fields, each call replayed under the
//! captured limits and compared with TypeScript's answer (or its failure, code and reason) with the outcomes of
//! [`super::port4_g2a`]. Field elements travel as TypeScript's element indices, which are Rust's.

use alloc::format;
use alloc::string::ToString;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_matrix::Matrix;
use crate::contract::json::{self, Value};
use crate::execution::{Ctx, Limits};
use crate::field::Field;
use crate::fq::{Fq, FqE};
use crate::fq_factor::{FqFactorization, factor_fq};
use crate::fq_lattice::{
    Denominators, FqFrac, FqFraction, FqLattice, LocalModule, LocalOperation, denominators, lattice, normalize_local,
    order_at_zero, preimage, reciprocal,
};
use crate::fq_poly::{Irreducibility, finite_irreducibility, positive_bezout};
use crate::harness::R;
use crate::harness::port4_g2a::{BOUNDS, Tally, array_of, compare, limits, text_of};
use crate::poly::{Bezout, Poly, PolyRing};
use crate::poly_module::{ModuleHermite, ModuleOperation, module_hermite};
use crate::rational_function::{Fraction, FractionField};
use crate::reduced_class::{
    JacobianBound, ceil_sqrt, factor_positive_integer, jacobian_bound, verify_integer_factors, verify_jacobian_bound,
};
use crate::reduced_divisor::polynomial_order;

/// Replays every vector; the tally, or the first disagreement.
pub fn replay_port4_g3(text: &str) -> R<Tally> {
    let mut tally = Tally::default();
    for (number, line) in text.lines().enumerate() {
        let v = json::parse(line, BOUNDS).map_err(|e| format!("vector {}: {e}", number + 1))?;
        one(&v, &mut tally).map_err(|e| format!("vector {} ({}): {e}", number + 1, text_of(&v, "k").unwrap_or("?")))?;
    }
    Ok(tally)
}

pub(crate) fn big(s: &str) -> R<BigInt> {
    BigInt::from_str_decimal(s).map_err(|_| format!("integer {s}"))
}

pub(crate) fn setup() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 50,
        allocation: 1 << 50,
    })
}

/// The finite field of a vector's `tower`, each level admitted on Rabin's evidence.
pub(crate) fn tower(v: &Value) -> R<Fq> {
    let mut c = setup();
    let levels = array_of(v, "tower")?;
    let first = levels.first().ok_or("empty tower")?;
    let mut field = Fq::prime(&mut c, &big(text_of(first, "p")?)?).map_err(|e| e.to_string())?;
    for level in &levels[1..] {
        let ring = PolyRing::new(field.clone(), text_of(level, "v")?).map_err(|e| e.to_string())?;
        let m = field.poly(&mut c, &ring, level.get("m").ok_or("modulus")?)?;
        field = Fq::extension_proven(&mut c, &field, text_of(level, "v")?, &m).map_err(|e| e.to_string())?;
    }
    Ok(field)
}

/// Decoding and comparing a coefficient field's values.
pub(crate) trait Codec: Field {
    fn decode(&self, c: &mut Ctx, v: &Value) -> R<Self::E>;
    fn same(&self, c: &mut Ctx, x: &Self::E, v: &Value) -> R<bool>;

    fn poly(&self, c: &mut Ctx, ring: &PolyRing<Self>, v: &Value) -> R<Poly<Self::E>>
    where
        Self: Sized + Clone,
    {
        let items = v.as_array().ok_or("polynomial")?;
        let mut out = Vec::with_capacity(items.len());
        for item in items {
            out.push(self.decode(c, item)?);
        }
        ring.make(c, out).map_err(|e| e.to_string())
    }

    fn same_poly(&self, c: &mut Ctx, p: &Poly<Self::E>, v: &Value) -> R<bool> {
        let items = v.as_array().ok_or("polynomial")?;
        if items.len() != p.coefficients().len() {
            return Ok(false);
        }
        for (x, item) in p.coefficients().iter().zip(items) {
            if !self.same(c, x, item)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

impl Codec for Fq {
    fn decode(&self, c: &mut Ctx, v: &Value) -> R<FqE> {
        self.element(c, &big(v.as_str().ok_or("element index")?)?)
            .map_err(|e| e.to_string())
    }
    fn same(&self, c: &mut Ctx, x: &FqE, v: &Value) -> R<bool> {
        let index = self.index(c, x).map_err(|e| e.to_string())?;
        Ok(v.as_str() == Some(index.to_string_decimal().as_str()))
    }
}

impl Codec for FractionField<Fq> {
    fn decode(&self, c: &mut Ctx, v: &Value) -> R<Fraction<FqE>> {
        let n = self.ring.base.poly(c, &self.ring, v.get("n").ok_or("numerator")?)?;
        let d = self.ring.base.poly(c, &self.ring, v.get("d").ok_or("denominator")?)?;
        self.make(c, &n, &d).map_err(|e| e.to_string())
    }
    fn same(&self, c: &mut Ctx, x: &Fraction<FqE>, v: &Value) -> R<bool> {
        let f = &self.ring.base;
        Ok(f.same_poly(c, x.numerator(), v.get("n").ok_or("numerator")?)?
            && f.same_poly(c, x.denominator(), v.get("d").ok_or("denominator")?)?)
    }
}

fn same_bezout<F: Codec + Clone>(c: &mut Ctx, f: &F, b: &Bezout<F::E>, v: &Value) -> R<bool> {
    Ok(f.same_poly(c, &b.gcd, v.get("gcd").ok_or("gcd")?)?
        && f.same_poly(c, &b.s, v.get("s").ok_or("s")?)?
        && f.same_poly(c, &b.t, v.get("t").ok_or("t")?)?)
}

fn same_irreducibility(c: &mut Ctx, f: &Fq, e: &Irreducibility<FqE>, v: &Value) -> R<bool> {
    let chain = array_of(v, "frobenius")?;
    let exclusions = array_of(v, "exclusions")?;
    if chain.len() != e.frobenius.len() || exclusions.len() != e.exclusions.len() {
        return Ok(false);
    }
    for (h, item) in e.frobenius.iter().zip(chain) {
        if !f.same_poly(c, h, item)? {
            return Ok(false);
        }
    }
    for (x, item) in e.exclusions.iter().zip(exclusions) {
        if item.get("index").and_then(Value::as_int) != Some(x.index as i64) || !same_bezout(c, f, &x.bezout, item)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn bezout_vector<F: Codec + Clone>(f: F, v: &Value, tally: &mut Tally) -> R<()> {
    let mut c = setup();
    let ring = PolyRing::new(f.clone(), "x").map_err(|e| e.to_string())?;
    let a = f.poly(&mut c, &ring, v.get("a").ok_or("a")?)?;
    let b = f.poly(&mut c, &ring, v.get("b").ok_or("b")?)?;
    let mut run = Ctx::new(limits(v)?);
    let got = positive_bezout(&mut run, &ring, &a, &b);
    let out = v.get("out").ok_or("out")?;
    compare(got, out, tally, |x, ok| same_bezout(&mut c, &f, x, ok))
}

fn integer_kind(kind: &str, v: &Value, out: &Value, tally: &mut Tally) -> R<()> {
    let mut run = Ctx::new(limits(v)?);
    let a = big(text_of(v, "a")?)?;
    let pair = |x: &Value| -> R<(BigInt, BigInt)> {
        let p = x.as_array().ok_or("factor")?;
        Ok((
            big(p.first().and_then(Value::as_str).ok_or("prime")?)?,
            big(p.get(1).and_then(Value::as_str).ok_or("multiplicity")?)?,
        ))
    };
    let bound = |x: &Value| -> R<JacobianBound> {
        Ok(JacobianBound {
            size: big(text_of(x, "size")?)?,
            genus: big(text_of(x, "genus")?)?,
            root: big(text_of(x, "root")?)?,
            upper: big(text_of(x, "upper")?)?,
            step: big(text_of(x, "step")?)?,
        })
    };
    match kind {
        "intfactor" => {
            let got = factor_positive_integer(&mut run, &a);
            compare(got, out, tally, |x, ok| {
                let items = ok.as_array().ok_or("factors")?;
                let mut fine = items.len() == x.len();
                for (f, item) in x.iter().zip(items) {
                    fine = fine && pair(item)? == *f;
                }
                Ok(fine)
            })
        }
        "ifverify" => {
            let mut factors = Vec::new();
            for item in array_of(v, "b")? {
                factors.push(pair(item)?);
            }
            let got = verify_integer_factors(&mut run, &a, &factors);
            compare(got, out, tally, |_, ok| Ok(matches!(ok, Value::Null)))
        }
        "isqrt" => {
            let got = ceil_sqrt(&mut run, &a);
            compare(got, out, tally, |x, ok| {
                Ok(ok.as_str() == Some(x.to_string_decimal().as_str()))
            })
        }
        "jbound" => {
            let genus = big(text_of(v, "b")?)?.to_u64().ok_or("genus")?;
            let got = jacobian_bound(&mut run, &a, genus);
            compare(got, out, tally, |x, ok| Ok(bound(ok)? == *x))
        }
        "jverify" => {
            let genus = big(text_of(v, "b")?)?;
            let proof = bound(v.get("c").ok_or("bound")?)?;
            let got = verify_jacobian_bound(&mut run, &a, &genus, &proof);
            compare(got, out, tally, |_, ok| Ok(matches!(ok, Value::Null)))
        }
        other => Err(format!("unknown kind {other}")),
    }
}

fn one(v: &Value, tally: &mut Tally) -> R<()> {
    let kind = text_of(v, "k")?;
    if matches!(kind, "intfactor" | "ifverify" | "isqrt" | "jbound" | "jverify") {
        return integer_kind(kind, v, v.get("out").ok_or("out")?, tally);
    }
    let field = tower(v)?;
    let out = v.get("out").ok_or("out")?;
    let mut c = setup();
    let ring = PolyRing::new(field.clone(), "x").map_err(|e| e.to_string())?;
    let mut run = Ctx::new(limits(v)?);
    match kind {
        "bezout" => match v.get("frac").and_then(Value::as_str) {
            Some(variable) => {
                let inner = PolyRing::new(field, variable).map_err(|e| e.to_string())?;
                bezout_vector(FractionField::new(inner), v, tally)
            }
            None => bezout_vector(field, v, tally),
        },
        "irreducibility" => {
            let a = field.poly(&mut c, &ring, v.get("a").ok_or("a")?)?;
            let size = big(text_of(v, "b")?)?;
            let got = finite_irreducibility(&mut run, &ring, &a, &size);
            compare(got, out, tally, |x, ok| same_irreducibility(&mut c, &field, x, ok))
        }
        "factor" => {
            let a = field.poly(&mut c, &ring, v.get("a").ok_or("a")?)?;
            let got = factor_fq(&mut run, &ring, &a);
            compare(got, out, tally, |x, ok| same_factorization(&mut c, &field, x, ok))
        }
        "power" => {
            let a = field.decode(&mut c, v.get("a").ok_or("a")?)?;
            let e = big(text_of(v, "b")?)?;
            let got = field.power(&mut run, &a, &e);
            compare(got, out, tally, |x, ok| field.same(&mut c, x, ok))
        }
        "frobenius" => {
            let a = field.decode(&mut c, v.get("a").ok_or("a")?)?;
            let got = field.inverse_frobenius(&mut run, &a);
            compare(got, out, tally, |x, ok| field.same(&mut c, x, ok))
        }
        "polyorder" => {
            let a = field.poly(&mut c, &ring, v.get("a").ok_or("a")?)?;
            let b = field.poly(&mut c, &ring, v.get("b").ok_or("b")?)?;
            let got = polynomial_order(&mut run, &ring, &a, &b);
            compare(got, out, tally, |x, ok| {
                let quotients = array_of(ok, "quotients")?;
                let mut fine = quotients.len() == x.quotients.len();
                for (q, item) in x.quotients.iter().zip(quotients) {
                    fine = fine && field.same_poly(&mut c, q, item)?;
                }
                Ok(fine
                    && field.same_poly(&mut c, &x.last, ok.get("last").ok_or("last")?)?
                    && same_bezout(&mut c, &field, &x.coprime, ok)?)
            })
        }
        "hermite" => {
            let rows = poly_matrix(&mut c, &field, &ring, v.get("a").ok_or("a")?)?;
            let columns = v.get("b").and_then(Value::as_int).ok_or("columns")? as usize;
            let got = module_hermite(&mut run, &ring, &rows, columns, None);
            compare(got, out, tally, |x, ok| same_hermite(&mut c, &field, x, ok))
        }
        _ => {
            let frac = FractionField::new(ring.clone());
            fraction_kind(kind, &frac, v, out, tally, &mut c, &mut run)
        }
    }
}

fn fraction_kind(
    kind: &str,
    f: &FqFrac,
    v: &Value,
    out: &Value,
    tally: &mut Tally,
    c: &mut Ctx,
    run: &mut Ctx,
) -> R<()> {
    let a = v.get("a").ok_or("a")?;
    match kind {
        "denominators" => {
            let items = a.as_array().ok_or("denominators")?;
            let mut input = Vec::with_capacity(items.len());
            for item in items {
                input.push(f.ring.base.poly(c, &f.ring, item)?);
            }
            let got = denominators(run, f, &input);
            compare(got, out, tally, |x, ok| same_denominators(c, f, x, ok))
        }
        "lattice" | "preimage" => {
            let m = fraction_matrix(c, f, a)?;
            let n = v.get("b").and_then(Value::as_int).ok_or("dimension")? as usize;
            if kind == "lattice" {
                let got = lattice(run, f, &m, n);
                compare(got, out, tally, |x, ok| same_lattice(c, f, x, ok))
            } else {
                let got = preimage(run, f, &m, n);
                compare(got, out, tally, |x, ok| {
                    Ok(same_lattice(c, f, &x.rows, ok.get("rows").ok_or("rows")?)?
                        && same_lattice(c, f, &x.result, ok.get("result").ok_or("result")?)?)
                })
            }
        }
        "local" => {
            let m = fraction_matrix(c, f, a)?;
            let got = normalize_local(run, f, &m);
            compare(got, out, tally, |x, ok| same_local(c, f, x, ok))
        }
        "reciprocal" => {
            let x = f.decode(c, a)?;
            let got = reciprocal(run, f, &x);
            compare(got, out, tally, |y, ok| f.same(c, y, ok))
        }
        "order0" => {
            let x = f.decode(c, a)?;
            let got: crate::execution::Res<Option<i64>> = Ok(order_at_zero(f, &x));
            compare(got, out, tally, |y, ok| Ok(*y == ok.as_int()))
        }
        other => Err(format!("unknown kind {other}")),
    }
}

fn same_factorization(c: &mut Ctx, f: &Fq, x: &FqFactorization, v: &Value) -> R<bool> {
    match x {
        FqFactorization::Zero => Ok(v.get("zero").is_some()),
        FqFactorization::Factors { unit, factors } => {
            let expected = array_of(v, "factors")?;
            if !f.same(c, unit, v.get("unit").ok_or("unit")?)? || expected.len() != factors.len() {
                return Ok(false);
            }
            for (g, item) in factors.iter().zip(expected) {
                let multiplicity = text_of(item, "m")?;
                if multiplicity != g.multiplicity.to_string()
                    || !f.same_poly(c, &g.polynomial, item.get("p").ok_or("factor")?)?
                    || !same_irreducibility(c, f, &g.irreducibility, item)?
                {
                    return Ok(false);
                }
            }
            Ok(true)
        }
    }
}

pub(crate) fn poly_matrix(c: &mut Ctx, f: &Fq, ring: &PolyRing<Fq>, v: &Value) -> R<Vec<Vec<Poly<FqE>>>> {
    let rows = v.as_array().ok_or("matrix")?;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let mut items = Vec::new();
        for item in row.as_array().ok_or("matrix row")? {
            items.push(f.poly(c, ring, item)?);
        }
        out.push(items);
    }
    Ok(out)
}

pub(crate) fn fraction_matrix(c: &mut Ctx, f: &FqFrac, v: &Value) -> R<Matrix<FqFraction>> {
    let rows = v.as_array().ok_or("matrix")?;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let mut items = Vec::new();
        for item in row.as_array().ok_or("matrix row")? {
            items.push(f.decode(c, item)?);
        }
        out.push(items);
    }
    Ok(out)
}

pub(crate) fn same_rows<E>(v: &Value, rows: &[Vec<E>], mut same: impl FnMut(&E, &Value) -> R<bool>) -> R<bool> {
    let items = v.as_array().ok_or("matrix")?;
    if items.len() != rows.len() {
        return Ok(false);
    }
    for (row, item) in rows.iter().zip(items) {
        let cells = item.as_array().ok_or("matrix row")?;
        if cells.len() != row.len() {
            return Ok(false);
        }
        for (x, cell) in row.iter().zip(cells) {
            if !same(x, cell)? {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

fn same_hermite(c: &mut Ctx, f: &Fq, x: &ModuleHermite<FqE>, v: &Value) -> R<bool> {
    let ops = array_of(v, "operations")?;
    if ops.len() != x.operations.len() {
        return Ok(false);
    }
    for (op, item) in x.operations.iter().zip(ops) {
        let target = item.get("target").and_then(Value::as_int);
        let source = item.get("source").and_then(Value::as_int);
        let fine = match op {
            ModuleOperation::Swap { target: t, source: s } => {
                text_of(item, "kind")? == "swap" && target == Some(*t as i64) && source == Some(*s as i64)
            }
            ModuleOperation::Scale { target: t, factor } => {
                text_of(item, "kind")? == "scale"
                    && target == Some(*t as i64)
                    && f.same(c, factor, item.get("factor").ok_or("factor")?)?
            }
            ModuleOperation::Add {
                target: t,
                source: s,
                factor,
            } => {
                text_of(item, "kind")? == "add"
                    && target == Some(*t as i64)
                    && source == Some(*s as i64)
                    && f.same_poly(c, factor, item.get("factor").ok_or("factor")?)?
            }
        };
        if !fine {
            return Ok(false);
        }
    }
    let pivots = array_of(v, "pivots")?;
    Ok(pivots.len() == x.pivots.len()
        && pivots.iter().zip(&x.pivots).all(|(a, b)| a.as_int() == Some(*b as i64))
        && same_rows(v.get("reduced").ok_or("reduced")?, &x.reduced, |p, cell| {
            f.same_poly(c, p, cell)
        })?
        && same_rows(
            v.get("transformation").ok_or("transformation")?,
            &x.transformation,
            |p, cell| f.same_poly(c, p, cell),
        )?)
}

fn same_denominators(c: &mut Ctx, f: &FqFrac, x: &Denominators, v: &Value) -> R<bool> {
    let base = &f.ring.base;
    let steps = array_of(v, "steps")?;
    if steps.len() != x.steps.len() || !base.same_poly(c, &x.common, v.get("common").ok_or("common")?)? {
        return Ok(false);
    }
    for (s, item) in x.steps.iter().zip(steps) {
        if !same_bezout(c, base, &s.gcd, item)?
            || !base.same_poly(c, &s.left, item.get("left").ok_or("left")?)?
            || !base.same_poly(c, &s.right, item.get("right").ok_or("right")?)?
            || !base.same_poly(c, &s.next, item.get("next").ok_or("next")?)?
        {
            return Ok(false);
        }
    }
    Ok(true)
}

fn same_lattice(c: &mut Ctx, f: &FqFrac, x: &FqLattice, v: &Value) -> R<bool> {
    Ok(
        same_rows(v.get("basis").ok_or("basis")?, &x.basis, |e, cell| f.same(c, e, cell))?
            && same_rows(v.get("inverse").ok_or("inverse")?, &x.inverse, |e, cell| {
                f.same(c, e, cell)
            })?
            && f.ring
                .base
                .same_poly(c, &x.denominators.common, v.get("common").ok_or("common")?)?
            && same_hermite(c, &f.ring.base, &x.hermite, v.get("hermite").ok_or("hermite")?)?,
    )
}

fn same_local(c: &mut Ctx, f: &FqFrac, x: &LocalModule, v: &Value) -> R<bool> {
    let ops = array_of(v, "operations")?;
    if ops.len() != x.operations.len() {
        return Ok(false);
    }
    for (op, item) in x.operations.iter().zip(ops) {
        let target = item.get("target").and_then(Value::as_int);
        let source = item.get("source").and_then(Value::as_int);
        let fine = match op {
            LocalOperation::Swap { target: t, source: s } => {
                text_of(item, "kind")? == "swap" && target == Some(*t as i64) && source == Some(*s as i64)
            }
            LocalOperation::Scale { target: t, factor } => {
                text_of(item, "kind")? == "scale"
                    && target == Some(*t as i64)
                    && f.same(c, factor, item.get("factor").ok_or("factor")?)?
            }
            LocalOperation::Add {
                target: t,
                source: s,
                factor,
            } => {
                text_of(item, "kind")? == "add"
                    && target == Some(*t as i64)
                    && source == Some(*s as i64)
                    && f.same(c, factor, item.get("factor").ok_or("factor")?)?
            }
        };
        if !fine {
            return Ok(false);
        }
    }
    Ok(
        same_rows(v.get("reduced").ok_or("basis")?, &x.basis, |e, cell| f.same(c, e, cell))?
            && same_rows(
                v.get("transformation").ok_or("transformation")?,
                &x.transformation,
                |e, cell| f.same(c, e, cell),
            )?
            && same_rows(v.get("inverse").ok_or("inverse")?, &x.inverse, |e, cell| {
                f.same(c, e, cell)
            })?,
    )
}
