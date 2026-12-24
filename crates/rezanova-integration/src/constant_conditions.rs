// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L16 (9A G1, typed in G2a): a run's record of the obligations it relied on about the symbolic constants (decisions
//! 13, 15 and 22), each proved by a certificate or assumed.
//!
//! **The obligation types** ([`Obligation`], decision 22): x ≠ 0, x ∉ Z, x ∉ Q, Q-linear independence of values, and
//! algebraic independence of symbols. A Risch run branches on all of them, not only on nonzero tests
//! ([`crate::constant_obligations`] says why and how each is certified).
//!
//! **The kinds** ([`ConditionKind`]) say why a condition is stated, and each allows one or two types
//! ([`ConditionKind::allows`]):
//! - **nonzero** (decision 13): an answer over constants only assumed independent states every denominator built from
//!   them, every logarithm's argument (∫ (c₂ − 2c₁)/((c₂ − 2c₁)x) dx = log((c₂ − 2c₁)x) has no such denominator, yet
//!   gives log 0 at c₂ = 2c₁), and the leading coefficient and discriminant behind every formal root sum (and behind
//!   an algebraic constant's minimal polynomial);
//! - **not an integer or not rational:** pole bounds, degree bounds, and ratios in the structure theorem;
//! - **Q-linearly independent:** the structure theorem, limited integration and residues;
//! - **algebraically independent:** irreducibility over Q(c) and torsion by generic specialization.
//!
//! Every kind but the nonzero ones is used from later gates.
//!
//! **A condition** ([`Condition`]) is its kind and a statement with its claim ([`Statement`]): x ≠ 0 for x in Q(c)
//! ([`crate::constant_nonzero`]), x ≠ 0 for x in Q(c)(α) through its norm, disc R ≠ 0 through res(R, R′)
//! ([`crate::constant_nonzero::algebraic`]), or one of the other four types. It is proved when every part of its
//! claim is.
//!
//! **The record** ([`Conditions`]) keeps them in the order the run met them, each statement once. The run is
//! unconditional when every condition is proved ([`Conditions::unconditional`]). "Not elementary" may be given only
//! then, when every obligation of every type is proved ([`Conditions::negative_answer`], decisions 15 and 22);
//! otherwise the answer is "undecided", naming the assumed obligations ([`Conditions::assumed`]). A verified answer
//! states only its assumed nonzero conditions ([`Conditions::provisos`], decision 13), since an antiderivative found
//! over constants assumed independent stays correct when they are dependent (decision 5). [`Conditions::verify`]
//! checks the symbol table and then every condition, with no producer.
//!
//! The record belongs to one state of the table: after a refinement ([`crate::constant_symbols::Substitution`]) its
//! elements are re-expressed and certified again.

use alloc::vec::Vec;

use crate::algebraic::{Alg, AlgebraicTower};
use crate::constant_nonzero::algebraic::{
    Through, certify_algebraic, certify_discriminant, verify_algebraic, verify_discriminant,
};
use crate::constant_nonzero::{Nonzero, certify, verify};
pub use crate::constant_obligations::Obligation;
use crate::constant_obligations::{
    Independence, Irrational, Linear, NonInteger, Status, Subject, certify_algebraically_independent,
    certify_independent, certify_not_integer, certify_not_rational, verify_algebraically_independent,
    verify_independent, verify_not_integer, verify_not_rational,
};
use crate::constant_symbols::{ConstantTable, Value};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::poly::Poly;
use crate::symbolic_constants::SymbolicConstants;
use crate::tower::Element;

/// Why a condition is stated (decisions 13 and 22).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConditionKind {
    /// A denominator built from the constants (nonzero).
    Denominator,
    /// A logarithm's argument (nonzero).
    LogarithmArgument,
    /// The leading coefficient of a formal root sum's polynomial, or of a minimal polynomial (nonzero).
    RootSumLeading,
    /// The discriminant of a formal root sum's polynomial, or of a minimal polynomial (nonzero).
    RootSumDiscriminant,
    /// A pole bound (not an integer, or not rational).
    PoleBound,
    /// A degree bound (not an integer, or not rational).
    DegreeBound,
    /// A ratio in the structure theorem (not an integer, or not rational).
    StructureRatio,
    /// The structure theorem's independence (Q-linear).
    StructureTheorem,
    /// Limited integration (Q-linear).
    LimitedIntegration,
    /// Residues (Q-linear).
    Residues,
    /// Irreducibility over Q(c) relied on (algebraic independence).
    Irreducibility,
    /// Torsion by specialization at the generic point (algebraic independence).
    Torsion,
}

