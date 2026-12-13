// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L5 (G4): the readable form of a rational antiderivative (option A's familiar main line).
//!
//! The canonical answer's root sums are rewritten, factor by factor, as ln|…| and arctan terms wherever each
//! factor's roots lie in Q or in one real Q(√d) (`realform`). The rest stay exact root sums. Then, within each
//! field:
//! - conjugate √d pairs become a rational multiple of ln|N·N̄| plus a √d multiple of ln|N/N̄|;
//! - logs with equal coefficients merge into one log of a product, opposite ones into a quotient (owner's choice);
//! - log arguments are scaled to integer components without common content;
//! - |·| is dropped where an argument is provably positive (Sturm).
//!
//! Each condition is flagged when a Sturm count proves it can never fail for real x; the owner's choice is to drop
//! those from the main line.
//!
//! [`check_readable`] proves the record by exact differentiation: each group of pieces, in its own field, has the
//! derivative of the canonical factors it replaces (their traces, from `verify`), and those sum, with the rational
//! part's derivative, to the integrand.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::decision::Candidate;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::factor::factor_rational;
use crate::field::{Field, IntegralDomain, RationalField, Ring};
use crate::integer::{iexact, igcd, imul};
use crate::normalize::{Normalization, QFraction, RestrictionKind};
use crate::poly::{Poly, PolyRing, divide, monic};
use crate::primitive::{FormalDomain, QPoly, QPolyPoly, RootLogTerm};
use crate::quadratic::{Quad, QuadraticField, RealField};
use crate::rational::Rational;
use crate::rational_function::{Fraction, FractionField};
use crate::realform::{Raw, Solution, real_pieces, solve};
use crate::sturm::{positive, positive_on_half_line, real_root_count};
use crate::verify::{certify_term, residue_ring};

/// One piece of the readable form. Numbers are a + b·√d in the group's field, and polynomials are coefficient lists
/// from low to high.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    /// c·ln|N/D|, or c·ln(N/D) when `absolute` is false (a provably positive argument).
    Log {
        /// c.
        coefficient: Quad,
        /// N.
        numerator: Vec<Quad>,
        /// D.
        denominator: Vec<Quad>,
        /// Whether |·| is shown.
        absolute: bool,
    },
    /// c·arctan(P), P a polynomial.
    Atan {
        /// c.
        coefficient: Quad,
        /// P.
        argument: Vec<Quad>,
    },
    /// The exact root sum Σ_{q(a)=0} a·log S(a, x), when no familiar form is in reach.
    RootSum {
        /// q, irreducible over Q.
        modulus: QPoly,
        /// S, with coefficients reduced mod q.
        argument: QPolyPoly,
    },
}

/// One irreducible factor of a canonical term's modulus.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactorRef {
    /// The canonical term's index.
    pub term: usize,
    /// The factor, monic and irreducible over Q.
    pub modulus: QPoly,
}

/// The pieces that replace some factors, all in one field: 0 for exact root sums, 1 for Q, d for Q(√d).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    /// 0, 1, or d.
    pub field: BigInt,
    /// The factors it replaces.
    pub factors: Vec<FactorRef>,
    /// Its pieces.
    pub pieces: Vec<Piece>,
}

/// Where a condition comes from (the result contract's origin categories and paths).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Origin {
    /// The category.
    pub category: String,
    /// The path.
    pub path: String,
}

/// p(x) ≠ 0, with its origins; `always_true` when p has no real root (a Sturm count of zero).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Condition {
    /// p, monic.
    pub polynomial: QPoly,
    /// Every origin of this polynomial.
    pub origins: Vec<Origin>,
    /// Never fails for real x.
    pub always_true: bool,
}

/// The readable form of a rational antiderivative.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Readable {
    /// The rational part, unchanged.
    pub rational_part: QFraction,
    /// The log part, by field.
    pub groups: Vec<Group>,
    /// The conditions, with duplicates merged.
    pub conditions: Vec<Condition>,
}

