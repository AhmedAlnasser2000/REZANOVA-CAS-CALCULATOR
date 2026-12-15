// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L60 (PORT4 G16): the residues over rupture fields, when one adjoined root does not split the residue polynomial
//! (owner decision G16-1 of 2026-12-15, route A: the full splitting field is never built).
//!
//! **The theorem** (Combot, *Computing linear relations between polynomial roots*, Math. Comp. 95 (2026), Lemma 3
//! and Props. 8–9, for Q and hyperelliptic curves; for any curve over a number field C by the same projection
//! argument on V ⊗ Pic⁰): let V be the Q-span of r's residues and, for a root α of a residue factor, M_α the
//! normalized trace to C(α) (the average over α's stabilizer). The M_α are orthogonal projections whose images span
//! V, so they have no common kernel. With one rupture field L = C(α) per residue factor (a factor with a root in the
//! first field is covered by it):
//! - **Refusal** (Claim A): for every Q-linear ψ on L, T_ψ = Σ_P ψ(ntr_L ρ(P))·P is torsion when ∫r dx is elementary
//!   (pulled back to C′ it is Σ_k ψ(ntr λ_k)·D_k over Trager's divisors; the norm brings torsion down to L). So one
//!   T_ψ that is not torsion proves the integral not elementary.
//! - **Completeness:** if every T_ψ over every field is torsion, so is every Trager divisor over C′, and the log part
//!   is Σ (1/N)·Tr_{L/C}(w·log F) with w in the span of the traces: one rational linear solve matching r·dx's residue
//!   at every place finds it (a solution exists; none is an internal failure, never an answer).
//!
//! Per field (G9's base change, G11's residues by evaluation): each residue's normalized trace is
//! −(subleading coefficient)/(degree) of its minimal polynomial over L (Combot, Prop. 1); G11's pivots on the traces'
//! rational coordinates give the trace divisors T₁, …, T_s (ψ a dual basis); G13's torsion loop tests them, its screen on
//! primes of residue degree one (the first good primes of a rupture field may be inert: D₅'s field took 7, 11 and 13 of
//! degree 5, 489 s, where primes of degree one take seconds). Then, for
//! each torsion T_m (order N_m, witness F_m) and basis trace b_a, δ_{m,a} = (1/N_m)·Tr_{L/C}(b_a·F_m′/F_m) ∈ K, and
//! the solve Σ u·δ ≡ r at every residue. Each term's weight is \[L:C\]·Σ_a u_{m,a}·b_a/N_m (the answer's traces are
//! normalized).

extern crate alloc;

use alloc::rc::Rc;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_curve::{AlgebraicCurve, CurveConstant, CurveSetting};
use crate::alg_diff_residue::{DifferentialResidues, differential_residues, evaluator, residue_at};
use crate::alg_log_term::{LogComponent, LogOutcome, Tested, log_derivative, test_divisors, verify_tested};
use crate::alg_primitive::{Extension, TraceLogInput, extension, root_extension};
use crate::alg_quotient::{QuotientParts, convert_value, map_value};
use crate::alg_residue_split::{ResidueRelations, infinity_places, value_relations, verify_value_relations};
use crate::algebraic::Alg;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, IntegralDomain, RationalField, Ring};
use crate::linear::{LinearSystem, Outcome, solve_linear_system};
use crate::nf_split::{Partial, SplitStep};
use crate::poly::Poly;
use crate::rational::Rational;
use crate::tower::Element;

const FAIL: Code = Code::VerificationFailed;

/// One rupture field with its trace divisors and their torsion.
#[derive(Clone, Debug)]
pub struct RuptureField {
    /// The residue factor R over C (irreducible, degree ≥ 2).
    pub factor: Poly<CurveConstant>,
    /// L = C(α) with the curve moved there.
    pub extension: Rc<Extension>,
    /// r moved to L.
    pub input: Alg<Element>,
    /// Its residues at the places over L.
    pub residues: DifferentialResidues,
    /// Each entry's normalized trace to L (zero for a zero residue).
    pub traces: Vec<CurveConstant>,
    /// The traces' relations over Q: the trace divisors.
    pub relations: ResidueRelations,
    /// G13's torsion loop on them (each weight set by the solve).
    pub tested: Tested,
}

