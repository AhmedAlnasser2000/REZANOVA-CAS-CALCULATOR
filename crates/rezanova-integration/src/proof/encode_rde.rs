// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The evidence of the relations, the recursive RDE and admission as proof trees (PORT3 G5c), laid out as the parity
//! vectors print them, each list ending with Rust's own certificates when the type has any ([`super::encode`]).

use alloc::collections::BTreeMap;
use alloc::rc::Rc;
use alloc::vec::Vec;

use crate::conditions::{ConditionKind, Conditions};
use crate::execution::{Ctx, Res};
use crate::restrictions::{Node as Restriction, Restrictions};
use crate::tower_admission::{RecursiveAdmission, StructuredAdmission};
use crate::tower_rde::{DenominatorBound, PoleKind, PolynomialEquation, RdePair, WeakNormalization};
use crate::tower_rde_solve::{DegreeBound, Family, Homogeneous, HomogeneousRoute, Limited, Parametric, QSolution};
use crate::tower_relations::{Descent, Membership, Resonance, Route, TowerRelations};
use crate::tower_spde::{CoefficientStep, Constraint, PolynomialSolution, SpdeStep};

use super::encode::{
    N, bez, compact, constant, der, ders, descended, div, divs, el, els, flag, fraction_valuation, linear, list,
    log_relations, null, num, own, parametric_rde, pole, poly, polys, qs, relation, signed, text, tower_factorization,
};

/// An encoder: shared families and restriction nodes are encoded once per object. It serves one piece of evidence,
/// borrowed while it encodes (objects are known by address).
pub struct Enc<'a> {
    /// The context.
    pub ctx: &'a mut Ctx,
    memo: BTreeMap<(u8, usize), N>,
}

