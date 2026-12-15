// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L39 (PORT4 G15a): the proof of an algebraic answer, self-contained, and its check, which runs no producer (owner
//! decisions of 2026-12-13: fully strict negatives; elementary answers with their inverses; kinds 11 and 12).
//!
//! - **The problem:** the tower over Q(x) (each level's variable and relation) and h. The proof holds the same tower
//!   with each level's admission evidence (Trager's, Lecerf's and the univariate certificates, checked without
//!   factoring when the tower is rebuilt), so K is a field.
//! - **C inside K** ([`crate::alg_proof`]): C's tower and c ∈ K.
//! - **Elementary:** the log part g + Σ Tr(w·log F)/deg r, whose derivative is h.
//! - **Not elementary,** with the curve: θ ∈ K and the inverse of the matrix of θⁱcʲ over Q(x) (so these N elements
//!   are a basis: μ is c's minimal polynomial over Q(x), hence irreducible over Q, and θ's relation of degree
//!   n = N/deg μ over C(x) is its minimal polynomial; owner decision 8 of 2026-12-13 needs nothing more), each chart
//!   order by its basis and inverse (closed under multiplication, holding 1, its traces checked by Newton's
//!   identities) with its maximality certificate ([`crate::alg_maximal`]), and the reason:
//!   - a nonzero holomorphic remainder: the log part (any weights and arguments), φ = h − its derivative nonzero
//!     and φ·dx holomorphic ([`crate::alg_obstruction::holomorphic`]);
//!   - an infinity obstruction ([`crate::alg_obstruction`]).
//!
//! A non-torsion residue divisor (PORT4 G15c) has no proof yet.

extern crate alloc;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use crate::alg_basis::Scope;
use crate::alg_curve::{
    AlgebraicCurve, CurveOrder, CurveScalar, CurveSetting, ProofSource, order_from_lattice, proof_coordinates,
};
use crate::alg_decision::{Answer, Decision, Path};
use crate::alg_factor::check_level;
use crate::alg_geometry::CurveGeometry;
use crate::alg_infinity::Reducer;
use crate::alg_lattice::Lattice;
use crate::alg_log_term::{log_inputs, split_extension};
use crate::alg_matrix::Matrix;
use crate::alg_maximal::{Maximality, certify_maximality, verify_maximality};
use crate::alg_non_torsion::{NonTorsion, Prefer, certify_non_torsion, verify_non_torsion};
use crate::alg_obstruction::{Obstruction, certify_obstruction, holomorphic, verify_obstruction};
use crate::alg_primitive::{native_primitive, primitive};
use crate::alg_proof::{LogPart, ProofConstants, embed, native_log_part, proof_constants, remainder, trace_log_part};
use crate::algebraic::{Alg, AlgebraicTower, Irreducibility, RationalFunctions};
use crate::execution::{Code, Ctx, Res, demand};
use crate::field::RationalField;
use crate::field::Ring;
use crate::irreducible::find_shortcut;
use crate::mv_factor::{Evidence, Factored};
use crate::nf_proof::AlgebraicFactorization;
use crate::poly::Poly;
use crate::tower::Element;
use crate::tower_factor::TowerFactorization;
use crate::univariate::Certified;

const FAIL: Code = Code::VerificationFailed;

/// One level of a problem's tower.
#[derive(Clone, Debug, PartialEq)]
pub struct ProblemLevel {
    /// The generator's name.
    pub variable: String,
    /// Its relation over the field below.
    pub relation: Poly<Alg<Element>>,
}

/// An integrand on a tower over Q(x).
#[derive(Clone, Debug, PartialEq)]
pub struct AlgebraicProblem {
    /// The levels, bottom first.
    pub levels: Vec<ProblemLevel>,
    /// h.
    pub input: Alg<Element>,
}

/// A chart order by its basis (rows of chart coordinates) and the inverse of the transposed basis.
#[derive(Clone, Debug, PartialEq)]
pub struct ProofOrder {
    /// The basis.
    pub basis: Matrix<CurveScalar>,
    /// The inverse of its transpose.
    pub inverse: Matrix<CurveScalar>,
    /// Its maximality certificate.
    pub maximality: Maximality,
}