/// How the route ended.
#[derive(Clone, Debug)]
pub enum RuptureOutcome {
    /// Field `.0`'s test ended at a divisor that is not torsion (or a refuting screen).
    Refused(usize),
    /// Every trace divisor is torsion.
    Complete {
        /// δ_{m,a} in K, field by field, component by component, basis trace by basis trace.
        derivatives: Vec<Alg<Element>>,
        /// u, one per δ.
        solution: Vec<Rational>,
        /// Σ u·δ in K.
        native: Alg<Element>,
    },
}

/// The route (module docs).
#[derive(Clone, Debug)]
pub struct RuptureRoute {
    /// The split's steps: one adjoined root does not split the residue polynomial.
    pub steps: Vec<SplitStep>,
    /// The fields, the first adjoined one first.
    pub fields: Vec<RuptureField>,
    /// The end.
    pub outcome: RuptureOutcome,
}

impl RuptureRoute {
    /// Whether every trace divisor is torsion.
    pub fn complete(&self) -> bool {
        matches!(self.outcome, RuptureOutcome::Complete { .. })
    }
}

/// The nonlinear residue factors over C, and per factor whether the first adjoined field holds one of its roots.
fn factors_and_cover(ctx: &mut Ctx, s: &CurveSetting<'_>, partial: &Partial) -> Res<Vec<(Poly<CurveConstant>, bool)>> {
    demand(
        partial.steps.len() == 2 && partial.steps[1].selected.is_some(),
        FAIL,
        "one adjoined root leaves a nonlinear residue factor",
    )?;
    let first = partial.field.top();
    let mut roots = Vec::new();
    for (p, _) in &partial.steps[1].factorization.factors {
        if p.degree() == 1 {
            let c0 = p.coefficient(0).cloned().unwrap_or_else(|| first.zero());
            roots.push(first.neg(ctx, &c0)?);
        }
    }
    let selected = partial.steps[0].selected;
    let mut out = Vec::new();
    for (i, (p, _)) in partial.steps[0].factorization.factors.iter().enumerate() {
        if p.degree() < 2 {
            continue;
        }
        let covered = if Some(i) == selected {
            true
        } else {
            let mut image = Vec::with_capacity(p.coefficients().len());
            for c in p.coefficients() {
                image.push(partial.embedding.map(ctx, &s.c, &first, c)?);
            }
            let mut hit = false;
            for root in &roots {
                let mut v = first.zero();
                for c in image.iter().rev() {
                    v = first.mul(ctx, &v, root)?;
                    v = first.add(ctx, &v, c)?;
                }
                if first.is_zero(&v) {
                    hit = true;
                    break;
                }
            }
            hit
        };
        out.push((p.clone(), covered));
    }
    demand(
        selected.is_some_and(|i| partial.steps[0].factorization.factors[i].0.degree() >= 2),
        FAIL,
        "the first adjoined factor",
    )?;
    Ok(out)
}

/// The fields: the first adjoined one (the split's own), then one per factor it does not cover.
fn extensions(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    partial: &Partial,
) -> Res<Vec<(Poly<CurveConstant>, Rc<Extension>)>> {
    let factors = factors_and_cover(ctx, s, partial)?;
    let selected = partial.steps[0].selected.unwrap_or(0);
    let first = partial.steps[0].factorization.factors[selected].0.clone();
    let mut out = Vec::new();
    let ext = extension(ctx, s, curve, &partial.field, partial.embedding.clone())?;
    out.push((first.clone(), Rc::new(ext)));
    for (p, covered) in factors {
        if covered {
            continue;
        }
        let (ext, _) = root_extension(ctx, s, curve, &p, "residue")?;
        out.push((p, Rc::new(ext)));
    }
    Ok(out)
}

/// r moved to L and its residues at the places over L.
fn moved_residues(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    ext: &Extension,
    remainder: &Alg<Element>,
) -> Res<(Alg<Element>, DifferentialResidues)> {
    let t = ext.change.setting(s.rules.scope)?;
    let active = ext.change.curve();
    let parts = QuotientParts {
        source: s,
        curve,
        change: &ext.change,
        target: &t,
        embedding: &ext.embedding,
    };
    let input = map_value(ctx, &parts, remainder)?;
    let infinity = infinity_places(ctx, &t, &active)?;
    let residues = differential_residues(ctx, &t, &active, &infinity, &input)?;
    Ok((input, residues))
}