/// S with its coefficients reduced mod f.
fn reduce_argument(ctx: &mut Ctx, o: &FormalDomain, s: &QPolyPoly, f: &QPoly) -> Res<QPolyPoly> {
    let mut cs = Vec::with_capacity(s.coefficients().len());
    for c in s.coefficients() {
        cs.push(divide(ctx, &o.z, c, f)?.remainder);
    }
    o.arguments.make(ctx, cs)
}

/// The residue a reduced mod f.
fn residue_mod(ctx: &mut Ctx, o: &FormalDomain, f: &QPoly) -> Res<QPoly> {
    let a = o.z.x(ctx)?;
    Ok(divide(ctx, &o.z, &a, f)?.remainder)
}

struct Bucket<F: RealField> {
    field: F,
    factors: Vec<FactorRef>,
    raw: Vec<Raw<F::E>>,
}

/// Where a log argument must be positive for its |·| to be dropped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Positivity {
    /// For every real value of the variable (x).
    WholeLine,
    /// For every positive value (t = e^g, PORT2 G4).
    PositiveHalfLine,
}

fn positive_for<F: RealField>(ctx: &mut Ctx, rx: &PolyRing<F>, p: &Poly<F::E>, positivity: Positivity) -> Res<bool> {
    match positivity {
        Positivity::WholeLine => positive(ctx, rx, p),
        Positivity::PositiveHalfLine => positive_on_half_line(ctx, rx, p),
    }
}

/// The readable form of `candidate`, the answer for `normalization`'s integrand.
pub fn readable_rational(
    ctx: &mut Ctx,
    o: &FormalDomain,
    normalization: &Normalization,
    candidate: &Candidate,
) -> Res<Readable> {
    let terms: Vec<(usize, &RootLogTerm)> = candidate.terms.iter().enumerate().collect();
    let groups = log_groups(ctx, o, &terms, Positivity::WholeLine)?;
    let conditions = conditions(ctx, o, normalization, candidate)?;
    Ok(Readable {
        rational_part: candidate.rational_part.clone(),
        groups,
        conditions,
    })
}

/// The log part's groups for root-log terms in `o`'s variable, each tagged with its index in the answer: rational
/// roots and roots in one real Q(√d) become familiar pieces; other factors stay exact root sums.
pub fn log_groups(
    ctx: &mut Ctx,
    o: &FormalDomain,
    terms: &[(usize, &RootLogTerm)],
    positivity: Positivity,
) -> Res<Vec<Group>> {
    let mut rational = Bucket {
        field: RationalField,
        factors: Vec::new(),
        raw: Vec::new(),
    };
    let mut quadratic: Vec<Bucket<QuadraticField>> = Vec::new();
    let (mut exact_factors, mut exact) = (Vec::new(), Vec::new());
    let mut order: Vec<BigInt> = Vec::new();
    for &(i, t) in terms {
        let Some(fac) = factor_rational(ctx, &o.z, &t.modulus)? else {
            return fail(Code::VerificationFailed, "zero log modulus");
        };
        for (f, _) in fac.factors {
            let fref = FactorRef {
                term: i,
                modulus: f.clone(),
            };
            let key = match solve(ctx, &f)? {
                Some(Solution::Rational(roots)) => {
                    let rx = PolyRing::new(RationalField, &o.x.variable)?;
                    rational.raw.extend(real_pieces(ctx, &rx, &t.argument, &roots)?);
                    rational.factors.push(fref);
                    BigInt::ONE
                }
                Some(Solution::Quadratic(k, roots)) => {
                    let rx = PolyRing::new(k.clone(), &o.x.variable)?;
                    let raw = real_pieces(ctx, &rx, &t.argument, &roots)?;
                    let at = match quadratic.iter().position(|b| b.field == k) {
                        Some(p) => p,
                        None => {
                            quadratic.push(Bucket {
                                field: k,
                                factors: Vec::new(),
                                raw: Vec::new(),
                            });
                            quadratic.len() - 1
                        }
                    };
                    quadratic[at].raw.extend(raw);
                    quadratic[at].factors.push(fref);
                    quadratic[at].field.radicand()
                }
                None => {
                    let argument = reduce_argument(ctx, o, &t.argument, &f)?;
                    exact.push(Piece::RootSum { modulus: f, argument });
                    exact_factors.push(fref);
                    BigInt::ZERO
                }
            };
            if !order.contains(&key) {
                order.push(key);
            }
        }
    }
    let mut groups = Vec::with_capacity(order.len());
    for key in order {
        let (factors, pieces) = if key.is_zero() {
            (core::mem::take(&mut exact_factors), core::mem::take(&mut exact))
        } else if key.is_one() {
            let pieces = finish(ctx, o, &RationalField, core::mem::take(&mut rational.raw), positivity)?;
            (core::mem::take(&mut rational.factors), pieces)
        } else {
            let Some(b) = quadratic.iter_mut().find(|b| b.field.radicand() == key) else {
                return fail(Code::VerificationFailed, "readable field bucket");
            };
            let pieces = finish(ctx, o, &b.field.clone(), core::mem::take(&mut b.raw), positivity)?;
            (core::mem::take(&mut b.factors), pieces)
        };
        groups.push(Group {
            field: key,
            factors,
            pieces,
        });
    }
    Ok(groups)
}