impl ConditionKind {
    /// Whether a condition of this kind may state an obligation of this type.
    pub fn allows(self, obligation: Obligation) -> bool {
        use ConditionKind as K;
        match self {
            K::Denominator | K::LogarithmArgument | K::RootSumLeading | K::RootSumDiscriminant => {
                obligation == Obligation::NonZero
            }
            K::PoleBound | K::DegreeBound | K::StructureRatio => {
                matches!(obligation, Obligation::NotInteger | Obligation::NotRational)
            }
            K::StructureTheorem | K::LimitedIntegration | K::Residues => obligation == Obligation::QLinearlyIndependent,
            K::Irreducibility | K::Torsion => obligation == Obligation::AlgebraicallyIndependent,
        }
    }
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
    /// x ∉ Q.
    NotRational {
        /// x.
        subject: Subject,
        /// The claim.
        claim: Status<Irrational>,
    },
    /// x ∉ Z.
    NotInteger {
        /// x.
        subject: Subject,
        /// The claim.
        claim: Status<NonInteger>,
    },
    /// v₁, …, v_r ∈ Q(c) linearly independent over Q.
    LinearlyIndependent {
        /// The values.
        values: Vec<Value>,
        /// The claim.
        claim: Status<Linear>,
    },
    /// Symbols algebraically independent over Q.
    AlgebraicallyIndependent {
        /// The symbols, increasing.
        symbols: Vec<usize>,
        /// The claim.
        claim: Status<Independence>,
    },
}

impl Statement {
    /// Its obligation type.
    pub fn obligation(&self) -> Obligation {
        match self {
            Statement::Value { .. } | Statement::Algebraic { .. } | Statement::Discriminant { .. } => {
                Obligation::NonZero
            }
            Statement::NotRational { .. } => Obligation::NotRational,
            Statement::NotInteger { .. } => Obligation::NotInteger,
            Statement::LinearlyIndependent { .. } => Obligation::QLinearlyIndependent,
            Statement::AlgebraicallyIndependent { .. } => Obligation::AlgebraicallyIndependent,
        }
    }

    /// Whether checking it needs the algebraic field.
    fn needs_field(&self) -> bool {
        matches!(
            self,
            Statement::Algebraic { .. }
                | Statement::NotRational {
                    subject: Subject::Algebraic(_),
                    ..
                }
                | Statement::NotInteger {
                    subject: Subject::Algebraic(_),
                    ..
                }
        )
    }
}

