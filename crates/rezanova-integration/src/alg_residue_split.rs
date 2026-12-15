// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L28 (PORT4 G11): residues over their splitting field and their rational relations (ports of
//! `core/algebraic-residue-splitting.ts` and `core/algebraic-residue-relations.ts`).
//!
//! - The splitting field C′ of the residue polynomial (G4, TypeScript's route); when C′ ≠ C, the curve moved to C′
//!   (G9's base change) and h with it, and the residues taken there again by evaluation (cheap: the places over C′ are
//!   needed anyway, for the divisors); each nonzero residue identified with a root in C′ by descent through its place's
//!   residue field.
//! - The relations: the residues' coordinates over Q as columns, Gauss–Jordan's pivots (the first rationally
//!   independent residues in place order, whatever basis of C′ is used, so the divisors and their class orders are
//!   TypeScript's), every residue's coordinates in that basis, their common denominator m, and per basis element the
//!   degree-zero divisor Σ m·coordinate·P.

extern crate alloc;

use alloc::vec::Vec;

use crate::alg_base_change::{BaseChange, base_change};
use crate::alg_basis::Scope;
use crate::alg_curve::{AlgebraicCurve, CurveSetting};
use crate::alg_diff_residue::{DifferentialResidues, Residue, differential_residues};
use crate::alg_divisor::{Divisor, DivisorEntry, construct_divisor};
use crate::alg_embed::Embedding;
use crate::alg_ideal::Orders;
use crate::alg_place;
use crate::alg_quotient::{QuotientParts, map_value};
use crate::algebraic::Alg;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::integer::igcd;
use crate::linear::{LinearSystem, Outcome, solve_linear_system};
use crate::nf_relative::NumberField;
use crate::nf_split::{Splitting, split};
use crate::rational::Rational;
use crate::tower::Element;
use rezanova_bigint::BigInt;

/// The residues over their splitting field (TypeScript's `AlgebraicResidueSplitting`, kept to its results).
#[derive(Clone, Debug)]
pub struct ResidueSplitting {
    /// C′ and the residue polynomial's roots there.
    pub splitting: Splitting,
    /// The curve over C′, when C′ ≠ C.
    pub change: Option<BaseChange>,
    /// h on the active curve.
    pub input: Alg<Element>,
    /// The residues on the active curve.
    pub residues: DifferentialResidues,
    /// Each entry's root index (none for a zero residue).
    pub indices: Vec<Option<usize>>,
    /// Each entry's value in C′ (zero for a zero residue).
    pub values: Vec<Alg<Rational>>,
}