/// Scales a polynomial by a positive rational so its rational components are integers without common content.
fn integerize<F: RealField>(ctx: &mut Ctx, rx: &PolyRing<F>, p: &Poly<F::E>) -> Res<Poly<F::E>> {
    let comps: Vec<Rational> = p.coefficients().iter().flat_map(|c| rx.base.components(c)).collect();
    let mut lcm = BigInt::ONE;
    for q in &comps {
        let g = igcd(ctx, &lcm, q.denominator())?;
        let m = iexact(ctx, &lcm, &g)?;
        lcm = imul(ctx, &m, q.denominator())?;
    }
    let mut content = BigInt::ZERO;
    for q in &comps {
        let times = imul(ctx, q.numerator(), &lcm)?;
        let scaled = iexact(ctx, &times, q.denominator())?;
        content = igcd(ctx, &content, &scaled)?;
    }
    if content.is_zero() {
        return Ok(p.clone());
    }
    let scale = Rational::new(ctx, &lcm, &content.abs())?;
    let s = rx.base.rational(ctx, &scale)?;
    rx.scale(ctx, p, &s)
}

fn conjugate_fraction<F: RealField>(ctx: &mut Ctx, kx: &FractionField<F>, f: &Fraction<F::E>) -> Res<Fraction<F::E>> {
    let rx = &kx.ring;
    let mut n = Vec::new();
    for c in f.numerator().coefficients() {
        n.push(rx.base.conjugate_of(ctx, c)?);
    }
    let mut d = Vec::new();
    for c in f.denominator().coefficients() {
        d.push(rx.base.conjugate_of(ctx, c)?);
    }
    let (n, d) = (rx.make(ctx, n)?, rx.make(ctx, d)?);
    kx.make(ctx, &n, &d)
}