/// ntr_L ρ = −(subleading coefficient)/(degree) of ρ's minimal polynomial over L, per entry.
fn traces(ctx: &mut Ctx, t: &CurveSetting<'_>, residues: &DifferentialResidues) -> Res<Vec<CurveConstant>> {
    let c = &t.c;
    let mut out = Vec::with_capacity(residues.entries.len());
    for e in &residues.entries {
        let Some(m) = &e.minimal else {
            out.push(c.zero());
            continue;
        };
        let d = m.degree();
        demand(d >= 1, FAIL, "residue minimal polynomial degree")?;
        let d = d as usize;
        let next = m.coefficient(d - 1).cloned().unwrap_or_else(|| c.zero());
        let k = c.of_integer(ctx, &BigInt::from(d as u64))?;
        let v = c.exact_divide(ctx, &next, &k)?;
        out.push(c.neg(ctx, &v)?);
    }
    Ok(out)
}

fn field_part(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    factor: Poly<CurveConstant>,
    ext: Rc<Extension>,
    remainder: &Alg<Element>,
) -> Res<RuptureField> {
    let (input, residues) = moved_residues(ctx, s, curve, &ext, remainder)?;
    let t = ext.change.setting(s.rules.scope)?;
    let active = ext.change.curve();
    let traces = traces(ctx, &t, &residues)?;
    let field = ext.change.constants.top();
    let relations = value_relations(ctx, &t, &field, &residues.entries, &traces)?;
    let zero = t.c.zero();
    let tested = test_divisors(ctx, &t, &active, &relations.divisors, true, &mut |_, _, _| {
        Ok(zero.clone())
    })?;
    Ok(RuptureField {
        factor,
        extension: ext,
        input,
        residues,
        traces,
        relations,
        tested,
    })
}

/// δ_{m,a} = (1/N_m)·Tr_{L/C}(b_a·F_m′/F_m) in K, for every field, torsion component and basis trace.
fn derivatives(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    fields: &[RuptureField],
) -> Res<Vec<Alg<Element>>> {
    let mut out = Vec::new();
    for f in fields {
        let t = f.extension.change.setting(s.rules.scope)?;
        for c in &f.tested.components {
            let q = log_derivative(ctx, &t, &c.factors)?;
            let n = t.c.of_integer(ctx, &c.order)?;
            for &i in &f.relations.basis_indices {
                let k = t.c.exact_divide(ctx, &f.traces[i], &n)?;
                let k = t.constant_native(ctx, &k)?;
                let v = t.owner.mul(ctx, &k, &q)?;
                let d = f.extension.with(ctx, s, curve, &mut |ctx, parts, quotient| {
                    let conversion = convert_value(ctx, parts, quotient, &v)?;
                    let value = quotient.algebra.make(ctx, &conversion.polynomial)?;
                    quotient.algebra.trace(ctx, &value)
                })?;
                out.push(d);
            }
        }
    }
    Ok(out)
}

/// The residue system: per place of r·dx (over C) and per rational coordinate of κ(P), Σ u·Res(δ) = Res(r).
fn system(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    residues: &DifferentialResidues,
    derivatives: &[Alg<Element>],
) -> Res<LinearSystem<Rational>> {
    let mut columns: Vec<Vec<Rational>> = Vec::with_capacity(derivatives.len());
    for d in derivatives {
        let ev = evaluator(ctx, s, curve, d)?;
        let mut column = Vec::new();
        for e in &residues.entries {
            let v = residue_at(ctx, s, curve, &ev, &e.place)?;
            column.extend(e.place.residue.field(3)?.coordinates(ctx, &v)?);
        }
        columns.push(column);
    }
    let mut rhs = Vec::new();
    for e in &residues.entries {
        rhs.extend(e.place.residue.field(3)?.coordinates(ctx, &e.value)?);
    }
    let rows = rhs.len();
    demand(
        columns.iter().all(|c| c.len() == rows),
        FAIL,
        "rupture residue system dimensions",
    )?;
    Ok(LinearSystem {
        columns: columns.len(),
        matrix: (0..rows)
            .map(|i| columns.iter().map(|c| c[i].clone()).collect())
            .collect(),
        rhs,
    })
}

