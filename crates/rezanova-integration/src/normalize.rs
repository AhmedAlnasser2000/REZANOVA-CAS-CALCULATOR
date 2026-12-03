//! L4 (G2): normalization of the integrand (port of `core/exponential-normalization*.ts` on the rational path).
//!
//! The integrand arrives as plain data: its expression tree as a flat list of nodes in post-order, numbered exactly
//! as the TypeScript `normalizationNodes` visits them (left subtree, right subtree, node). The main expression
//! comes first, then one subtree per restriction supplied by the lowering. Each node's value is computed in Q(x).
//! The retained restrictions, each with its node, kind and provenance, come out in the TypeScript order. On the
//! rational path the exponential basis is empty, so every multivariate fraction of the TypeScript kernel is a
//! constant and its cancellation is the canonical form in Q(x). Exponential atoms belong to PORT2 and are rejected
//! as unsupported.

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, IntegralDomain, RationalField, Ring};
use crate::rational::Rational;
use crate::rational_function::{Fraction, FractionField};

/// A rational function over Q.
pub type QFraction = Fraction<Rational>;

/// One node of the integrand's tree; children are indices of earlier nodes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Node {
    /// An exact rational-function atom.
    Rational(QFraction),
    /// `exp` of a rational-function argument (PORT2).
    Exponential(QFraction),
    /// `left + right`.
    Add(usize, usize),
    /// `left − right`.
    Subtract(usize, usize),
    /// `left · right`.
    Multiply(usize, usize),
    /// `left / right`.
    Divide(usize, usize),
    /// `−value`.
    Negate(usize),
    /// `value^exponent` for an integer exponent.
    Power(usize, BigInt),
}

/// A restriction found by the lowering (for example a cancelled exclusion), as the root of its own subtree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Supplied {
    /// The subtree's root node.
    pub root: usize,
    /// Where it came from, for the result's origins.
    pub provenance: String,
}

/// The lowered integrand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NormalizationInput {
    /// Every node, in the TypeScript visiting order.
    pub nodes: Vec<Node>,
    /// The main expression's root (the last node of its subtree).
    pub root: usize,
    /// The supplied restrictions, whose subtrees follow the main expression in this order.
    pub supplied: Vec<Supplied>,
}

/// Why a restriction is retained (the TypeScript kinds).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RestrictionKind {
    /// The denominator of a rational atom.
    RationalDenominator,
    /// The denominator of an exponential's argument (PORT2).
    ArgumentDenominator,
    /// A divisor.
    Division,
    /// The base of a power with a nonpositive exponent.
    NonpositivePower,
    /// Supplied by the lowering.
    Supplied,
}

impl RestrictionKind {
    /// The TypeScript name.
    pub fn name(self) -> &'static str {
        match self {
            RestrictionKind::RationalDenominator => "rational-denominator",
            RestrictionKind::ArgumentDenominator => "argument-denominator",
            RestrictionKind::Division => "division",
            RestrictionKind::NonpositivePower => "nonpositive-power",
            RestrictionKind::Supplied => "supplied",
        }
    }
}

/// `value ≠ 0` must hold where the integrand is defined.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Restriction {
    /// The node it comes from.
    pub node: usize,
    /// Why it is retained.
    pub kind: RestrictionKind,
    /// Its origin path.
    pub provenance: String,
    /// The value that must not vanish.
    pub value: QFraction,
}

/// The normalized integrand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Normalization {
    /// Every node's value.
    pub values: Vec<QFraction>,
    /// The retained restrictions.
    pub restrictions: Vec<Restriction>,
    /// The integrand as a rational function (the TypeScript `rational` classification).
    pub integrand: QFraction,
}

/// Checks that the nodes form the main tree and then each supplied subtree, all in post-order, and returns
/// each node's subtree size.
fn check_shape(input: &NormalizationInput) -> Res<Vec<usize>> {
    let n = input.nodes.len();
    let mut size = vec![0usize; n];
    for (i, node) in input.nodes.iter().enumerate() {
        size[i] = match node {
            Node::Rational(_) | Node::Exponential(_) => 1,
            Node::Negate(c) | Node::Power(c, _) => {
                demand(*c + 1 == i, Code::InvalidInput, "post-order unary child")?;
                1 + size[*c]
            }
            Node::Add(l, r) | Node::Subtract(l, r) | Node::Multiply(l, r) | Node::Divide(l, r) => {
                let ok = *r + 1 == i && *l + 1 + size[*r] == i;
                demand(ok, Code::InvalidInput, "post-order binary children")?;
                1 + size[*l] + size[*r]
            }
        };
    }
    let mut end = input.root;
    demand(
        end < n && size[end] == end + 1,
        Code::InvalidInput,
        "main expression subtree",
    )?;
    for s in &input.supplied {
        demand(
            s.root < n && s.root > end && size[s.root] == s.root - end,
            Code::InvalidInput,
            "supplied subtree",
        )?;
        end = s.root;
    }
    demand(end + 1 == n, Code::InvalidInput, "nodes outside every subtree")?;
    Ok(size)
}