impl<'a> Enc<'a> {
    /// A fresh encoder.
    pub fn new(ctx: &'a mut Ctx) -> Enc<'a> {
        Enc {
            ctx,
            memo: BTreeMap::new(),
        }
    }

    /// An ordered restriction sequence, its shared nodes encoded once: nothing for none, `[cat parts…]`, `[pre prefix
    /// child]`, or an entry as `entry` lays it out.
    pub fn restrictions<C>(&mut self, kind: u8, root: &Restrictions<C>, entry: impl Fn(&C) -> N) -> Res<N> {
        let key = |x: &Restrictions<C>| (kind, Rc::as_ptr(x) as usize);
        // An explicit post-order: (node, children encoded).
        let mut stack: Vec<(Restrictions<C>, bool)> = alloc::vec![(root.clone(), false)];
        while let Some((node, done)) = stack.pop() {
            self.ctx.tick(1)?;
            if self.memo.contains_key(&key(&node)) {
                continue;
            }
            let children: &[Restrictions<C>] = match &*node {
                Restriction::Concat(xs) => xs,
                Restriction::Prefix(_, x) => core::slice::from_ref(x),
                _ => &[],
            };
            if !done && !children.is_empty() {
                stack.push((node.clone(), true));
                for c in children.iter().rev() {
                    stack.push((c.clone(), false));
                }
                continue;
            }
            let mut parts = Vec::with_capacity(children.len() + 2);
            match &*node {
                Restriction::Empty => {}
                Restriction::Entry(c) => parts.push(entry(c)),
                Restriction::Concat(_) => parts.push(text("cat")),
                Restriction::Prefix(p, _) => parts.extend([text("pre"), text(p)]),
            }
            for c in children {
                parts.push(self.memo.get(&key(c)).cloned().unwrap_or_else(null));
            }
            let n = match &*node {
                Restriction::Empty => null(),
                Restriction::Entry(_) => parts.pop().unwrap_or_else(null),
                _ => list(parts),
            };
            self.ctx.allocate(1)?;
            self.memo.insert(key(&node), n);
        }
        Ok(self.memo.get(&key(root)).cloned().unwrap_or_else(null))
    }

    /// Conditions: each entry `[d|l path value]`.
    pub fn conditions(&mut self, cs: &Conditions) -> Res<N> {
        self.restrictions(3, cs, |c| {
            let kind = match c.kind {
                ConditionKind::Denominator => "d",
                ConditionKind::LogarithmArgument => "l",
            };
            list(alloc::vec![text(kind), text(&c.path), el(&c.value)])
        })
    }

    /// A descent step.
    pub fn descent(&mut self, d: &Descent) -> N {
        let factors = d
            .factors
            .iter()
            .map(|f| {
                list(alloc::vec![
                    poly(&f.polynomial),
                    der(&f.derivative),
                    bez(&f.normal),
                    el(&f.log_derivative)
                ])
            })
            .collect();
        list(alloc::vec![
            list(factors),
            poly(&d.denominator),
            polys(&d.quotients),
            divs(&d.divisions),
            els(&d.lower),
            own(alloc::vec![
                list(d.factorizations.iter().map(tower_factorization).collect()),
                descended(&d.comparison),
                linear(&d.linear),
            ]),
        ])
    }

    /// The relations, every level from the top.
    pub fn relations(&mut self, r: &TowerRelations) -> Res<N> {
        let mut levels = Vec::with_capacity(r.levels.len());
        for level in &r.levels {
            let route = match &level.route {
                Route::Rational(lr) => list(alloc::vec![text("rational"), own(alloc::vec![log_relations(lr)])]),
                Route::Recursive(d) => self.descent(d),
            };
            levels.push(list(alloc::vec![
                els(&level.inputs),
                ders(&level.factors),
                list(level.basis.iter().map(relation).collect()),
                self.conditions(&level.conditions)?,
                route,
                own(alloc::vec![linear(&level.independence)]),
            ]));
        }
        Ok(list(levels))
    }

    /// A membership.
    pub fn membership(&mut self, m: &Membership) -> Res<N> {
        Ok(list(alloc::vec![
            self.relations(&m.relations)?,
            m.witness.as_ref().map_or_else(null, relation),
            flag(m.radical),
            flag(m.actual),
        ]))
    }

    /// A hyperexponential resonance.
    pub fn resonance(&mut self, r: &Resonance) -> Res<N> {
        let relations = match &r.relations {
            None => text("ratio"),
            Some(rel) => self.relations(rel)?,
        };
        Ok(list(alloc::vec![
            relations,
            r.exponent.as_ref().map_or_else(null, super::encode::rational),
            r.witness.as_ref().map_or_else(null, relation),
            flag(r.actual),
        ]))
    }

    /// A weak normalization.
    pub fn normalization(&mut self, n: &WeakNormalization) -> N {
        let poles = n
            .poles
            .iter()
            .map(|p| {
                list(alloc::vec![
                    poly(&p.factor),
                    fraction_valuation(&p.valuation),
                    p.resonance.as_ref().map_or_else(null, pole),
                ])
            })
            .collect();
        list(alloc::vec![
            list(poles),
            el(&n.gauge),
            der(&n.derivative),
            el(&n.coefficient),
            els(&n.forcing),
            own(alloc::vec![tower_factorization(&n.factorization)]),
        ])
    }

    /// A universal denominator.
    pub fn denominator(&mut self, d: &DenominatorBound) -> Res<N> {
        let mut poles = Vec::with_capacity(d.poles.len());
        for p in &d.poles {
            let normal = p
                .normal
                .as_ref()
                .map_or_else(null, |(dv, b)| list(alloc::vec![der(dv), bez(b)]));
            let special = match &p.special {
                None => null(),
                Some(r) => self.resonance(r)?,
            };
            poles.push(list(alloc::vec![
                poly(&p.factor),
                text(if p.kind == PoleKind::Normal { "n" } else { "s" }),
                fraction_valuation(&p.coefficient),
                list(p.forcing.iter().map(fraction_valuation).collect()),
                normal,
                p.residue.as_ref().map_or_else(null, pole),
                special,
                num(p.bound),
            ]));
        }
        Ok(list(alloc::vec![
            list(poles),
            poly(&d.denominator),
            own(alloc::vec![list(
                d.factorizations.iter().map(tower_factorization).collect()
            )]),
        ]))
    }

    /// A polynomial equation.
    pub fn equation(&mut self, e: &PolynomialEquation) -> N {
        list(alloc::vec![
            poly(&e.common),
            divs(&e.quotients),
            der(&e.derivative),
            poly(&e.a),
            poly(&e.b),
            polys(&e.c),
        ])
    }

    /// A family member.
    pub fn pair(p: &RdePair) -> N {
        list(alloc::vec![qs(&p.coefficients), el(&p.value), el(&p.derivative)])
    }

    fn pairs(ps: &[RdePair]) -> N {
        list(ps.iter().map(Self::pair).collect())
    }

    /// A family, or nothing.
    pub fn family(f: Option<&Family>) -> N {
        f.map_or_else(null, |g| {
            list(alloc::vec![Self::pair(&g.particular), Self::pairs(&g.directions)])
        })
    }

    fn constraint(c: &Constraint) -> N {
        list(alloc::vec![descended(&c.comparison), linear(&c.linear)])
    }

    fn spde(s: &SpdeStep) -> N {
        list(alloc::vec![
            bez(&s.gcd),
            div(&s.a),
            div(&s.b),
            divs(&s.forcing),
            s.inverse.as_ref().map_or_else(null, bez),
            divs(&s.residues),
            divs(&s.quotients),
            ders(&s.derivatives),
            s.derivative_a.as_ref().map_or_else(null, der),
            own(alloc::vec![Self::constraint(&s.constraint)]),
        ])
    }

    fn step(&mut self, s: &CoefficientStep) -> Res<N> {
        Ok(match s {
            CoefficientStep::Truncate { degree, constraint } => list(alloc::vec![
                text("truncate"),
                signed(*degree as i64),
                own(alloc::vec![Self::constraint(constraint)]),
            ]),
            CoefficientStep::Dominant {
                degree,
                corrections,
                derivatives,
            } => list(alloc::vec![
                text("dominant"),
                signed(*degree as i64),
                els(corrections),
                ders(derivatives)
            ]),
            CoefficientStep::Parent {
                degree,
                parent,
                derivatives,
            } => list(alloc::vec![
                text("parent"),
                signed(*degree),
                self.homogeneous(parent)?,
                ders(derivatives)
            ]),
        })
    }

    /// Polynomial solutions.
    pub fn solution(&mut self, p: &PolynomialSolution) -> Res<N> {
        let mut steps = Vec::with_capacity(p.coefficients.len());
        for s in &p.coefficients {
            steps.push(self.step(s)?);
        }
        let basis = p
            .basis
            .iter()
            .map(|m| list(alloc::vec![qs(&m.coefficients), el(&m.value)]))
            .collect();
        Ok(list(alloc::vec![
            list(p.spde.iter().map(Self::spde).collect()),
            list(steps),
            list(basis),
            own(alloc::vec![Self::constraint(&p.terminal)]),
        ]))
    }

    /// A degree bound.
    pub fn degree(&mut self, d: &DegreeBound) -> Res<N> {
        let membership = match &d.membership {
            None => null(),
            Some(m) => self.membership(m)?,
        };
        let limited = match &d.limited {
            None => null(),
            Some(l) => self.limited(l)?,
        };
        let hyper = match &d.hyper {
            None => null(),
            Some(r) => self.resonance(r)?,
        };
        Ok(list(alloc::vec![
            num(d.baseline),
            num(d.bound),
            membership,
            limited,
            hyper
        ]))
    }

    fn remembered(&mut self, kind: u8, address: usize, build: impl FnOnce(&mut Self) -> Res<N>) -> Res<N> {
        if let Some(n) = self.memo.get(&(kind, address)) {
            return Ok(n.clone());
        }
        let n = build(self)?;
        self.memo.insert((kind, address), n.clone());
        Ok(n)
    }

    /// A homogeneous family.
    pub fn homogeneous(&mut self, h: &Homogeneous) -> Res<N> {
        self.remembered(0, h as *const Homogeneous as usize, |x| {
            let route = match &h.route {
                HomogeneousRoute::Rational(p) => {
                    let rde = parametric_rde(x.ctx, p)?;
                    list(alloc::vec![text("rational"), own(alloc::vec![rde])])
                }
                HomogeneousRoute::Recursive(red) => list(alloc::vec![
                    x.normalization(&red.normalization),
                    x.denominator(&red.denominator)?,
                    x.equation(&red.equation),
                    x.solution(&red.polynomial)?,
                ]),
            };
            let degree = match &h.degree {
                None => null(),
                Some(d) => x.degree(d)?,
            };
            Ok(list(alloc::vec![
                route,
                degree,
                Self::pairs(&h.basis),
                own(alloc::vec![descended(&h.independence), linear(&h.independent)]),
            ]))
        })
    }

    fn qsolution(s: &QSolution) -> N {
        match s {
            QSolution::Exact(l) => list(alloc::vec![text("exact"), linear(l)]),
            QSolution::Compact(c) => list(alloc::vec![text("compact"), compact(c)]),
        }
    }

    /// A parametric family.
    pub fn parametric(&mut self, p: &Parametric) -> Res<N> {
        self.remembered(1, p as *const Parametric as usize, |x| {
            Ok(list(alloc::vec![
                x.homogeneous(&p.homogeneous)?,
                Self::family(p.family.as_ref()),
                x.conditions(&p.conditions)?,
                own(alloc::vec![
                    p.independent.as_ref().map_or_else(null, compact),
                    Self::qsolution(&p.slice)
                ]),
            ]))
        })
    }

    /// Limited integration.
    pub fn limited(&mut self, l: &Limited) -> Res<N> {
        self.remembered(2, l as *const Limited as usize, |x| {
            let normalized = l
                .normalized
                .iter()
                .map(|(e, p)| list(alloc::vec![constant(e), Self::pair(p)]))
                .collect();
            Ok(list(alloc::vec![
                x.parametric(&l.rde)?,
                list(normalized),
                Self::family(l.family.as_ref()),
                x.conditions(&l.conditions)?,
                own(alloc::vec![l.projection.as_ref().map_or_else(null, Self::qsolution)]),
            ]))
        })
    }

    /// A recursive admission's evidence.
    pub fn recursive_admission(&mut self, e: &RecursiveAdmission) -> Res<N> {
        let primitive = match &e.primitive {
            None => null(),
            Some(l) => self.limited(l)?,
        };
        let hyper = match &e.hyperexponential {
            None => null(),
            Some(m) => self.membership(m)?,
        };
        Ok(list(alloc::vec![
            e.derivative.as_ref().map_or_else(null, der),
            el(&e.rate),
            primitive,
            hyper,
            flag(e.admitted),
            self.conditions(&e.conditions)?,
        ]))
    }

    /// A structured admission's evidence.
    pub fn structured_admission(&mut self, e: &StructuredAdmission) -> Res<N> {
        let membership = match &e.membership {
            None => null(),
            Some(m) => self.membership(m)?,
        };
        Ok(list(alloc::vec![
            der(&e.derivative),
            el(&e.rate),
            e.particular.as_ref().map_or_else(null, |p| qs(p)),
            e.additive.as_ref().map_or_else(null, der),
            membership,
            flag(e.admitted),
            self.conditions(&e.conditions)?,
            own(alloc::vec![descended(&e.comparison), linear(&e.linear)]),
        ]))
    }
}