/// What a run that found no elementary antiderivative may answer (decisions 15 and 22).
#[derive(Clone, Debug, PartialEq)]
pub enum NegativeAnswer<'a> {
    /// Every obligation of every type is proved: "not elementary".
    NotElementary,
    /// Some obligation is assumed: "undecided", naming the assumed ones in order.
    Undecided(Vec<&'a Condition>),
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
    /// Its obligation type.
    pub fn obligation(&self) -> Obligation {
        self.statement.obligation()
    }

    /// Whether its claim is proved.
    pub fn proved(&self) -> bool {
        match &self.statement {
            Statement::Value { claim, .. } => claim.proved(),
            Statement::Algebraic { claim, .. } | Statement::Discriminant { claim, .. } => claim.proved(),
            Statement::NotRational { claim, .. } => claim.proved(),
            Statement::NotInteger { claim, .. } => claim.proved(),
            Statement::LinearlyIndependent { claim, .. } => claim.proved(),
            Statement::AlgebraicallyIndependent { claim, .. } => claim.proved(),
        }
    }

    /// Checks it without producers (`tower` for a statement about Q(c)(α)).
    pub fn verify(
        &self,
        ctx: &mut Ctx,
        table: &ConstantTable,
        tower: Option<&AlgebraicTower<SymbolicConstants>>,
    ) -> Res<()> {
        demand(
            self.kind.allows(self.obligation()),
            Code::VerificationFailed,
            "condition kind and obligation",
        )?;
        let discriminant = matches!(self.statement, Statement::Discriminant { .. });
        demand(
            discriminant == (self.kind == ConditionKind::RootSumDiscriminant),
            Code::VerificationFailed,
            "condition kind and statement",
        )?;
        if self.statement.needs_field() && tower.is_none() {
            return fail(Code::VerificationFailed, "an algebraic condition needs its field");
        }
        match &self.statement {
            Statement::Value { element, claim } => verify(ctx, table, element, claim),
            Statement::Algebraic { element, claim } => match tower {
                Some(t) => verify_algebraic(ctx, table, t, element, claim),
                None => fail(Code::VerificationFailed, "an algebraic condition needs its field"),
            },
            Statement::Discriminant { polynomial, claim } => verify_discriminant(ctx, table, polynomial, claim),
            Statement::NotRational { subject, claim } => verify_not_rational(ctx, table, tower, subject, claim),
            Statement::NotInteger { subject, claim } => verify_not_integer(ctx, table, tower, subject, claim),
            Statement::LinearlyIndependent { values, claim } => verify_independent(ctx, table, values, claim),
            Statement::AlgebraicallyIndependent { symbols, claim } => {
                verify_algebraically_independent(ctx, table, symbols, claim)
            }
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

    /// Records "x ≠ 0" for x in Q(c) (any nonzero kind but the discriminant's), certified; returns its index. A
    /// producer.
    pub fn add_value(&mut self, ctx: &mut Ctx, table: &ConstantTable, kind: ConditionKind, x: Value) -> Res<usize> {
        Self::allowed(kind, Obligation::NonZero)?;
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
        Self::allowed(kind, Obligation::NonZero)?;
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

    /// Fails unless the kind allows the obligation type (a producer's input check).
    fn allowed(kind: ConditionKind, obligation: Obligation) -> Res<()> {
        demand(
            kind.allows(obligation),
            Code::InvalidInput,
            "the condition's kind does not allow this obligation type",
        )
    }

    /// Records "x ∉ Q" (`tower` for x in Q(c)(α)), certified; returns its index. A producer; refuses a formal
    /// rational ([`crate::constant_obligations::formal_rational`] gives it to the run).
    pub fn add_not_rational(
        &mut self,
        ctx: &mut Ctx,
        table: &ConstantTable,
        tower: Option<&AlgebraicTower<SymbolicConstants>>,
        kind: ConditionKind,
        subject: Subject,
    ) -> Res<usize> {
        Self::allowed(kind, Obligation::NotRational)?;
        let same = |s: &Statement| matches!(s, Statement::NotRational { subject: x, .. } if *x == subject);
        if let Some(i) = self.find(kind, same) {
            return Ok(i);
        }
        let claim = certify_not_rational(ctx, table, tower, &subject)?;
        Ok(self.push(kind, Statement::NotRational { subject, claim }))
    }

    /// Records "x ∉ Z" (`tower` for x in Q(c)(α)), certified; returns its index. A producer; refuses a formal
    /// integer.
    pub fn add_not_integer(
        &mut self,
        ctx: &mut Ctx,
        table: &ConstantTable,
        tower: Option<&AlgebraicTower<SymbolicConstants>>,
        kind: ConditionKind,
        subject: Subject,
    ) -> Res<usize> {
        Self::allowed(kind, Obligation::NotInteger)?;
        let same = |s: &Statement| matches!(s, Statement::NotInteger { subject: x, .. } if *x == subject);
        if let Some(i) = self.find(kind, same) {
            return Ok(i);
        }
        let claim = certify_not_integer(ctx, table, tower, &subject)?;
        Ok(self.push(kind, Statement::NotInteger { subject, claim }))
    }

    /// Records "v₁, …, v_r are Q-linearly independent", certified; returns its index. A producer; refuses formally
    /// dependent values.
    pub fn add_independent(
        &mut self,
        ctx: &mut Ctx,
        table: &ConstantTable,
        kind: ConditionKind,
        values: Vec<Value>,
    ) -> Res<usize> {
        Self::allowed(kind, Obligation::QLinearlyIndependent)?;
        let same = |s: &Statement| matches!(s, Statement::LinearlyIndependent { values: v, .. } if *v == values);
        if let Some(i) = self.find(kind, same) {
            return Ok(i);
        }
        let claim = certify_independent(ctx, table, &values)?;
        Ok(self.push(kind, Statement::LinearlyIndependent { values, claim }))
    }

    /// Records "these symbols (increasing) are algebraically independent", certified; returns its index. A
    /// producer.
    pub fn add_algebraically_independent(
        &mut self,
        ctx: &mut Ctx,
        table: &ConstantTable,
        kind: ConditionKind,
        symbols: Vec<usize>,
    ) -> Res<usize> {
        Self::allowed(kind, Obligation::AlgebraicallyIndependent)?;
        let same = |s: &Statement| matches!(s, Statement::AlgebraicallyIndependent { symbols: v, .. } if *v == symbols);
        if let Some(i) = self.find(kind, same) {
            return Ok(i);
        }
        let claim = certify_algebraically_independent(ctx, table, &symbols)?;
        Ok(self.push(kind, Statement::AlgebraicallyIndependent { symbols, claim }))
    }

    /// Whether the run is unconditional: every condition of every type proved.
    pub fn unconditional(&self) -> bool {
        self.conditions.iter().all(Condition::proved)
    }

    /// The conditions with an assumed part, in order, of every type: why "not elementary" is undecided.
    pub fn assumed(&self) -> Vec<&Condition> {
        self.conditions.iter().filter(|c| !c.proved()).collect()
    }

    /// The assumed nonzero conditions, in order: the provisos a verified answer states (decision 13). The other
    /// types matter only to "not elementary" (decision 22).
    pub fn provisos(&self) -> Vec<&Condition> {
        self.conditions
            .iter()
            .filter(|c| c.obligation() == Obligation::NonZero && !c.proved())
            .collect()
    }

    /// What a run that found no elementary antiderivative may answer: "not elementary" only when every obligation
    /// of every type is proved, otherwise "undecided" naming the assumed ones (decisions 15 and 22).
    pub fn negative_answer(&self) -> NegativeAnswer<'_> {
        let assumed = self.assumed();
        if assumed.is_empty() {
            NegativeAnswer::NotElementary
        } else {
            NegativeAnswer::Undecided(assumed)
        }
    }

    /// Checks the whole record without producers: the symbol table, then every condition (`tower` for those about
    /// Q(c)(α)).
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