/// The curve of a negative proof.
#[derive(Clone, Debug, PartialEq)]
pub struct CurveProof {
    /// θ.
    pub primitive: Alg<Element>,
    /// The inverse of θⁱcʲ's coordinate matrix over Q(x).
    pub inverse: Matrix<Element>,
    /// O_fin.
    pub finite: ProofOrder,
    /// O_∞.
    pub infinity: ProofOrder,
}

/// Why an integral is not elementary.
#[derive(Clone, Debug)]
pub enum Reason {
    /// A nonzero holomorphic remainder after the log part.
    Holomorphic(LogPart),
    /// Principal parts at infinity that no function removes.
    Infinity(Box<Obstruction>),
    /// A residue divisor that is not torsion (PORT4 G15c).
    NonTorsion(Box<NonTorsion>),
}

/// The answer.
#[derive(Clone, Debug)]
pub enum ProofAnswer {
    /// An antiderivative (kind 11).
    Elementary(LogPart),
    /// Not elementary (kind 12).
    NotElementary(Box<CurveProof>, Reason),
}

/// A proof (module docs).
#[derive(Clone, Debug)]
pub struct AlgebraicProof {
    /// K with its admission evidence.
    pub tower: AlgebraicTower<RationalFunctions>,
    /// h.
    pub input: Alg<Element>,
    /// C inside K.
    pub constants: ProofConstants,
    /// The answer.
    pub answer: ProofAnswer,
}

/// The problem a proof answers.
pub fn problem(proof: &AlgebraicProof) -> AlgebraicProblem {
    AlgebraicProblem {
        levels: proof
            .tower
            .levels()
            .iter()
            .map(|l| ProblemLevel {
                variable: l.variable.clone(),
                relation: l.relation.clone(),
            })
            .collect(),
        input: proof.input.clone(),
    }
}

/// A chart order from its proof: the inverse checked, the tables recomputed (closure, traces), 1 ∈ O, and the
/// maximality certificate checked.
fn check_order(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &crate::alg_curve::CurveCoordinates,
    infinity: bool,
    o: &ProofOrder,
) -> Res<CurveOrder> {
    let f = s.chart_of(infinity);
    let n = curve.degree;
    demand(
        o.basis.len() == n && o.inverse.len() == n && o.basis.iter().chain(&o.inverse).all(|row| row.len() == n),
        FAIL,
        "proof order dimensions",
    )?;
    for (i, row) in o.inverse.iter().enumerate() {
        for (j, b) in o.basis.iter().enumerate() {
            let mut acc = f.zero();
            for (a, v) in row.iter().zip(b) {
                let t = f.mul(ctx, a, v)?;
                acc = f.add(ctx, &acc, &t)?;
            }
            demand(
                acc == if i == j { f.one() } else { f.zero() },
                FAIL,
                "proof order inverse",
            )?;
        }
    }
    for row in &o.inverse {
        demand(*row[0].denominator() == f.ring.one(), FAIL, "proof order holds 1")?;
    }
    let lattice = Lattice::from_basis(o.basis.clone(), o.inverse.clone(), f.ring.one());
    let order = order_from_lattice(ctx, s, curve, infinity, lattice)?;
    verify_maximality(ctx, s, &order, &o.maximality)?;
    Ok(order)
}

/// Checks a proof against its separately supplied problem.
pub fn check_proof(ctx: &mut Ctx, problem: &AlgebraicProblem, proof: &AlgebraicProof) -> Res<()> {
    let levels = proof.tower.levels();
    demand(
        levels.len() == problem.levels.len()
            && levels
                .iter()
                .zip(&problem.levels)
                .all(|(l, p)| l.variable == p.variable && l.relation == p.relation)
            && proof.input == problem.input,
        FAIL,
        "the proof belongs to another problem",
    )?;
    let owner = proof.tower.top();
    owner.check(&proof.input)?;
    let k = embed(ctx, owner, &proof.constants)?;
    match &proof.answer {
        ProofAnswer::Elementary(part) => {
            let phi = remainder(ctx, &k, &proof.input, part)?;
            demand(
                owner.is_zero(&phi),
                FAIL,
                "the answer differentiates back to the integrand",
            )
        }
        ProofAnswer::NotElementary(c, reason) => {
            let source = ProofSource {
                number_field: proof.constants.field.clone(),
                powers: k.powers.clone(),
                primitive: c.primitive.clone(),
            };
            let s = CurveSetting::proof(&proof.tower, &source, Scope::Outside)?;
            let coordinates = proof_coordinates(ctx, &s, c.inverse.clone())?;
            let finite = check_order(ctx, &s, &coordinates, false, &c.finite)?;
            let infinity = check_order(ctx, &s, &coordinates, true, &c.infinity)?;
            let curve = AlgebraicCurve {
                coordinates,
                finite,
                infinity,
            };
            match reason {
                Reason::Holomorphic(part) => {
                    let phi = remainder(ctx, &k, &proof.input, part)?;
                    demand(!owner.is_zero(&phi), FAIL, "a nonzero remainder")?;
                    demand(holomorphic(ctx, &s, &curve, &phi)?, FAIL, "a holomorphic remainder")
                }
                Reason::Infinity(o) => verify_obstruction(ctx, &s, &curve, &proof.input, o),
                Reason::NonTorsion(nt) => verify_non_torsion(ctx, &s, &curve, c, &proof.input, nt),
            }
        }
    }
}

