// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L15 (9A G1): a run's record of nonzero conditions on the symbolic constants (decisions 13 and 15), each proved by
//! a certificate or assumed.
//!
//! **The kinds** ([`ConditionKind`], decision 13): an answer over constants only assumed independent states every
//! denominator built from them, every logarithm's argument (∫ (c₂ − 2c₁)/((c₂ − 2c₁)x) dx = log((c₂ − 2c₁)x) has no
//! such denominator, yet gives log 0 at c₂ = 2c₁), and the leading coefficient and discriminant behind every formal
//! root sum (and behind an algebraic constant's minimal polynomial). The root-sum kinds are used from later gates.
//!
//! **A condition** ([`Condition`]) is its kind and a statement with its claim ([`Statement`]): x ≠ 0 for x in Q(c)
//! ([`crate::constant_nonzero`]), x ≠ 0 for x in Q(c)(α) through its norm, or disc R ≠ 0 through res(R, R′)
//! ([`crate::constant_nonzero::algebraic`]). It is proved when every part of its claim is.
//!
//! **The record** ([`Conditions`]) keeps them in the order the run met them, each statement once. The run is
//! unconditional when every condition is proved ([`Conditions::unconditional`]): "not elementary" may then be given
//! (decision 15), and an answer needs no stated proviso. Otherwise [`Conditions::assumed`] lists what the answer
//! states and why "not elementary" becomes "undecided". [`Conditions::verify`] checks the symbol table and then every
//! condition, with no producer.
//!
//! The record belongs to one state of the table: after a refinement ([`crate::constant_symbols::Substitution`]) its
//! elements are re-expressed and certified again.

use alloc::vec::Vec;

use crate::algebraic::{Alg, AlgebraicTower};
use crate::constant_nonzero::algebraic::{
    Through, certify_algebraic, certify_discriminant, verify_algebraic, verify_discriminant,
};
use crate::constant_nonzero::{Nonzero, certify, verify};
use crate::constant_symbols::{ConstantTable, Value};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::poly::Poly;
use crate::symbolic_constants::SymbolicConstants;
use crate::tower::Element;

/// Why a condition is stated (decision 13).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConditionKind {
    /// A denominator built from the constants.
    Denominator,
    /// A logarithm's argument.
    LogarithmArgument,
    /// The leading coefficient of a formal root sum's polynomial (or of a minimal polynomial).
    RootSumLeading,
    /// The discriminant of a formal root sum's polynomial (or of a minimal polynomial).
    RootSumDiscriminant,
}

/// What a condition states, with its claim.
#[derive(Clone, Debug, PartialEq)]
pub enum Statement {
    /// x ≠ 0 for x in Q(c) (a rational when there is no symbol).
    Value {
        /// x.
        element: Value,
        /// The claim.
        claim: Nonzero,
    },
    /// x ≠ 0 for x in Q(c)(α), the record's tower of height one, through its norm.
    Algebraic {
        /// x.
        element: Alg<Element>,
        /// The claim.
        claim: Through,
    },
    /// disc R ≠ 0 for R over Q(c), through res(R, R′).
    Discriminant {
        /// R.
        polynomial: Poly<Element>,
        /// The claim.
        claim: Through,
    },
}

/// One condition.
#[derive(Clone, Debug, PartialEq)]
pub struct Condition {
    /// Its kind.
    pub kind: ConditionKind,
    /// Its statement and claim.
    pub statement: Statement,
}

impl Condition {
    /// Whether its claim is proved.
    pub fn proved(&self) -> bool {
        match &self.statement {
            Statement::Value { claim, .. } => claim.proved(),
            Statement::Algebraic { claim, .. } | Statement::Discriminant { claim, .. } => claim.proved(),
        }
    }

    /// Checks it without producers (`tower` for an algebraic statement).
    pub fn verify(
        &self,
        ctx: &mut Ctx,
        table: &ConstantTable,
        tower: Option<&AlgebraicTower<SymbolicConstants>>,
    ) -> Res<()> {
        let discriminant = matches!(self.statement, Statement::Discriminant { .. });
        demand(
            discriminant == (self.kind == ConditionKind::RootSumDiscriminant),
            Code::VerificationFailed,
            "condition kind and statement",
        )?;
        match &self.statement {
            Statement::Value { element, claim } => verify(ctx, table, element, claim),
            Statement::Algebraic { element, claim } => match tower {
                Some(t) => verify_algebraic(ctx, table, t, element, claim),
                None => fail(Code::VerificationFailed, "an algebraic condition needs its field"),
            },
            Statement::Discriminant { polynomial, claim } => verify_discriminant(ctx, table, polynomial, claim),
        }
    }
}