/// Pairs conjugate logs, merges equal coefficients, scales arguments, and decides |·|.
fn finish<F: RealField>(
    ctx: &mut Ctx,
    o: &FormalDomain,
    field: &F,
    raw: Vec<Raw<F::E>>,
    positivity: Positivity,
) -> Res<Vec<Piece>> {
    let rx = PolyRing::new(field.clone(), &o.x.variable)?;
    let kx = FractionField::new(rx.clone());
    let (mut logs, mut atans) = (Vec::new(), Vec::new());
    for r in raw {
        match r {
            Raw::Log {
                coefficient,
                numerator,
                denominator,
                absolute,
            } => {
                logs.push((coefficient, kx.make(ctx, &numerator, &denominator)?, absolute));
            }
            Raw::Atan { coefficient, argument } => atans.push((coefficient, argument)),
        }
    }
    // Conjugate pairs c·log N + c̄·log N̄ = Re(c)·log(N·N̄) + (c − c̄)/2·log(N/N̄).
    let two = field.of_integer(ctx, &BigInt::from(2))?;
    let mut i = 0;
    while i < logs.len() {
        let c = logs[i].0.clone();
        let cc = field.conjugate_of(ctx, &c)?;
        let partner = if cc == c {
            None
        } else {
            let nbar = conjugate_fraction(ctx, &kx, &logs[i].1)?;
            (i + 1..logs.len()).find(|&j| logs[j].0 == cc && logs[j].1 == nbar)
        };
        let Some(j) = partner else {
            i += 1;
            continue;
        };
        let (_, nj, aj) = logs.remove(j);
        let (_, n, a) = logs.remove(i);
        let sum = field.add(ctx, &c, &cc)?;
        let real = field.exact_divide(ctx, &sum, &two)?;
        let diff = field.sub(ctx, &c, &cc)?;
        let imaginary = field.exact_divide(ctx, &diff, &two)?;
        let mut replacement = Vec::new();
        if !field.is_zero(&real) {
            replacement.push((real, kx.mul(ctx, &n, &nj)?, a || aj));
        }
        replacement.push((imaginary, kx.exact_divide(ctx, &n, &nj)?, a || aj));
        let added = replacement.len();
        for (k, item) in replacement.into_iter().enumerate() {
            logs.insert(i + k, item);
        }
        i += added;
    }
    // Merge equal coefficients; a negative coefficient is read as its opposite with the argument inverted.
    let mut merged: Vec<(F::E, Fraction<F::E>)> = Vec::new();
    for (c, n, _) in logs {
        let (c, n) = if field.sign(ctx, &c)? < 0 {
            (field.neg(ctx, &c)?, kx.inverse(ctx, &n)?)
        } else {
            (c, n)
        };
        match merged.iter_mut().find(|m| m.0 == c) {
            Some(m) => m.1 = kx.mul(ctx, &m.1, &n)?,
            None => merged.push((c, n)),
        }
    }
    let mut out = Vec::with_capacity(merged.len() + atans.len());
    for (c, n) in merged {
        if field.is_zero(&c) || (n.numerator().degree() < 1 && n.denominator().degree() < 1) {
            continue;
        }
        // Show ln of a polynomial, not of its reciprocal: −c·ln(P) rather than c·ln(1/P).
        let (c, n) = if n.numerator().degree() < 1 {
            (field.neg(ctx, &c)?, kx.inverse(ctx, &n)?)
        } else {
            (c, n)
        };
        let mut num = integerize(ctx, &rx, n.numerator())?;
        let mut den = integerize(ctx, &rx, n.denominator())?;
        let absolute = !(positive_for(ctx, &rx, &num, positivity)? && positive_for(ctx, &rx, &den, positivity)?);
        if absolute {
            for p in [&mut num, &mut den] {
                if field.sign(ctx, &rx.leading(p)?)? < 0 {
                    *p = rx.neg(ctx, p)?;
                }
            }
        }
        let quads = |p: &Poly<F::E>| p.coefficients().iter().map(|c| field.quad(c)).collect();
        out.push(Piece::Log {
            coefficient: field.quad(&c),
            numerator: quads(&num),
            denominator: quads(&den),
            absolute,
        });
    }
    for (c, p) in atans {
        // arctan is odd: show a positive leading coefficient inside.
        let (c, p) = if field.sign(ctx, &rx.leading(&p)?)? < 0 {
            (field.neg(ctx, &c)?, rx.neg(ctx, &p)?)
        } else {
            (c, p)
        };
        let argument = p.coefficients().iter().map(|e| field.quad(e)).collect();
        out.push(Piece::Atan {
            coefficient: field.quad(&c),
            argument,
        });
    }
    Ok(out)
}

/// The answer's conditions: the normalization restrictions, the input and rational denominators, and the log norms;
/// monic, with duplicates merged and always-true ones flagged.
fn conditions(
    ctx: &mut Ctx,
    o: &FormalDomain,
    normalization: &Normalization,
    candidate: &Candidate,
) -> Res<Vec<Condition>> {
    let origin = |category: &str, path: String| Origin {
        category: category.into(),
        path,
    };
    let mut list: Vec<(QPoly, Origin)> = Vec::new();
    for r in &normalization.restrictions {
        let category = if r.kind == RestrictionKind::ArgumentDenominator {
            "argument-denominator"
        } else {
            "source"
        };
        let path = if r.provenance.is_empty() {
            format!("source.node.{}.{}", r.node, r.kind.name())
        } else {
            r.provenance.clone()
        };
        list.push((r.value.numerator().clone(), origin(category, path)));
    }
    let k = &candidate.conditions;
    list.push((
        k.input_denominator.clone(),
        origin("input-denominator", "input.denominator".into()),
    ));
    list.push((
        k.rational_denominator.clone(),
        origin("primitive-denominator", "primitive.denominator".into()),
    ));
    for (i, n) in k.log_norms.iter().enumerate() {
        list.push((n.clone(), origin("log-norm", format!("primitive.log.{i}"))));
    }
    let mut out: Vec<Condition> = Vec::new();
    for (p, from) in list {
        let p = monic(ctx, &o.x, &p)?;
        match out.iter_mut().find(|c| c.polynomial == p) {
            Some(c) => c.origins.push(from),
            None => {
                let always_true = real_root_count(ctx, &o.x, &p)? == 0;
                out.push(Condition {
                    polynomial: p,
                    origins: Vec::from([from]),
                    always_true,
                });
            }
        }
    }
    Ok(out)
}

