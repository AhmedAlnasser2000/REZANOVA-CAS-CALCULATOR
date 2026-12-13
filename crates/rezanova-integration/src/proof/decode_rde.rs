// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Reading the relations, the recursive RDE and admission back from proof trees (PORT3 G5c): the inverse of
//! [`super::encode_rde`], each piece at the height its position fixes ([`super::decode`]).
//!
//! Shared pieces stay shared: a family, a parametric answer, a limited integration or a restriction node met twice
//! in the tree (the same node, at the same height) is read once and shared, so reading is linear in the tree's
//! distinct nodes, as the verifiers' walks are. Nested families sit one level lower each time, so the reading's
//! recursion is bounded by the tower's height.

use alloc::collections::BTreeMap;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;

use crate::conditions::{Condition, ConditionKind, Conditions};
use crate::execution::{Ctx, Res, demand, fail};
use crate::first_primitive::Category;
use crate::restrictions::{Node as Restriction, Restrictions};

use crate::tower_admission::{Construction, RecursiveAdmission, StructuredAdmission};
use crate::tower_conditions::{TowerCondition, TowerConditions};
use crate::tower_rde::{
    DenominatorBound, DenominatorPole, NormalizationPole, PoleKind, PolynomialEquation, RdePair, WeakNormalization,
};
use crate::tower_rde_solve::{
    BasisMember, DegreeBound, Family, Homogeneous, HomogeneousRoute, Limited, Parametric, QSolution, Reduction,
};
use crate::tower_relations::{Descent, Membership, NormalFactor, RelationLevel, Resonance, Route, TowerRelations};
use crate::tower_spde::{CoefficientStep, Constraint, PolynomialSolution, SpdeStep};

use super::decode::{
    BAD, N, bez, compact, constant, der, descended, div, divs, each, el, els, flag, fraction_valuation,
    fraction_valuations, integer, items, linear, log_relations, natural, optional, owned, parametric_rde, pole, poly,
    polys, qs, rational, relation, seq, tagged, text, tower_factorization, tower_factorizations, whole,
};
use super::tree::Node;

type Memo<T> = BTreeMap<(usize, usize), T>;

/// A reader: shared pieces are read once per node and height. It serves one tree, alive while it reads (nodes are
/// known by address).
pub struct Dec<'a> {
    /// The context.
    pub ctx: &'a mut Ctx,
    homogeneous: Memo<Rc<Homogeneous>>,
    parametric: Memo<Rc<Parametric>>,
    limited: Memo<Rc<Limited>>,
    conditions: Memo<Conditions>,
    tower_conditions: Memo<TowerConditions>,
}

fn key(n: &N, h: usize) -> (usize, usize) {
    (Rc::as_ptr(n) as usize, h)
}

/// An ordered restriction sequence ([`super::encode_rde::Enc::restrictions`]), its shared nodes read once.
fn restrictions<C>(
    ctx: &mut Ctx,
    memo: &mut Memo<Restrictions<C>>,
    root: &N,
    h: usize,
    entry: impl Fn(&str, &[N]) -> Res<C>,
) -> Res<Restrictions<C>> {
    const WHAT: &str = "restriction sequence";
    // An explicit post-order: (node, children read).
    let mut stack: Vec<(N, bool)> = alloc::vec![(root.clone(), false)];
    while let Some((node, done)) = stack.pop() {
        ctx.tick(1)?;
        if memo.contains_key(&key(&node, h)) {
            continue;
        }
        let (tag, rest) = match &*node {
            Node::Null => ("", &[][..]),
            _ => tagged(&node, WHAT)?,
        };
        let children: &[N] = match tag {
            "cat" => rest,
            "pre" => {
                demand(rest.len() == 2, BAD, WHAT)?;
                &rest[1..]
            }
            _ => &[],
        };
        if !done && !children.is_empty() {
            stack.push((node.clone(), true));
            for c in children.iter().rev() {
                stack.push((c.clone(), false));
            }
            continue;
        }
        let child = |c: &N| memo.get(&key(c, h)).cloned();
        let value = match tag {
            "" => Rc::new(Restriction::Empty),
            "cat" => {
                let mut parts = Vec::with_capacity(children.len());
                for c in children {
                    let Some(p) = child(c) else {
                        return fail(BAD, WHAT);
                    };
                    parts.push(p);
                }
                Rc::new(Restriction::Concat(parts))
            }
            "pre" => {
                let Some(c) = child(&rest[1]) else {
                    return fail(BAD, WHAT);
                };
                Rc::new(Restriction::Prefix(String::from(text(&rest[0], WHAT)?), c))
            }
            _ => {
                demand(rest.len() == 2, BAD, WHAT)?;
                Rc::new(Restriction::Entry(entry(tag, rest)?))
            }
        };
        ctx.allocate(2)?;
        memo.insert(key(&node, h), value);
    }
    match memo.get(&key(root, h)) {
        Some(r) => Ok(r.clone()),
        None => fail(BAD, WHAT),
    }
}