/// A run's conditions.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Conditions {
    conditions: Vec<Condition>,
}

impl Conditions {
    /// An empty record.
    pub fn new() -> Conditions {
        Conditions::default()
    }

    /// The conditions, in the order they were met.
    pub fn conditions(&self) -> &[Condition] {
        &self.conditions
    }

    /// The index of an equal statement of the same kind, if one is recorded.
    fn find(&self, kind: ConditionKind, same: impl Fn(&Statement) -> bool) -> Option<usize> {
        self.conditions
            .iter()
            .position(|c| c.kind == kind && same(&c.statement))
    }

    fn push(&mut self, kind: ConditionKind, statement: Statement) -> usize {
        self.conditions.push(Condition { kind, statement });
        self.conditions.len() - 1
    }

    /// Records "x ≠ 0" for x in Q(c) (any kind but the discriminant's), certified; returns its index. A producer.
    pub fn add_value(&mut self, ctx: &mut Ctx, table: &ConstantTable, kind: ConditionKind, x: Value) -> Res<usize> {
        demand(
            kind != ConditionKind::RootSumDiscriminant,
            Code::InvalidInput,
            "a discriminant condition is recorded from its polynomial",
        )?;
        let same = |s: &Statement| matches!(s, Statement::Value { element, .. } if *element == x);
        if let Some(i) = self.find(kind, same) {
            return Ok(i);
        }
        let claim = certify(ctx, table, &x)?;
        Ok(self.push(kind, Statement::Value { element: x, claim }))
    }

    /// Records "x ≠ 0" for x in Q(c)(α) (height one of `tower`), certified through its norm. A producer.
    pub fn add_algebraic(
        &mut self,
        ctx: &mut Ctx,
        table: &ConstantTable,
        tower: &AlgebraicTower<SymbolicConstants>,
        kind: ConditionKind,
        x: Alg<Element>,
    ) -> Res<usize> {
        demand(
            kind != ConditionKind::RootSumDiscriminant,
            Code::InvalidInput,
            "a discriminant condition is recorded from its polynomial",
        )?;
        let same = |s: &Statement| matches!(s, Statement::Algebraic { element, .. } if *element == x);
        if let Some(i) = self.find(kind, same) {
            return Ok(i);
        }
        let claim = certify_algebraic(ctx, table, tower, &x)?;
        Ok(self.push(kind, Statement::Algebraic { element: x, claim }))
    }

    /// Records the two conditions behind a root sum of R over Q(c) (or a minimal polynomial): its leading coefficient
    /// and its discriminant nonzero. Returns their indices. A producer.
    pub fn add_root_sum(
        &mut self,
        ctx: &mut Ctx,
        table: &ConstantTable,
        polynomial: &Poly<Element>,
    ) -> Res<[usize; 2]> {
        let Some(leading) = polynomial.leading() else {
            return fail(Code::InvalidInput, "a root sum of a nonzero polynomial");
        };
        let leading = self.add_value(
            ctx,
            table,
            ConditionKind::RootSumLeading,
            Value::Symbolic(leading.clone()),
        )?;
        let kind = ConditionKind::RootSumDiscriminant;
        let same = |s: &Statement| matches!(s, Statement::Discriminant { polynomial: p, .. } if p == polynomial);
        let discriminant = match self.find(kind, same) {
            Some(i) => i,
            None => {
                let claim = certify_discriminant(ctx, table, polynomial)?;
                let statement = Statement::Discriminant {
                    polynomial: polynomial.clone(),
                    claim,
                };
                self.push(kind, statement)
            }
        };
        Ok([leading, discriminant])
    }

    /// Whether the run is unconditional: every condition proved.
    pub fn unconditional(&self) -> bool {
        self.conditions.iter().all(Condition::proved)
    }

    /// The conditions with an assumed part, in order: what an answer states, and why "not elementary" is undecided.
    pub fn assumed(&self) -> Vec<&Condition> {
        self.conditions.iter().filter(|c| !c.proved()).collect()
    }

    /// Checks the whole record without producers: the symbol table, then every condition (`tower` for algebraic
    /// ones).
    pub fn verify(
        &self,
        ctx: &mut Ctx,
        table: &ConstantTable,
        tower: Option<&AlgebraicTower<SymbolicConstants>>,
    ) -> Res<()> {
        table.verify(ctx)?;
        for c in &self.conditions {
            c.verify(ctx, table, tower)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