/// The derivative of a group's familiar pieces, in K(x).
fn group_derivative<F: RealField>(
    ctx: &mut Ctx,
    o: &FormalDomain,
    field: &F,
    pieces: &[Piece],
    positivity: Positivity,
) -> Res<Fraction<F::E>> {
    let rx = PolyRing::new(field.clone(), &o.x.variable)?;
    let kx = FractionField::new(rx.clone());
    let poly = |c: &mut Ctx, q: &[Quad]| -> Res<Poly<F::E>> {
        let v = q.iter().map(|e| field.read_quad(e)).collect::<Res<Vec<_>>>()?;
        rx.make(c, v)
    };
    let mut sum = kx.zero();
    for p in pieces {
        let term = match p {
            Piece::Log {
                coefficient,
                numerator,
                denominator,
                absolute,
            } => {
                let (n, d) = (poly(ctx, numerator)?, poly(ctx, denominator)?);
                demand(
                    !n.is_zero() && !d.is_zero(),
                    Code::VerificationFailed,
                    "zero log argument",
                )?;
                if !absolute {
                    let ok = positive_for(ctx, &rx, &n, positivity)? && positive_for(ctx, &rx, &d, positivity)?;
                    demand(
                        ok,
                        Code::VerificationFailed,
                        "a log without |·| needs a positive argument",
                    )?;
                }
                let (dn, dd) = (rx.derivative(ctx, &n)?, rx.derivative(ctx, &d)?);
                let (ln, ld) = (kx.make(ctx, &dn, &n)?, kx.make(ctx, &dd, &d)?);
                let diff = kx.sub(ctx, &ln, &ld)?;
                let c = kx.from_coefficient(ctx, field.read_quad(coefficient)?)?;
                kx.mul(ctx, &c, &diff)?
            }
            Piece::Atan { coefficient, argument } => {
                let p = poly(ctx, argument)?;
                let (dp, pp) = (rx.derivative(ctx, &p)?, rx.mul(ctx, &p, &p)?);
                let one_plus = rx.add(ctx, &rx.one(), &pp)?;
                let f = kx.make(ctx, &dp, &one_plus)?;
                let c = kx.from_coefficient(ctx, field.read_quad(coefficient)?)?;
                kx.mul(ctx, &c, &f)?
            }
            Piece::RootSum { .. } => return fail(Code::VerificationFailed, "a root sum in a familiar group"),
        };
        sum = kx.add(ctx, &sum, &term)?;
    }
    Ok(sum)
}

/// A Q(x) value read in K(x).
fn embed<F: RealField>(ctx: &mut Ctx, o: &FormalDomain, field: &F, q: &QFraction) -> Res<Fraction<F::E>> {
    let rx = PolyRing::new(field.clone(), &o.x.variable)?;
    let read = |c: &mut Ctx, p: &QPoly| -> Res<Poly<F::E>> {
        let v = p
            .coefficients()
            .iter()
            .map(|e| field.rational(c, e))
            .collect::<Res<Vec<_>>>()?;
        rx.make(c, v)
    };
    let (n, d) = (read(ctx, q.numerator())?, read(ctx, q.denominator())?);
    FractionField::new(rx.clone()).make(ctx, &n, &d)
}