impl ResidueSplitting {
    /// The active curve and its setting, passed to `f`.
    pub fn with_active<T>(
        &self,
        source: &CurveSetting<'_>,
        curve: &AlgebraicCurve,
        scope: Scope,
        f: &mut dyn FnMut(&CurveSetting<'_>, &AlgebraicCurve) -> Res<T>,
    ) -> Res<T> {
        match &self.change {
            None => f(source, curve),
            Some(change) => {
                let t = change.setting(scope)?;
                let c = change.curve();
                f(&t, &c)
            }
        }
    }
}

/// The places at infinity of a curve (the decomposition over u).
pub(crate) fn infinity_places(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
) -> Res<alg_place::PlaceDecomposition> {
    let u = s.chart.ring.x(ctx)?;
    let orders = Orders {
        finite: &curve.finite,
        infinity: &curve.infinity,
    };
    alg_place::decompose_places(ctx, s, orders, &u, true)
}

/// TypeScript's `splitAlgebraicResiduesWithin`.
pub fn split_residues(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    scope: Scope,
    original: &DifferentialResidues,
) -> Res<ResidueSplitting> {
    let splitting = split(ctx, s.constants_tower(), "residue", &original.polynomial)?;
    split_residues_with(ctx, s, curve, scope, original, splitting)
}

/// [`split_residues`] with the residue polynomial's splitting field already computed.
pub fn split_residues_with(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    scope: Scope,
    original: &DifferentialResidues,
    splitting: Splitting,
) -> Res<ResidueSplitting> {
    let target = splitting.target.top();
    let identity = target.degree()? == s.c.degree()?;
    let (change, input, residues) = if identity {
        (None, original.input.clone(), original.clone())
    } else {
        let generator = s.c.generator(ctx)?;
        let image = splitting.embedding.map(ctx, &s.c, &target, &generator)?;
        let change = base_change(ctx, s, curve, &splitting.target, &image)?;
        let (input, residues) = {
            let t = change.setting(scope)?;
            let active = change.curve();
            let parts = QuotientParts {
                source: s,
                curve,
                change: &change,
                target: &t,
                embedding: &splitting.embedding,
            };
            let input = map_value(ctx, &parts, &original.input)?;
            let infinity = infinity_places(ctx, &t, &active)?;
            let residues = differential_residues(ctx, &t, &active, &infinity, &input)?;
            (input, residues)
        };
        (Some(change), input, residues)
    };
    let mut indices = Vec::with_capacity(residues.entries.len());
    let mut values = Vec::with_capacity(residues.entries.len());
    for e in &residues.entries {
        if e.minimal.is_none() {
            indices.push(None);
            values.push(target.zero());
            continue;
        }
        let lift = Embedding::ancestor(ctx, 1, 3)?;
        let (low, high) = (e.place.residue.field(1)?, e.place.residue.field(3)?);
        let mut found = None;
        for (j, root) in splitting.roots.iter().enumerate() {
            if lift.map(ctx, &low, &high, root)? == e.value {
                found = Some(j);
                break;
            }
        }
        let Some(j) = found else {
            return fail(
                Code::VerificationFailed,
                "complete split residue does not descend to its splitting constants",
            );
        };
        indices.push(Some(j));
        values.push(splitting.roots[j].clone());
    }
    Ok(ResidueSplitting {
        splitting,
        change,
        input,
        residues,
        indices,
        values,
    })
}

// ---- Relations over Q (TypeScript's `algebraic-residue-relations`). ----

/// The residues' rational relations (TypeScript's `AlgebraicResidueRelations`, kept to its results).
#[derive(Clone, Debug)]
pub struct ResidueRelations {
    /// The entries whose residues form the Q-basis (Gauss–Jordan's pivots).
    pub basis_indices: Vec<usize>,
    /// Every entry's coordinates in that basis.
    pub coordinates: Vec<Vec<Rational>>,
    /// Their common denominator m > 0.
    pub denominator: BigInt,
    /// Per basis element, Σ m·coordinate·P (degree zero), on the active curve.
    pub divisors: Vec<Divisor>,
}

fn rational_columns(ctx: &mut Ctx, field: &NumberField<'_>, values: &[Alg<Rational>]) -> Res<Vec<Vec<Rational>>> {
    let mut out = Vec::with_capacity(values.len());
    for v in values {
        out.push(field.coordinates(ctx, v)?);
    }
    Ok(out)
}

fn system(columns: &[&Vec<Rational>], rhs: Option<&Vec<Rational>>, rows: usize) -> LinearSystem<Rational> {
    LinearSystem {
        columns: columns.len(),
        matrix: (0..rows)
            .map(|i| columns.iter().map(|c| c[i].clone()).collect())
            .collect(),
        rhs: match rhs {
            Some(r) => r.clone(),
            None => (0..rows).map(|_| Rational::zero()).collect(),
        },
    }
}

/// TypeScript's `combineAlgebraicResiduesWithin`, the divisors on the active curve (`active`, its setting).
pub fn residue_relations(ctx: &mut Ctx, active: &CurveSetting<'_>, split: &ResidueSplitting) -> Res<ResidueRelations> {
    let field = split.splitting.target.top();
    value_relations(ctx, active, &field, &split.residues.entries, &split.values)
}

/// The relations of one value per entry (in `field`, height one over Q): Gauss–Jordan's pivots, every value's
/// coordinates in that basis, their common denominator m and per basis element Σ m·coordinate·P (degree zero) on the
/// active curve. G11's residues over C′, or G16's normalized traces over a rupture field.
pub fn value_relations(
    ctx: &mut Ctx,
    active: &CurveSetting<'_>,
    field: &NumberField<'_>,
    residues: &[Residue],
    values: &[Alg<Rational>],
) -> Res<ResidueRelations> {
    demand(
        residues.len() == values.len(),
        Code::VerificationFailed,
        "one relation value per residue entry",
    )?;
    let columns = rational_columns(ctx, field, values)?;
    let rows = field.degree()?;
    let all: Vec<&Vec<Rational>> = columns.iter().collect();
    let elimination = solve_linear_system(ctx, &RationalField, &system(&all, None, rows))?;
    demand(
        matches!(elimination.outcome, Outcome::Consistent { .. }),
        Code::VerificationFailed,
        "homogeneous rational residue relation system",
    )?;
    let basis_indices = elimination.pivots.clone();
    let basis: Vec<&Vec<Rational>> = basis_indices.iter().map(|&i| &columns[i]).collect();
    let mut coordinates = Vec::with_capacity(columns.len());
    for column in &columns {
        let solution = solve_linear_system(ctx, &RationalField, &system(&basis, Some(column), rows))?;
        let Outcome::Consistent { particular, nullspace } = solution.outcome else {
            return fail(Code::VerificationFailed, "complete rational residue span");
        };
        demand(
            nullspace.is_empty(),
            Code::VerificationFailed,
            "complete rational residue span",
        )?;
        coordinates.push(particular);
    }
    let mut m = BigInt::from(1u32);
    for row in &coordinates {
        for q in row {
            let g = igcd(ctx, &m, q.denominator())?;
            m = crate::integer::iexact(ctx, &m, &g)?;
            m = crate::integer::imul(ctx, &m, q.denominator())?;
        }
    }
    let mut divisors = Vec::with_capacity(basis_indices.len());
    for j in 0..basis_indices.len() {
        let mut entries = Vec::with_capacity(coordinates.len());
        for (e, row) in residues.iter().zip(&coordinates) {
            let q = &row[j];
            let k = crate::integer::iexact(ctx, &m, q.denominator())?;
            let k = crate::integer::imul(ctx, &k, q.numerator())?;
            let Some(coefficient) = k.to_i64() else {
                return fail(Code::InvalidInput, "divisor coefficient size");
            };
            entries.push(DivisorEntry {
                place: e.place.clone(),
                coefficient,
            });
        }
        let d = construct_divisor(ctx, active, &entries)?;
        demand(
            d.degree == 0,
            Code::VerificationFailed,
            "residue-weighted degree-zero combined divisor",
        )?;
        divisors.push(d);
    }
    Ok(ResidueRelations {
        basis_indices,
        coordinates,
        denominator: m,
        divisors,
    })
}

/// Checks the relations: every residue rebuilt from the basis over Q, the basis independent, m the least common
/// denominator.
pub fn verify_residue_relations(ctx: &mut Ctx, split: &ResidueSplitting, proof: &ResidueRelations) -> Res<()> {
    let target = split.splitting.target.top();
    verify_value_relations(ctx, &target, &split.values, proof)
}

/// [`verify_residue_relations`] for any values in `field` (the divisors are rebuilt by the caller).
pub fn verify_value_relations(
    ctx: &mut Ctx,
    target: &NumberField<'_>,
    values: &[Alg<Rational>],
    proof: &ResidueRelations,
) -> Res<()> {
    demand(
        values.len() == proof.coordinates.len(),
        Code::VerificationFailed,
        "one coordinate row per value",
    )?;
    for (value, row) in values.iter().zip(&proof.coordinates) {
        let mut acc = target.zero();
        for (q, &i) in row.iter().zip(&proof.basis_indices) {
            let k = target.rational(ctx, q)?;
            let t = target.mul(ctx, &k, &values[i])?;
            acc = target.add(ctx, &acc, &t)?;
        }
        demand(
            acc == *value,
            Code::VerificationFailed,
            "residue native reconstruction over Q",
        )?;
    }
    let columns = rational_columns(ctx, target, values)?;
    let rows = target.degree()?;
    let basis: Vec<&Vec<Rational>> = proof.basis_indices.iter().map(|&i| &columns[i]).collect();
    let rank = solve_linear_system(ctx, &RationalField, &system(&basis, None, rows))?;
    demand(
        rank.pivots.len() == basis.len(),
        Code::VerificationFailed,
        "residue basis rationally independent",
    )?;
    demand(
        proof.denominator > BigInt::from(0u32),
        Code::VerificationFailed,
        "complete canonical positive residue denominator",
    )?;
    for q in proof.coordinates.iter().flatten() {
        let r = crate::integer::irem(ctx, &proof.denominator, q.denominator())?;
        demand(
            r.is_zero(),
            Code::VerificationFailed,
            "residue common denominator exactness",
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