/// Σ u·δ in K.
fn combine(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    derivatives: &[Alg<Element>],
    solution: &[Rational],
) -> Res<Alg<Element>> {
    demand(
        derivatives.len() == solution.len(),
        FAIL,
        "one coefficient per derivative",
    )?;
    let mut sum = s.owner.zero();
    for (d, u) in derivatives.iter().zip(solution) {
        if u.is_zero() {
            continue;
        }
        let k = s.c.rational(ctx, u)?;
        let k = s.constant_native(ctx, &k)?;
        let v = s.owner.mul(ctx, &k, d)?;
        sum = s.owner.add(ctx, &sum, &v)?;
    }
    Ok(sum)
}

/// Per field, per component: \[L:C\]·Σ_a u_{m,a}·b_a/N_m in L.
fn weights(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    fields: &[RuptureField],
    solution: &[Rational],
) -> Res<Vec<Vec<CurveConstant>>> {
    let mut at = 0usize;
    let mut out = Vec::with_capacity(fields.len());
    for f in fields {
        let t = f.extension.change.setting(s.rules.scope)?;
        let degree = t.c.of_integer(ctx, &BigInt::from(f.extension.degree() as u64))?;
        let mut per = Vec::with_capacity(f.tested.components.len());
        for c in &f.tested.components {
            let mut w = t.c.zero();
            for &i in &f.relations.basis_indices {
                let u = solution.get(at).ok_or_else(|| crate::execution::Error {
                    code: FAIL,
                    reason: "rupture solution length".into(),
                })?;
                at += 1;
                let k = t.c.rational(ctx, u)?;
                let v = t.c.mul(ctx, &k, &f.traces[i])?;
                w = t.c.add(ctx, &w, &v)?;
            }
            let n = t.c.of_integer(ctx, &c.order)?;
            let w = t.c.exact_divide(ctx, &w, &n)?;
            per.push(t.c.mul(ctx, &w, &degree)?);
        }
        out.push(per);
    }
    demand(at == solution.len(), FAIL, "rupture solution length")?;
    Ok(out)
}

/// The route for r (`residues` its residues over C) when `partial` shows one adjoined root does not split.
pub fn rupture_route(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    residues: &DifferentialResidues,
    remainder: &Alg<Element>,
    partial: Partial,
) -> Res<RuptureRoute> {
    ctx.producer("rupture_route")?;
    let mut fields = Vec::new();
    for (factor, ext) in extensions(ctx, s, curve, &partial)? {
        let f = field_part(ctx, s, curve, factor, ext, remainder)?;
        let refused = f.tested.end.is_some();
        fields.push(f);
        if refused {
            let at = fields.len() - 1;
            return Ok(RuptureRoute {
                steps: partial.steps,
                fields,
                outcome: RuptureOutcome::Refused(at),
            });
        }
    }
    let derivatives = derivatives(ctx, s, curve, &fields)?;
    let sys = system(ctx, s, curve, residues, &derivatives)?;
    let solved = solve_linear_system(ctx, &RationalField, &sys)?;
    let Outcome::Consistent { particular, .. } = solved.outcome else {
        return fail(FAIL, "rupture-field residues assembled (the projection theorem)");
    };
    let native = combine(ctx, s, &derivatives, &particular)?;
    let w = weights(ctx, s, &fields, &particular)?;
    for (f, ws) in fields.iter_mut().zip(w) {
        for (c, w) in f.tested.components.iter_mut().zip(ws) {
            c.weight = w;
        }
    }
    Ok(RuptureRoute {
        steps: partial.steps,
        fields,
        outcome: RuptureOutcome::Complete {
            derivatives,
            solution: particular,
            native,
        },
    })
}