// ---- The producer. ----

fn proof_order(ctx: &mut Ctx, s: &CurveSetting<'_>, order: &CurveOrder) -> Res<ProofOrder> {
    Ok(ProofOrder {
        basis: order.lattice.basis.clone(),
        inverse: order.lattice.inverse.clone(),
        maximality: certify_maximality(ctx, s, order)?,
    })
}

fn curve_proof(ctx: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve) -> Res<Box<CurveProof>> {
    Ok(Box::new(CurveProof {
        primitive: s.primitive()?.clone(),
        inverse: curve.coordinates.inverse.clone(),
        finite: proof_order(ctx, s, &curve.finite)?,
        infinity: proof_order(ctx, s, &curve.infinity)?,
    }))
}

fn path_part(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    k: &crate::alg_proof::Embedded<'_>,
    path: &Path,
) -> Res<LogPart> {
    let extension = split_extension(ctx, s, &path.split)?;
    let (trace, native) = log_inputs(ctx, extension, &path.logarithms)?;
    let base = primitive(ctx, s, curve, &path.field_part, &trace)?;
    let p = native_primitive(ctx, s, base, &native)?;
    native_log_part(ctx, s, k, &p)
}

/// The proof of G13's decision of ∫h dx on a native curve (producer).
pub fn prove(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    geometry: &CurveGeometry,
    reducer: &Reducer,
    input: &Alg<Element>,
    decision: &Decision,
) -> Res<AlgebraicProof> {
    prove_by(ctx, s, curve, geometry, reducer, input, decision, Prefer::Default)
}

/// [`prove`], a non-torsion answer by the preferred route (G15c's harness proves both routes).
#[allow(clippy::too_many_arguments)]
pub fn prove_by(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    _geometry: &CurveGeometry,
    reducer: &Reducer,
    input: &Alg<Element>,
    decision: &Decision,
    prefer: Prefer,
) -> Res<AlgebraicProof> {
    let constants = proof_constants(s)?;
    let answer = {
        let k = embed(ctx, s.owner, &constants)?;
        match decision {
            Decision::GenusZero(e) => ProofAnswer::Elementary(trace_log_part(ctx, s, &k, &e.primitive)?),
            Decision::Elementary(_, a) => ProofAnswer::Elementary(match &**a {
                Answer::Trace(e) => trace_log_part(ctx, s, &k, &e.primitive)?,
                Answer::Native(e) => native_log_part(ctx, s, &k, &e.primitive)?,
            }),
            Decision::Holomorphic(path, ..) => {
                let part = path_part(ctx, s, curve, &k, path)?;
                ProofAnswer::NotElementary(curve_proof(ctx, s, curve)?, Reason::Holomorphic(part))
            }
            Decision::Infinity(reduction) => {
                let o = certify_obstruction(ctx, s, curve, reduction, &reducer.normal)?;
                ProofAnswer::NotElementary(curve_proof(ctx, s, curve)?, Reason::Infinity(Box::new(o)))
            }
            Decision::NonTorsion(path) => {
                let c = curve_proof(ctx, s, curve)?;
                let nt = certify_non_torsion(ctx, s, curve, &c, &reducer.normal, path, prefer)?;
                ProofAnswer::NotElementary(c, Reason::NonTorsion(Box::new(nt)))
            }
        }
    };
    let (tower, constants) = compacted(ctx, s.owner.tower, constants)?;
    Ok(AlgebraicProof {
        tower,
        input: input.clone(),
        constants,
        answer,
    })
}

