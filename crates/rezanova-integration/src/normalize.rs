// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (PORT1 G2, generalized in PORT2 G1): normalization of the integrand (port of `core/exponential-normalization.ts`
//! and `exponential-normalization-expression.ts`).
//!
//! The integrand arrives as plain data: its expression tree as a flat list of nodes in post-order, numbered exactly
//! as the TypeScript `normalizationNodes` visits them (left subtree, right subtree, node). The main expression
//! comes first, then one subtree per restriction supplied by the lowering.
//!
//! As in the TypeScript kernel there is one normalization for every integrand ([`normalize_exponential`]):
//! - the exponents of the integrand's exponentials, with the constant 1, give a basis ([`basis`]);
//! - each node's value is a fraction of multivariate polynomials over Q(x) in the basis's exponentials, reduced by
//!   their GCD and scaled so the denominator's first term has coefficient one (a unique form);
//! - the retained restrictions, each with its node, kind and provenance, come out in the TypeScript order;
//! - the root's value is classified ([`classify`]): rational, one exponential family, or unsupported.
//!
//! [`normalize`] is the rational path's view (PORT1): integrands with exponential atoms stay `unsupported` there,
//! as PORT1's records require, and every value is read back in Q(x).

pub mod basis;
pub mod classify;

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::admission::{Qx, QxElement};
use crate::execution::{Code, Ctx, Error, Res, Stop, demand, fail};
use crate::field::{Field, IntegralDomain, RationalField, Ring};
use crate::multivariate::{Mv, MvRing, Term, mv_gcd};
use crate::rational::Rational;
use crate::rational_function::{Fraction, FractionField};
use basis::{Basis, construct_basis};
use classify::{Classification, classify};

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

/// A fraction of multivariate polynomials over Q(x) in the basis's exponentials.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpFraction {
    /// The numerator.
    pub numerator: Mv<QxElement>,
    /// The denominator: nonzero, its first term's coefficient one once normalized.
    pub denominator: Mv<QxElement>,
}

/// A retained restriction, `value ≠ 0`, over the exponential basis.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpRestriction {
    /// The node it comes from.
    pub node: usize,
    /// Why it is retained.
    pub kind: RestrictionKind,
    /// Its origin path.
    pub provenance: String,
    /// The value that must not vanish.
    pub value: ExpFraction,
}

/// The normalized integrand over its exponential basis.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpNormalization {
    /// Polynomials in the basis's exponentials over Q(x).
    pub ring: MvRing<Qx>,
    /// The exponents' basis.
    pub basis: Basis,
    /// The exponentials' arguments, in visiting order.
    pub arguments: Vec<QxElement>,
    /// Every node's value.
    pub values: Vec<ExpFraction>,
    /// The retained restrictions.
    pub restrictions: Vec<ExpRestriction>,
    /// What the main expression is.
    pub classification: Classification,
}

fn power(ctx: &mut Ctx, ring: &MvRing<Qx>, a: &Mv<QxElement>, e: &BigInt) -> Res<Mv<QxElement>> {
    let (mut n, mut out, mut base) = (e.clone(), ring.one(), a.clone());
    while n.is_positive() {
        ctx.tick(1)?;
        if n.is_odd() {
            out = ring.mul(ctx, &out, &base)?;
        }
        n = n.shr_floor(1);
        if n.is_positive() {
            base = ring.mul(ctx, &base, &base)?;
        }
    }
    Ok(out)
}

fn small(n: &BigInt) -> Res<u64> {
    n.to_u64().ok_or_else(|| Error {
        code: Code::Resource(Stop::Work),
        reason: "exponential power".into(),
    })
}