/// Checks a route against `partial` (the split recomputed by the caller): the fields and their factors; each field's
/// residues, traces, relations and divisors recomputed; the torsion loop by G12's verifiers with the solved weights;
/// a refusal's end; or the derivatives recomputed, the solution satisfying the residue system, and Σ u·δ.
pub fn verify_rupture_route(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    residues: &DifferentialResidues,
    remainder: &Alg<Element>,
    partial: &Partial,
    route: &RuptureRoute,
) -> Res<()> {
    let expected = extensions(ctx, s, curve, partial)?;
    let n = match &route.outcome {
        RuptureOutcome::Refused(i) => *i + 1,
        RuptureOutcome::Complete { .. } => expected.len(),
    };
    demand(route.fields.len() == n && n <= expected.len(), FAIL, "rupture fields")?;
    let solution = match &route.outcome {
        RuptureOutcome::Complete { solution, .. } => Some(weights(ctx, s, &route.fields, solution)?),
        RuptureOutcome::Refused(_) => None,
    };
    for (i, (f, (factor, ext))) in route.fields.iter().zip(&expected).enumerate() {
        demand(f.factor == *factor, FAIL, "rupture field factor")?;
        let (input, rs) = moved_residues(ctx, s, curve, ext, remainder)?;
        demand(
            input == f.input
                && rs.entries.len() == f.residues.entries.len()
                && rs
                    .entries
                    .iter()
                    .zip(&f.residues.entries)
                    .all(|(a, b)| a.value == b.value && a.minimal == b.minimal),
            FAIL,
            "rupture field residues",
        )?;
        let t = ext.change.setting(s.rules.scope)?;
        let active = ext.change.curve();
        let tr = traces(ctx, &t, &rs)?;
        demand(tr == f.traces, FAIL, "rupture field traces")?;
        let field = ext.change.constants.top();
        verify_value_relations(ctx, &field, &f.traces, &f.relations)?;
        let rebuilt = value_relations(ctx, &t, &field, &rs.entries, &tr)?;
        demand(
            rebuilt.basis_indices == f.relations.basis_indices
                && rebuilt.denominator == f.relations.denominator
                && rebuilt.divisors.len() == f.relations.divisors.len(),
            FAIL,
            "rupture trace divisors",
        )?;
        let zero = t.c.zero();
        let ws: Vec<CurveConstant> = match &solution {
            Some(w) => w[i].clone(),
            None => f.tested.components.iter().map(|_| zero.clone()).collect(),
        };
        let mut weight = |_: &mut Ctx, m: usize, _: &BigInt| {
            ws.get(m).cloned().ok_or_else(|| crate::execution::Error {
                code: FAIL,
                reason: "rupture component weight".into(),
            })
        };
        let complete = verify_tested(
            ctx,
            &t,
            &active,
            &rebuilt.divisors,
            f.tested.hyperelliptic,
            &f.tested.components,
            f.tested.end.as_ref(),
            &mut weight,
        )?;
        let refused_here = matches!(route.outcome, RuptureOutcome::Refused(j) if j == i);
        demand(complete != refused_here, FAIL, "rupture field end")?;
    }
    if let RuptureOutcome::Complete {
        derivatives: ds,
        solution,
        native,
    } = &route.outcome
    {
        let expected = derivatives(ctx, s, curve, &route.fields)?;
        demand(expected == *ds, FAIL, "rupture derivatives")?;
        let sys = system(ctx, s, curve, residues, ds)?;
        for (row, rhs) in sys.matrix.iter().zip(&sys.rhs) {
            let mut acc = Rational::zero();
            for (a, u) in row.iter().zip(solution) {
                let v = a.mul(ctx, u)?;
                acc = acc.add(ctx, &v)?;
            }
            demand(acc == *rhs, FAIL, "rupture residues matched")?;
        }
        let sum = combine(ctx, s, ds, solution)?;
        demand(sum == *native, FAIL, "rupture log derivative")?;
    }
    Ok(())
}

/// The answer's trace-log terms: one per torsion component with a nonzero weight, over its field.
pub fn rupture_inputs(ctx: &mut Ctx, route: &RuptureRoute) -> Res<Vec<TraceLogInput>> {
    let mut out = Vec::new();
    for f in &route.fields {
        let k = f.extension.change.constants.top();
        for c in &f.tested.components {
            if k.is_zero(&c.weight) {
                continue;
            }
            out.push(TraceLogInput {
                extension: f.extension.clone(),
                weight: c.weight.clone(),
                unit: k.inverse(ctx, &c.scale)?,
                factors: c.factors.clone(),
            });
        }
    }
    Ok(out)
}

/// The refusing field's test end (for the decision's reason).
pub fn refusal(route: &RuptureRoute) -> Option<(&RuptureField, &LogOutcome)> {
    match route.outcome {
        RuptureOutcome::Refused(i) => {
            let f = route.fields.get(i)?;
            f.tested.end.as_ref().map(|e| (f, e))
        }
        RuptureOutcome::Complete { .. } => None,
    }
}

/// The torsion components of every field, in order (for summaries).
pub fn components(route: &RuptureRoute) -> impl Iterator<Item = &LogComponent> {
    route.fields.iter().flat_map(|f| f.tested.components.iter())
}

#[cfg(test)]
mod tests;