// ---- Shorter irreducibility certificates (owner decision 10 of 2026-12-13). ----

type Visit<'v> = &'v mut dyn FnMut(&mut Ctx, &mut Certified) -> Res<()>;

fn visit_factored(ctx: &mut Ctx, f: &mut Factored, v: Visit<'_>) -> Res<()> {
    match &mut f.evidence {
        Evidence::Linear => Ok(()),
        Evidence::Univariate(c) => v(ctx, c),
        Evidence::Bivariate { image, .. } | Evidence::Line { image, .. } | Evidence::Multivariate { image, .. } => {
            v(ctx, image)
        }
    }
}

fn visit_tower_factorization(ctx: &mut Ctx, t: &mut TowerFactorization, v: Visit<'_>) -> Res<()> {
    for c in &mut t.components {
        visit_factored(ctx, &mut c.factored, v)?;
    }
    Ok(())
}

fn visit_trager(
    ctx: &mut Ctx,
    f: &mut AlgebraicFactorization<Alg<Element>, TowerFactorization>,
    v: Visit<'_>,
) -> Res<()> {
    if let Some(b) = &mut f.base {
        visit_tower_factorization(ctx, b, v)?;
    }
    for c in &mut f.components {
        visit_trager(ctx, &mut c.parent, v)?;
    }
    if let Some(r) = &mut f.rest {
        visit_trager(ctx, r, v)?;
    }
    Ok(())
}

/// Every univariate certificate of a proof's tower and constants, in order.
fn visit(
    ctx: &mut Ctx,
    tower: &mut [crate::algebraic::Level<Element, TowerFactorization>],
    constants: &mut [crate::algebraic::Level<crate::rational::Rational, crate::mv_factor::RationalFactorEvidence>],
    v: Visit<'_>,
) -> Res<()> {
    for l in tower {
        match &mut l.irreducible {
            Irreducibility::Base(f) => visit_tower_factorization(ctx, f, v)?,
            Irreducibility::Trager(f) => visit_trager(ctx, f, v)?,
            _ => {}
        }
    }
    for l in constants {
        if let Irreducibility::Base(e) = &mut l.irreducible {
            for p in &mut e.parts {
                v(ctx, &mut p.certified)?;
            }
        }
    }
    Ok(())
}

/// A single irreducible factor's certificate replaced by a shortcut when one is found (patterns, then the
/// large-prime-factor witness; otherwise the full certificate stays).
fn compact(ctx: &mut Ctx, c: &mut Certified) -> Res<()> {
    if c.factors.len() == 1
        && c.factors[0].len() >= 3
        && c.shortcut.is_none()
        && let Some(s) = find_shortcut(ctx, &c.factors[0])?
    {
        c.shortcut = Some(s);
        c.certificate = None;
    }
    Ok(())
}

/// The tower and C with their admission evidence compacted, both checked again.
fn compacted(
    ctx: &mut Ctx,
    t: &AlgebraicTower<RationalFunctions>,
    c: ProofConstants,
) -> Res<(AlgebraicTower<RationalFunctions>, ProofConstants)> {
    let (mut levels, mut cl) = (t.levels().to_vec(), c.field.levels().to_vec());
    visit(ctx, &mut levels, &mut cl, &mut compact)?;
    Ok((
        AlgebraicTower::with_levels(ctx, t.base().clone(), levels, &mut check_level)?,
        ProofConstants {
            field: AlgebraicTower::with_levels(ctx, RationalField, cl, &mut check_level)?,
            image: c.image,
        },
    ))
}

/// How a proof's irreducible univariate images are certified: (degree patterns, large-prime witnesses, the full
/// certificate).
pub fn irreducibility_counts(ctx: &mut Ctx, proof: &AlgebraicProof) -> Res<[usize; 3]> {
    let mut counts = [0usize; 3];
    let (mut levels, mut cl) = (proof.tower.levels().to_vec(), proof.constants.field.levels().to_vec());
    visit(ctx, &mut levels, &mut cl, &mut |_, c: &mut Certified| {
        match &c.shortcut {
            Some(crate::irreducible::Shortcut::Patterns(_)) => counts[0] += 1,
            Some(crate::irreducible::Shortcut::Witness { .. }) => counts[1] += 1,
            None if c.certificate.is_some() => counts[2] += 1,
            None => {}
        }
        Ok(())
    })?;
    Ok(counts)
}

#[cfg(test)]
mod tests;