/// The unreduced value of `node` from its children's reduced values (`raw` in the TypeScript kernel).
fn raw(
    ctx: &mut Ctx,
    ring: &MvRing<Qx>,
    node: &Node,
    coordinates: &[Vec<BigInt>],
    index: Option<usize>,
    values: &[ExpFraction],
) -> Res<ExpFraction> {
    let pair = |numerator, denominator| ExpFraction { numerator, denominator };
    Ok(match node {
        Node::Rational(v) => pair(ring.constant(ctx, v.clone())?, ring.one()),
        Node::Exponential(_) => {
            let cs = &coordinates[index.expect("an exponential atom has an argument")];
            ctx.allocate(ring.arity as u64 * 2 + 4)?;
            let (mut positive, mut negative) = (Vec::with_capacity(cs.len()), Vec::with_capacity(cs.len()));
            for n in cs {
                let size = small(&n.abs())?;
                positive.push(if n.is_negative() { 0 } else { size });
                negative.push(if n.is_negative() { size } else { 0 });
            }
            let k = &ring.field;
            let up = ring.make(
                ctx,
                alloc::vec![Term {
                    powers: positive,
                    coefficient: k.one()
                }],
            )?;
            let down = ring.make(
                ctx,
                alloc::vec![Term {
                    powers: negative,
                    coefficient: k.one()
                }],
            )?;
            pair(up, down)
        }
        Node::Negate(c) => pair(ring.neg(ctx, &values[*c].numerator)?, values[*c].denominator.clone()),
        Node::Power(c, e) => {
            let a = &values[*c];
            if !e.is_positive() {
                let code = if e.is_zero() {
                    Code::InvalidInput
                } else {
                    Code::DivisionByZero
                };
                demand(!a.numerator.is_zero(), code, "zero base with nonpositive power")?;
            }
            let n = e.abs();
            let (num, den) = (
                power(ctx, ring, &a.numerator, &n)?,
                power(ctx, ring, &a.denominator, &n)?,
            );
            if e.is_negative() {
                pair(den, num)
            } else {
                pair(num, den)
            }
        }
        Node::Multiply(l, r) => {
            let (a, b) = (&values[*l], &values[*r]);
            pair(
                ring.mul(ctx, &a.numerator, &b.numerator)?,
                ring.mul(ctx, &a.denominator, &b.denominator)?,
            )
        }
        Node::Divide(l, r) => {
            let (a, b) = (&values[*l], &values[*r]);
            demand(
                !b.numerator.is_zero(),
                Code::DivisionByZero,
                "identically zero exponential divisor",
            )?;
            pair(
                ring.mul(ctx, &a.numerator, &b.denominator)?,
                ring.mul(ctx, &a.denominator, &b.numerator)?,
            )
        }
        Node::Add(l, r) | Node::Subtract(l, r) => {
            let (a, b) = (&values[*l], &values[*r]);
            let left = ring.mul(ctx, &a.numerator, &b.denominator)?;
            let right = ring.mul(ctx, &b.numerator, &a.denominator)?;
            let top = if matches!(node, Node::Add(..)) {
                ring.add(ctx, &left, &right)?
            } else {
                ring.sub(ctx, &left, &right)?
            };
            pair(top, ring.mul(ctx, &a.denominator, &b.denominator)?)
        }
    })
}

/// Normalizes any integrand over its exponential basis, as `normalizeExponentialExpression` does.
pub fn normalize_exponential(ctx: &mut Ctx, k: &Qx, input: &NormalizationInput) -> Res<ExpNormalization> {
    check_shape(input)?;
    ctx.allocate(input.nodes.len() as u64 * 7 + 5)?;
    let mut indices = Vec::with_capacity(input.nodes.len());
    let mut arguments = Vec::new();
    for node in &input.nodes {
        if let Node::Exponential(a) = node {
            indices.push(Some(arguments.len()));
            arguments.push(a.clone());
        } else {
            indices.push(None);
        }
    }
    let basis = construct_basis(ctx, k, &arguments)?;
    let ring = MvRing::new(k.clone(), basis.basis.len());
    let mut values: Vec<ExpFraction> = Vec::with_capacity(input.nodes.len());
    for (node, index) in input.nodes.iter().zip(&indices) {
        ctx.tick(1)?;
        let a = raw(ctx, &ring, node, &basis.coordinates, *index, &values)?;
        let cancellation = mv_gcd(ctx, &ring, &a.numerator, &a.denominator)?;
        let inverse = k.inverse(ctx, &cancellation.right.terms()[0].coefficient)?;
        let numerator = ring.scale(ctx, &cancellation.left, &inverse)?;
        let denominator = ring.scale(ctx, &cancellation.right, &inverse)?;
        values.push(ExpFraction { numerator, denominator });
    }
    let restrictions = restrictions(ctx, k, &ring, input, &values)?;
    let root = &values[input.root];
    let classification = classify(ctx, k, &basis.basis, &root.numerator, &root.denominator)?;
    Ok(ExpNormalization {
        ring,
        basis,
        arguments,
        values,
        restrictions,
        classification,
    })
}