/// `v^e` in Q(x) for any integer `e`; a zero base needs a positive exponent.
fn power(ctx: &mut Ctx, k: &FractionField<RationalField>, v: &QFraction, e: &BigInt) -> Res<QFraction> {
    if !e.is_positive() {
        let code = if e.is_zero() {
            Code::InvalidInput
        } else {
            Code::DivisionByZero
        };
        demand(!k.is_zero(v), code, "zero base with nonpositive power")?;
    }
    let mut base = if e.is_negative() { k.inverse(ctx, v)? } else { v.clone() };
    let (mut n, mut out) = (e.abs(), k.one());
    while !n.is_zero() {
        ctx.tick(1)?;
        if n.is_odd() {
            out = k.mul(ctx, &out, &base)?;
        }
        n = n.shr_floor(1);
        if !n.is_zero() {
            base = k.mul(ctx, &base, &base)?;
        }
    }
    Ok(out)
}

/// Normalizes the integrand over Q(x) for `k` = Q(x).
pub fn normalize(ctx: &mut Ctx, k: &FractionField<RationalField>, input: &NormalizationInput) -> Res<Normalization> {
    check_shape(input)?;
    ctx.allocate(input.nodes.len() as u64 * 7 + 5)?;
    let mut values: Vec<QFraction> = Vec::with_capacity(input.nodes.len());
    for node in &input.nodes {
        ctx.tick(1)?;
        let value = match node {
            Node::Rational(v) => v.clone(),
            Node::Exponential(_) => return fail(Code::Unsupported, "exponential integrands are decided from PORT2"),
            Node::Add(l, r) => k.add(ctx, &values[*l], &values[*r])?,
            Node::Subtract(l, r) => k.sub(ctx, &values[*l], &values[*r])?,
            Node::Multiply(l, r) => k.mul(ctx, &values[*l], &values[*r])?,
            Node::Divide(l, r) => {
                demand(
                    !k.is_zero(&values[*r]),
                    Code::DivisionByZero,
                    "identically zero exponential divisor",
                )?;
                k.exact_divide(ctx, &values[*l], &values[*r])?
            }
            Node::Negate(c) => k.neg(ctx, &values[*c])?,
            Node::Power(c, e) => power(ctx, k, &values[*c], e)?,
        };
        values.push(value);
    }
    let mut restrictions = Vec::new();
    let mut put =
        |ctx: &mut Ctx, node: usize, kind: RestrictionKind, provenance: String, value: QFraction| -> Res<()> {
            demand(
                !k.is_zero(&value),
                Code::DivisionByZero,
                "identically zero retained restriction",
            )?;
            ctx.allocate(5)?;
            restrictions.push(Restriction {
                node,
                kind,
                provenance,
                value,
            });
            Ok(())
        };
    for (i, node) in input.nodes.iter().enumerate() {
        ctx.tick(1)?;
        match node {
            Node::Rational(v) => {
                let d = k.from_poly(v.denominator().clone());
                put(ctx, i, RestrictionKind::RationalDenominator, format!("atom:{i}"), d)?;
            }
            Node::Divide(_, r) => put(
                ctx,
                i,
                RestrictionKind::Division,
                format!("division:{i}"),
                values[*r].clone(),
            )?,
            Node::Power(c, e) if !e.is_positive() => put(
                ctx,
                i,
                RestrictionKind::NonpositivePower,
                format!("power:{i}"),
                values[*c].clone(),
            )?,
            _ => {}
        }
    }
    for s in &input.supplied {
        put(
            ctx,
            s.root,
            RestrictionKind::Supplied,
            s.provenance.clone(),
            values[s.root].clone(),
        )?;
    }
    let integrand = values[input.root].clone();
    Ok(Normalization {
        values,
        restrictions,
        integrand,
    })
}

#[cfg(test)]
mod tests;