/// Proves log groups by exact differentiation: they cover each canonical factor of `terms` exactly once, and each
/// group has, in its own field, the derivative of the factors it replaces (their traces). Returns the log part's
/// derivative in Q(variable).
pub fn check_groups(
    ctx: &mut Ctx,
    o: &FormalDomain,
    terms: &[(usize, &RootLogTerm)],
    groups: &[Group],
    positivity: Positivity,
) -> Res<QFraction> {
    let failed = Code::VerificationFailed;
    let term = |i: usize| terms.iter().find(|(j, _)| *j == i).map(|(_, t)| *t);
    let mut expected = Vec::new();
    for &(i, t) in terms {
        let Some(fac) = factor_rational(ctx, &o.z, &t.modulus)? else {
            return fail(failed, "zero log modulus");
        };
        expected.extend(fac.factors.into_iter().map(|(f, _)| (i, f)));
    }
    let seen: Vec<(usize, QPoly)> = groups
        .iter()
        .flat_map(|g| g.factors.iter().map(|f| (f.term, f.modulus.clone())))
        .collect();
    let covered = seen.len() == expected.len() && expected.iter().all(|e| seen.iter().filter(|s| *s == e).count() == 1);
    demand(covered, failed, "readable factor coverage")?;
    let ra = residue_ring(o)?;
    let mut total = o.fractions.zero();
    for g in groups {
        let mut traces = o.fractions.zero();
        for f in &g.factors {
            let Some(t) = term(f.term) else {
                return fail(failed, "readable factor coverage");
            };
            let (w, s) = (
                residue_mod(ctx, o, &f.modulus)?,
                reduce_argument(ctx, o, &t.argument, &f.modulus)?,
            );
            let tr = certify_term(ctx, o, &ra, &f.modulus, &w, &s)?.trace;
            traces = o.fractions.add(ctx, &traces, &tr)?;
        }
        total = o.fractions.add(ctx, &total, &traces)?;
        if g.field.is_zero() {
            demand(g.pieces.len() == g.factors.len(), failed, "one root sum per factor")?;
            for (p, f) in g.pieces.iter().zip(&g.factors) {
                let Some(t) = term(f.term) else {
                    return fail(failed, "readable factor coverage");
                };
                let s = reduce_argument(ctx, o, &t.argument, &f.modulus)?;
                let same = matches!(p, Piece::RootSum { modulus, argument } if *modulus == f.modulus && *argument == s);
                demand(same, failed, "root sum piece")?;
            }
        } else if g.field.is_one() {
            let d = group_derivative(ctx, o, &RationalField, &g.pieces, positivity)?;
            demand(
                d == embed(ctx, o, &RationalField, &traces)?,
                failed,
                "readable group derivative",
            )?;
        } else {
            let k = QuadraticField::new(&g.field)?;
            let d = group_derivative(ctx, o, &k, &g.pieces, positivity)?;
            demand(d == embed(ctx, o, &k, &traces)?, failed, "readable group derivative")?;
        }
    }
    Ok(total)
}

/// Proves a readable form by exact differentiation against the integrand, and re-proves its conditions.
pub fn check_readable(
    ctx: &mut Ctx,
    o: &FormalDomain,
    normalization: &Normalization,
    candidate: &Candidate,
    readable: &Readable,
) -> Res<()> {
    let failed = Code::VerificationFailed;
    demand(
        candidate.input == normalization.integrand,
        failed,
        "candidate integrand",
    )?;
    demand(
        readable.rational_part == candidate.rational_part,
        failed,
        "readable rational part",
    )?;
    let terms: Vec<(usize, &RootLogTerm)> = candidate.terms.iter().enumerate().collect();
    let logs = check_groups(ctx, o, &terms, &readable.groups, Positivity::WholeLine)?;
    let rational = o.fractions.derivative(ctx, &candidate.rational_part)?;
    let total = o.fractions.add(ctx, &rational, &logs)?;
    demand(
        total == normalization.integrand,
        failed,
        "readable derivative differs from the integrand",
    )?;
    demand(
        readable.conditions == conditions(ctx, o, normalization, candidate)?,
        failed,
        "readable conditions",
    )
}

#[cfg(test)]
extern crate std;
#[cfg(test)]
mod tests;