fn restrictions(
    ctx: &mut Ctx,
    k: &Qx,
    ring: &MvRing<Qx>,
    input: &NormalizationInput,
    values: &[ExpFraction],
) -> Res<Vec<ExpRestriction>> {
    let mut out = Vec::new();
    let mut put =
        |ctx: &mut Ctx, node: usize, kind: RestrictionKind, provenance: String, value: ExpFraction| -> Res<()> {
            demand(
                !value.numerator.is_zero(),
                Code::DivisionByZero,
                "identically zero retained restriction",
            )?;
            ctx.allocate(5)?;
            out.push(ExpRestriction {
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
            Node::Rational(v) | Node::Exponential(v) => {
                let d = k.from_poly(v.denominator().clone());
                let value = ExpFraction {
                    numerator: ring.constant(ctx, d)?,
                    denominator: ring.one(),
                };
                let kind = if matches!(node, Node::Rational(_)) {
                    RestrictionKind::RationalDenominator
                } else {
                    RestrictionKind::ArgumentDenominator
                };
                put(ctx, i, kind, format!("atom:{i}"), value)?;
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
    Ok(out)
}

/// A constant value of the rational path read back in Q(x) (as PORT1's records read it).
fn constant(ctx: &mut Ctx, k: &Qx, f: &ExpFraction) -> Res<QFraction> {
    let read = |p: &Mv<QxElement>| -> Res<QFraction> {
        match p.terms() {
            [] => Ok(k.zero()),
            [t] if t.powers.iter().all(|&n| n == 0) => Ok(t.coefficient.clone()),
            _ => Err(Error {
                code: Code::VerificationFailed,
                reason: "a nonconstant rational-path value".into(),
            }),
        }
    };
    let (n, d) = (read(&f.numerator)?, read(&f.denominator)?);
    k.exact_divide(ctx, &n, &d)
}

/// Normalizes the integrand over Q(x) for `k` = Q(x): the rational path's view of [`normalize_exponential`].
/// Integrands with exponential atoms are `unsupported` here.
pub fn normalize(ctx: &mut Ctx, k: &FractionField<RationalField>, input: &NormalizationInput) -> Res<Normalization> {
    check_shape(input)?;
    if input.nodes.iter().any(|n| matches!(n, Node::Exponential(_))) {
        return fail(Code::Unsupported, "exponential integrands are decided from PORT2");
    }
    let general = normalize_exponential(ctx, k, input)?;
    let Classification::Rational(integrand) = general.classification else {
        return fail(Code::VerificationFailed, "a rational integrand classified otherwise");
    };
    let mut values = Vec::with_capacity(general.values.len());
    for v in &general.values {
        values.push(constant(ctx, k, v)?);
    }
    let mut restrictions = Vec::with_capacity(general.restrictions.len());
    for r in general.restrictions {
        let value = constant(ctx, k, &r.value)?;
        restrictions.push(Restriction {
            node: r.node,
            kind: r.kind,
            provenance: r.provenance,
            value,
        });
    }
    Ok(Normalization {
        values,
        restrictions,
        integrand,
    })
}

#[cfg(test)]
mod tests;