impl<'a> Dec<'a> {
    /// A fresh reader.
    pub fn new(ctx: &'a mut Ctx) -> Dec<'a> {
        Dec {
            ctx,
            homogeneous: BTreeMap::new(),
            parametric: BTreeMap::new(),
            limited: BTreeMap::new(),
            conditions: BTreeMap::new(),
            tower_conditions: BTreeMap::new(),
        }
    }

    /// Conditions with values of height `h`.
    pub fn conditions(&mut self, n: &N, h: usize) -> Res<Conditions> {
        restrictions(self.ctx, &mut self.conditions, n, h, |kind, rest| {
            let kind = match kind {
                "d" => ConditionKind::Denominator,
                "l" => ConditionKind::LogarithmArgument,
                _ => return fail(BAD, "condition kind"),
            };
            Ok(Condition {
                kind,
                path: String::from(text(&rest[0], "condition path")?),
                value: el(&rest[1], h, "condition value")?,
            })
        })
    }

    /// A transcendental decision's conditions with values of height `h`.
    pub fn tower_conditions(&mut self, n: &N, h: usize) -> Res<TowerConditions> {
        restrictions(self.ctx, &mut self.tower_conditions, n, h, |name, rest| {
            let categories = [
                Category::Construction,
                Category::OuterDenominator,
                Category::CoefficientDenominator,
                Category::LogNorm,
            ];
            let Some(category) = categories.into_iter().find(|c| c.name() == name) else {
                return fail(BAD, "condition category");
            };
            Ok(TowerCondition {
                category,
                path: String::from(text(&rest[0], "condition path")?),
                value: el(&rest[1], h, "condition value")?,
            })
        })
    }

    /// A descent step at the level `h` ≥ 2.
    pub fn descent(&mut self, n: &N, h: usize) -> Res<Descent> {
        const WHAT: &str = "logarithmic descent";
        demand(h >= 2, BAD, WHAT)?;
        let ctx = &mut *self.ctx;
        let x = items(n, 6, WHAT)?;
        let own = owned(&x[5], 3, WHAT)?;
        Ok(Descent {
            factorizations: tower_factorizations(ctx, &own[0], h - 1)?,
            factors: each(&x[0], WHAT, |f| {
                let y = items(f, 4, WHAT)?;
                Ok(NormalFactor {
                    polynomial: poly(ctx, &y[0], h - 1, WHAT)?,
                    derivative: der(&y[1], h)?,
                    normal: bez(ctx, &y[2], h - 1)?,
                    log_derivative: el(&y[3], h, WHAT)?,
                })
            })?,
            denominator: poly(ctx, &x[1], h - 1, WHAT)?,
            quotients: polys(ctx, &x[2], h - 1, WHAT)?,
            divisions: divs(ctx, &x[3], h - 1)?,
            comparison: descended(ctx, &own[1], h - 1)?,
            linear: linear(&own[2])?,
            lower: els(&x[4], h - 1, WHAT)?,
        })
    }

    /// The relations among inputs of height `h`, every level from the top.
    pub fn relations(&mut self, n: &N, h: usize) -> Res<TowerRelations> {
        const WHAT: &str = "tower relations";
        let xs = seq(n, WHAT)?;
        demand(xs.len() == h, BAD, WHAT)?;
        let mut levels = Vec::with_capacity(h);
        for (i, level) in xs.iter().enumerate() {
            let height = h - i;
            let x = items(level, 6, WHAT)?;
            let route = match &*x[4] {
                Node::List(r)
                    if r.first()
                        .is_some_and(|t| matches!(&**t, Node::Text(s) if s == "rational")) =>
                {
                    let y = items(&x[4], 2, WHAT)?;
                    let own = owned(&y[1], 1, WHAT)?;
                    Route::Rational(alloc::boxed::Box::new(log_relations(self.ctx, &own[0])?))
                }
                _ => Route::Recursive(alloc::boxed::Box::new(self.descent(&x[4], height)?)),
            };
            let basis = each(&x[2], WHAT, |b| relation(self.ctx, b))?;
            levels.push(RelationLevel {
                inputs: els(&x[0], height, WHAT)?,
                factors: super::decode::ders(&x[1], height)?,
                basis,
                independence: linear(&owned(&x[5], 1, WHAT)?[0])?,
                conditions: self.conditions(&x[3], height)?,
                route,
            });
        }
        Ok(TowerRelations { levels })
    }

    /// A membership of an element of height `h`.
    pub fn membership(&mut self, n: &N, h: usize) -> Res<Membership> {
        const WHAT: &str = "logarithmic membership";
        let x = items(n, 4, WHAT)?;
        Ok(Membership {
            relations: self.relations(&x[0], h)?,
            witness: optional(&x[1], |w| relation(self.ctx, w))?,
            radical: flag(&x[2], WHAT)?,
            actual: flag(&x[3], WHAT)?,
        })
    }

    /// A hyperexponential resonance at the exponential level `h` ≥ 2.
    pub fn resonance(&mut self, n: &N, h: usize) -> Res<Resonance> {
        const WHAT: &str = "hyperexponential resonance";
        demand(h >= 2, BAD, WHAT)?;
        let x = items(n, 4, WHAT)?;
        let relations = match &*x[0] {
            Node::Text(t) if t == "ratio" => None,
            _ => Some(self.relations(&x[0], h - 1)?),
        };
        Ok(Resonance {
            relations,
            exponent: optional(&x[1], |e| rational(e, WHAT))?,
            witness: optional(&x[2], |w| relation(self.ctx, w))?,
            actual: flag(&x[3], WHAT)?,
        })
    }

    /// A weak normalization at the level `h` ≥ 2.
    pub fn normalization(&mut self, n: &N, h: usize) -> Res<WeakNormalization> {
        const WHAT: &str = "weak normalization";
        demand(h >= 2, BAD, WHAT)?;
        let ctx = &mut *self.ctx;
        let x = items(n, 6, WHAT)?;
        let own = owned(&x[5], 1, WHAT)?;
        Ok(WeakNormalization {
            factorization: tower_factorization(ctx, &own[0], h - 1)?,
            poles: each(&x[0], WHAT, |p| {
                let y = items(p, 3, WHAT)?;
                Ok(NormalizationPole {
                    factor: poly(ctx, &y[0], h - 1, WHAT)?,
                    valuation: fraction_valuation(ctx, &y[1], h)?,
                    resonance: optional(&y[2], |r| pole(ctx, r, h))?,
                })
            })?,
            gauge: el(&x[1], h, WHAT)?,
            derivative: der(&x[2], h)?,
            coefficient: el(&x[3], h, WHAT)?,
            forcing: els(&x[4], h, WHAT)?,
        })
    }

    /// A universal denominator at the level `h` ≥ 2.
    pub fn denominator(&mut self, n: &N, h: usize) -> Res<DenominatorBound> {
        const WHAT: &str = "universal denominator";
        demand(h >= 2, BAD, WHAT)?;
        let x = items(n, 3, WHAT)?;
        let own = owned(&x[2], 1, WHAT)?;
        let mut poles = Vec::new();
        for p in seq(&x[0], WHAT)? {
            let y = items(p, 8, WHAT)?;
            let kind = match text(&y[1], WHAT)? {
                "n" => PoleKind::Normal,
                "s" => PoleKind::Special,
                _ => return fail(BAD, WHAT),
            };
            let ctx = &mut *self.ctx;
            let normal = optional(&y[4], |v| {
                let z = items(v, 2, WHAT)?;
                Ok((der(&z[0], h)?, bez(ctx, &z[1], h - 1)?))
            })?;
            let residue = optional(&y[5], |r| pole(ctx, r, h))?;
            let pole = DenominatorPole {
                factor: poly(ctx, &y[0], h - 1, WHAT)?,
                kind,
                coefficient: fraction_valuation(ctx, &y[2], h)?,
                forcing: fraction_valuations(ctx, &y[3], h)?,
                normal,
                residue,
                special: optional(&y[6], |r| self.resonance(r, h))?,
                bound: natural(&y[7], WHAT)?,
            };
            poles.push(pole);
        }
        let ctx = &mut *self.ctx;
        Ok(DenominatorBound {
            factorizations: tower_factorizations(ctx, &own[0], h - 1)?,
            poles,
            denominator: poly(ctx, &x[1], h - 1, WHAT)?,
        })
    }

    /// A polynomial equation at the level `h` ≥ 2.
    pub fn equation(&mut self, n: &N, h: usize) -> Res<PolynomialEquation> {
        const WHAT: &str = "polynomial equation";
        demand(h >= 2, BAD, WHAT)?;
        let ctx = &mut *self.ctx;
        let x = items(n, 6, WHAT)?;
        Ok(PolynomialEquation {
            common: poly(ctx, &x[0], h - 1, WHAT)?,
            quotients: divs(ctx, &x[1], h - 1)?,
            derivative: der(&x[2], h)?,
            a: poly(ctx, &x[3], h - 1, WHAT)?,
            b: poly(ctx, &x[4], h - 1, WHAT)?,
            c: polys(ctx, &x[5], h - 1, WHAT)?,
        })
    }

    /// A family member at height `h`.
    pub fn pair(&mut self, n: &N, h: usize) -> Res<RdePair> {
        const WHAT: &str = "family member";
        let x = items(n, 3, WHAT)?;
        Ok(RdePair {
            coefficients: qs(self.ctx, &x[0], WHAT)?,
            value: el(&x[1], h, WHAT)?,
            derivative: el(&x[2], h, WHAT)?,
        })
    }

    fn pairs(&mut self, n: &N, h: usize) -> Res<Vec<RdePair>> {
        each(n, "family members", |p| self.pair(p, h))
    }

    /// A family at height `h`, or nothing.
    pub fn family(&mut self, n: &N, h: usize) -> Res<Option<Family>> {
        optional(n, |f| {
            let x = items(f, 2, "family")?;
            Ok(Family {
                particular: self.pair(&x[0], h)?,
                directions: self.pairs(&x[1], h)?,
            })
        })
    }

    fn constraint(&mut self, n: &N, h: usize) -> Res<Constraint> {
        let x = items(n, 2, "polynomial constraint")?;
        Ok(Constraint {
            comparison: descended(self.ctx, &x[0], h - 1)?,
            linear: linear(&x[1])?,
        })
    }

    fn spde(&mut self, n: &N, h: usize) -> Res<SpdeStep> {
        const WHAT: &str = "SPDE step";
        let x = items(n, 10, WHAT)?;
        let constraint = self.constraint(&owned(&x[9], 1, WHAT)?[0], h)?;
        let ctx = &mut *self.ctx;
        Ok(SpdeStep {
            gcd: bez(ctx, &x[0], h - 1)?,
            a: div(ctx, &x[1], h - 1)?,
            b: div(ctx, &x[2], h - 1)?,
            forcing: divs(ctx, &x[3], h - 1)?,
            constraint,
            inverse: optional(&x[4], |b| bez(ctx, b, h - 1))?,
            residues: divs(ctx, &x[5], h - 1)?,
            quotients: divs(ctx, &x[6], h - 1)?,
            derivatives: super::decode::ders(&x[7], h)?,
            derivative_a: optional(&x[8], |d| der(d, h))?,
        })
    }

    fn step(&mut self, n: &N, h: usize) -> Res<CoefficientStep> {
        const WHAT: &str = "coefficient step";
        let (tag, r) = tagged(n, WHAT)?;
        let degree = |n: &N| -> Res<isize> { isize::try_from(whole(n, WHAT)?).or_else(|_| fail(BAD, WHAT)) };
        Ok(match (tag, r.len()) {
            ("truncate", 2) => CoefficientStep::Truncate {
                degree: degree(&r[0])?,
                constraint: self.constraint(&owned(&r[1], 1, WHAT)?[0], h)?,
            },
            ("dominant", 3) => CoefficientStep::Dominant {
                degree: degree(&r[0])?,
                corrections: els(&r[1], h, WHAT)?,
                derivatives: super::decode::ders(&r[2], h)?,
            },
            ("parent", 3) => CoefficientStep::Parent {
                degree: whole(&r[0], WHAT)?,
                parent: self.homogeneous(&r[1], h - 1)?,
                derivatives: super::decode::ders(&r[2], h)?,
            },
            _ => return fail(BAD, WHAT),
        })
    }

    /// Polynomial solutions at the level `h` ≥ 2.
    pub fn solution(&mut self, n: &N, h: usize) -> Res<PolynomialSolution> {
        const WHAT: &str = "polynomial solutions";
        demand(h >= 2, BAD, WHAT)?;
        let x = items(n, 4, WHAT)?;
        let spde = each(&x[0], WHAT, |s| self.spde(s, h))?;
        let coefficients = each(&x[1], WHAT, |s| self.step(s, h))?;
        let basis = each(&x[2], WHAT, |m| {
            let y = items(m, 2, WHAT)?;
            Ok(BasisMember {
                coefficients: qs(self.ctx, &y[0], WHAT)?,
                value: el(&y[1], h, WHAT)?,
            })
        })?;
        Ok(PolynomialSolution {
            spde,
            coefficients,
            terminal: self.constraint(&owned(&x[3], 1, WHAT)?[0], h)?,
            basis,
        })
    }

    /// A degree bound at the level `h` ≥ 2.
    pub fn degree(&mut self, n: &N, h: usize) -> Res<DegreeBound> {
        const WHAT: &str = "degree bound";
        demand(h >= 2, BAD, WHAT)?;
        let x = items(n, 5, WHAT)?;
        Ok(DegreeBound {
            baseline: natural(&x[0], WHAT)?,
            bound: natural(&x[1], WHAT)?,
            membership: optional(&x[2], |m| self.membership(m, h - 1))?,
            limited: optional(&x[3], |l| self.limited(l, h - 1))?,
            hyper: optional(&x[4], |r| self.resonance(r, h))?,
        })
    }

    /// A homogeneous family at height `h`.
    pub fn homogeneous(&mut self, n: &N, h: usize) -> Res<Rc<Homogeneous>> {
        const WHAT: &str = "homogeneous family";
        demand(h >= 1, BAD, WHAT)?;
        if let Some(known) = self.homogeneous.get(&key(n, h)) {
            return Ok(known.clone());
        }
        let x = items(n, 4, WHAT)?;
        let route = match &*x[0] {
            Node::List(r)
                if r.first()
                    .is_some_and(|t| matches!(&**t, Node::Text(s) if s == "rational")) =>
            {
                let y = items(&x[0], 2, WHAT)?;
                let own = owned(&y[1], 1, WHAT)?;
                HomogeneousRoute::Rational(alloc::boxed::Box::new(parametric_rde(self.ctx, &own[0])?))
            }
            _ => {
                let y = items(&x[0], 4, WHAT)?;
                HomogeneousRoute::Recursive(alloc::boxed::Box::new(Reduction {
                    normalization: self.normalization(&y[0], h)?,
                    denominator: self.denominator(&y[1], h)?,
                    equation: self.equation(&y[2], h)?,
                    polynomial: Rc::new(self.solution(&y[3], h)?),
                }))
            }
        };
        let own = owned(&x[3], 2, WHAT)?;
        let e = Rc::new(Homogeneous {
            route,
            degree: optional(&x[1], |d| self.degree(d, h))?,
            basis: self.pairs(&x[2], h)?,
            independence: descended(self.ctx, &own[0], h)?,
            independent: linear(&own[1])?,
        });
        self.homogeneous.insert(key(n, h), e.clone());
        Ok(e)
    }

    fn qsolution(n: &N) -> Res<QSolution> {
        let (tag, r) = tagged(n, "solution over Q")?;
        match (tag, r.len()) {
            ("exact", 1) => Ok(QSolution::Exact(linear(&r[0])?)),
            ("compact", 1) => Ok(QSolution::Compact(compact(&r[0])?)),
            _ => fail(BAD, "solution over Q"),
        }
    }

    /// A parametric family at height `h`.
    pub fn parametric(&mut self, n: &N, h: usize) -> Res<Rc<Parametric>> {
        const WHAT: &str = "parametric family";
        if let Some(known) = self.parametric.get(&key(n, h)) {
            return Ok(known.clone());
        }
        let x = items(n, 4, WHAT)?;
        let own = owned(&x[3], 2, WHAT)?;
        let e = Rc::new(Parametric {
            homogeneous: self.homogeneous(&x[0], h)?,
            independent: optional(&own[0], compact)?,
            slice: Self::qsolution(&own[1])?,
            family: self.family(&x[1], h)?,
            conditions: self.conditions(&x[2], h)?,
        });
        self.parametric.insert(key(n, h), e.clone());
        Ok(e)
    }

    /// Limited integration at height `h`.
    pub fn limited(&mut self, n: &N, h: usize) -> Res<Rc<Limited>> {
        const WHAT: &str = "limited integration";
        if let Some(known) = self.limited.get(&key(n, h)) {
            return Ok(known.clone());
        }
        let x = items(n, 5, WHAT)?;
        let normalized = each(&x[1], WHAT, |p| {
            let y = items(p, 2, WHAT)?;
            Ok((constant(self.ctx, &y[0], h)?, self.pair(&y[1], h)?))
        })?;
        let own = owned(&x[4], 1, WHAT)?;
        let e = Rc::new(Limited {
            rde: self.parametric(&x[0], h)?,
            normalized,
            projection: optional(&own[0], Self::qsolution)?,
            family: self.family(&x[2], h)?,
            conditions: self.conditions(&x[3], h)?,
        });
        self.limited.insert(key(n, h), e.clone());
        Ok(e)
    }

    /// A recursive admission's evidence over a parent of height `h` (its conditions in the new level's field).
    pub fn recursive_admission(&mut self, n: &N, h: usize, construction: Construction) -> Res<RecursiveAdmission> {
        const WHAT: &str = "recursive admission";
        let x = items(n, 6, WHAT)?;
        Ok(RecursiveAdmission {
            construction,
            derivative: optional(&x[0], |d| der(d, h))?,
            rate: el(&x[1], h, WHAT)?,
            primitive: optional(&x[2], |l| self.limited(l, h))?,
            hyperexponential: optional(&x[3], |m| self.membership(m, h))?,
            admitted: flag(&x[4], WHAT)?,
            conditions: self.conditions(&x[5], h + 1)?,
        })
    }

    /// A structured admission's evidence over a parent of height `h` (its conditions in the new level's field).
    pub fn structured_admission(&mut self, n: &N, h: usize, construction: Construction) -> Res<StructuredAdmission> {
        const WHAT: &str = "structured admission";
        let x = items(n, 8, WHAT)?;
        let own = owned(&x[7], 2, WHAT)?;
        Ok(StructuredAdmission {
            construction,
            derivative: der(&x[0], h)?,
            rate: el(&x[1], h, WHAT)?,
            comparison: descended(self.ctx, &own[0], h)?,
            linear: linear(&own[1])?,
            particular: optional(&x[2], |p| qs(self.ctx, p, WHAT))?,
            additive: optional(&x[3], |d| der(d, h))?,
            membership: optional(&x[4], |m| self.membership(m, h))?,
            admitted: flag(&x[5], WHAT)?,
            conditions: self.conditions(&x[6], h + 1)?,
        })
    }
}

/// An integer node, for callers reading counts.
pub fn count(n: &N, what: &str) -> Res<usize> {
    let v = integer(n, what)?;
    v.to_u64()
        .and_then(|v| usize::try_from(v).ok())
        .map_or_else(|| fail(BAD, what), Ok)
}
