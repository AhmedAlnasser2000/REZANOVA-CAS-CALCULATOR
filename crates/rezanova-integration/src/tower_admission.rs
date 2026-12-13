// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L5 (PORT3 G3c): certified towers and their admission (ports of `core/recursive-certified-tower.ts`,
//! `core/recursive-differential-admission.ts` and `core/structured-differential-admission.ts`, with the exp/log tower
//! check of `core/transcendental-domain.ts`).
//!
//! A [`CertifiedTower`] can only be built by admission (owner's choice, 2026-12-07): its fields are private, each level
//! keeps its full admission evidence, and [`CertifiedTower::check`] re-verifies everything from scratch. TypeScript's
//! per-operation re-verification (`ScopedProof`) and immutability walks (`owned-validation`) guard against forged
//! objects, which Rust's types rule out; they are not ported.
//! - **First level** over Q(x): PORT2's exponential admission or PORT3 G2b's logarithmic one.
//! - **Recursive** admission of t′ = η (primitive, or log a with η = a′/a) or t′/t = η (hyperexponential, or e^a with
//!   η = a′) over a certified tower: a primitive is admitted exactly when η has no antiderivative in the field below
//!   (limited integration), a hyperexponential exactly when η is not a radical logarithmic derivative there
//!   (membership). A dependent construction gets its invariant: t − v constant, or t^n/Π g_j^{e_j} constant.
//! - **Structured** admission (the structure theorem) of log a or e^a over a tower of logarithms and exponentials: the
//!   new level is dependent exactly when η (log) or a (exp) is a constant combination of the levels' rates (log), or of
//!   1, the exponentials' arguments and the logarithms (exp); one coefficient system over Q decides it.
//!
//! Every admission carries the conditions of the tower, the argument (nonzero for a logarithm) and the rate.
//!
//! Since PORT3 G5a each admission also keeps its argument's derivative and its systems' descents and eliminations,
//! and [`CertifiedTower::verify`] rebuilds a tower from its evidence without admitting anything again
//! ([`check`]).

use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::admission::{ExponentialAdmission, check_admission};
use crate::coefficients::{Descended, TowerSystem, descend_evidence};
use crate::conditions::{ConditionSource, Conditions, conditions, tower_sources};
use crate::differential::Monomial;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::RationalField;
use crate::linear::{LinearSolution, Outcome, solve_linear_system};
use crate::log_admission::{LogarithmicAdmission, check_logarithm};
use crate::rational::Rational;
use crate::tower::{Element, Kind, Level, Tower};
use crate::tower_derivative::{Derivative, differentiate};
use crate::tower_rde::native_combination;
use crate::tower_rde_solve::{
    Homogeneous, Limited, Parametric, solve_compact_limited, solve_compact_parametric, solve_homogeneous,
    solve_limited, solve_parametric,
};
use crate::tower_relations::{
    Membership, Resonance, TowerRelations, from_qx, hyperexponential_resonance, qx, tower_membership, tower_relations,
};

/// What a new level is built from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Construction {
    /// t = log a.
    Logarithm(Element),
    /// t = e^a.
    Exponential(Element),
    /// t′ = η, given η.
    Primitive(Element),
    /// t′/t = η, given η.
    Hyperexponential(Element),
}

impl Construction {
    /// The argument, or the integrand η (`recursiveConstructionArgument`).
    pub fn argument(&self) -> &Element {
        match self {
            Construction::Logarithm(a)
            | Construction::Exponential(a)
            | Construction::Primitive(a)
            | Construction::Hyperexponential(a) => a,
        }
    }

    /// Whether t′/t lies in the field below (`recursiveConstructionIsHyper`).
    pub fn is_hyper(&self) -> bool {
        matches!(self, Construction::Exponential(_) | Construction::Hyperexponential(_))
    }

    fn is_logarithm(&self) -> bool {
        matches!(self, Construction::Logarithm(_))
    }
}

/// Why a dependent construction adds nothing (`RecursiveAdmissionInvariant`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Invariant {
    /// t − representative is constant: D(representative) = η.
    Additive {
        /// The representative.
        representative: Element,
        /// Its derivative, η.
        derivative: Element,
    },
    /// t^index / Π factors_j^{powers_j} is constant.
    Multiplicative {
        /// The least index.
        index: BigInt,
        /// The factors below.
        factors: Vec<Element>,
        /// Their powers.
        powers: Vec<BigInt>,
    },
}

/// A first level over Q(x), PORT2's or PORT3 G2b's admission.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FirstLevel {
    /// t = e^a.
    Exponential(ExponentialAdmission),
    /// t = log a.
    Logarithmic(LogarithmicAdmission),
}

/// The evidence of a recursive admission (`RecursiveAdmissionEvidence`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecursiveAdmission {
    /// The construction.
    pub construction: Construction,
    /// The argument's derivative, for a logarithm or an exponential.
    pub derivative: Option<Derivative>,
    /// η.
    pub rate: Element,
    /// For a primitive: limited integration of η below.
    pub primitive: Option<Rc<Limited>>,
    /// For a hyperexponential: whether η is a radical logarithmic derivative below.
    pub hyperexponential: Option<Membership>,
    /// Whether the level is admitted.
    pub admitted: bool,
    /// The conditions of the tower, the argument and the rate.
    pub conditions: Conditions,
}

/// The evidence of a structured admission (`StructuredAdmissionEvidence`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StructuredAdmission {
    /// The construction: a logarithm or an exponential.
    pub construction: Construction,
    /// The argument's derivative.
    pub derivative: Derivative,
    /// η.
    pub rate: Element,
    /// The coefficient system over Q, with its descent.
    pub comparison: Descended,
    /// Its elimination.
    pub linear: LinearSolution<Rational>,
    /// Its particular solution, when it is consistent (dependent).
    pub particular: Option<Vec<Rational>>,
    /// For a dependent logarithm: v with D(v) = η.
    pub additive: Option<Derivative>,
    /// For a dependent exponential: the least radical index of η.
    pub membership: Option<Membership>,
    /// Whether the level is admitted.
    pub admitted: bool,
    /// The conditions of the tower, the argument and the rate.
    pub conditions: Conditions,
}

/// How a level of a certified tower was admitted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LevelProof {
    /// Over Q(x).
    FirstLevel(Box<FirstLevel>),
    /// By recursive admission.
    Recursive(Rc<RecursiveAdmission>),
    /// By the structure theorem.
    Structured(Rc<StructuredAdmission>),
}

/// A tower Q(x)(t_1)…(t_k) whose every level was admitted (`CertifiedTowerView`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CertifiedTower {
    tower: Tower,
    proofs: Vec<LevelProof>,
}

/// An admission's outcome: the certified tower, or the dependency's invariant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Admission<E> {
    /// Admitted: the tower with the new level.
    Admitted(CertifiedTower, Rc<E>),
    /// Dependent: no new level.
    Dependent(Rc<E>, Invariant),
}

impl CertifiedTower {
    /// Q(x) (`CertifiedTowerView.rationalFunctions`).
    pub fn rational_functions() -> CertifiedTower {
        CertifiedTower {
            tower: Tower { levels: Vec::new() },
            proofs: Vec::new(),
        }
    }

    /// The tower.
    pub fn tower(&self) -> &Tower {
        &self.tower
    }

    /// The levels' proofs, bottom first.
    pub fn proofs(&self) -> &[LevelProof] {
        &self.proofs
    }

    /// The top height.
    pub fn height(&self) -> usize {
        self.tower.height()
    }

    /// The certified tower of height h ≤ the top: its first h − 1 levels (`view.parent`, repeatedly).
    pub fn truncated(&self, h: usize) -> Res<CertifiedTower> {
        demand(
            h >= 1 && h <= self.height(),
            Code::DomainMismatch,
            "certified tower height",
        )?;
        Ok(CertifiedTower {
            tower: Tower {
                levels: self.tower.levels[..h - 1].to_vec(),
            },
            proofs: self.proofs[..h - 1].to_vec(),
        })
    }

    fn extended(&self, level: Level, proof: LevelProof) -> CertifiedTower {
        let mut tower = self.tower.clone();
        tower.levels.push(level);
        let mut proofs = self.proofs.clone();
        proofs.push(proof);
        CertifiedTower { tower, proofs }
    }

    /// Q(x)(t) from a first-level admission (`CertifiedTowerView.firstLevel`), checked.
    pub fn first_level(ctx: &mut Ctx, admission: FirstLevel) -> Res<CertifiedTower> {
        let q = qx()?;
        let base = CertifiedTower::rational_functions();
        let (kind, argument, derivative) = match &admission {
            FirstLevel::Exponential(a) => {
                let field = Monomial::exponential(q.clone(), "t", a.derivative.clone())?;
                check_admission(ctx, &q, &field, a)?;
                (Kind::Exponential, &a.argument, &a.derivative)
            }
            FirstLevel::Logarithmic(a) => {
                let rule = crate::field::IntegralDomain::exact_divide(&q, ctx, &a.derivative, &a.argument)?;
                let field = Monomial::logarithmic(q.clone(), "t", rule)?;
                check_logarithm(ctx, &q, &field, a)?;
                (Kind::Logarithmic, &a.argument, &a.derivative)
            }
        };
        let tower = base.tower();
        let argument = from_qx(ctx, tower, argument)?;
        let derivative = from_qx(ctx, tower, derivative)?;
        let rule = match kind {
            Kind::Exponential => derivative,
            Kind::Logarithmic => tower.div(ctx, 1, &derivative, &argument)?,
        };
        let level = Level {
            kind,
            argument,
            rule,
            logarithm: kind == Kind::Logarithmic,
        };
        Ok(base.extended(level, LevelProof::FirstLevel(Box::new(admission))))
    }

    /// Re-verifies every level from scratch: each admission is run again on the tower below and must give the same
    /// evidence, admitted (`verifyCertifiedTower`).
    pub fn check(&self, ctx: &mut Ctx) -> Res<()> {
        demand(
            self.tower.levels.len() == self.proofs.len(),
            Code::VerificationFailed,
            "certified tower coverage",
        )?;
        let mut rebuilt = CertifiedTower::rational_functions();
        for proof in &self.proofs {
            ctx.tick(1)?;
            rebuilt = match proof {
                LevelProof::FirstLevel(a) => {
                    demand(
                        rebuilt.height() == 1,
                        Code::VerificationFailed,
                        "certified first-level view coverage",
                    )?;
                    CertifiedTower::first_level(ctx, (**a).clone())?
                }
                LevelProof::Recursive(e) => match admit_recursive(ctx, &rebuilt, e.construction.clone())? {
                    Admission::Admitted(next, again) if again == *e => next,
                    _ => return fail(Code::VerificationFailed, "recursive certified view evidence"),
                },
                LevelProof::Structured(e) => match admit_structured(ctx, &rebuilt, e.construction.clone())? {
                    Admission::Admitted(next, again) if again == *e => next,
                    _ => return fail(Code::VerificationFailed, "structured certified view evidence"),
                },
            };
        }
        demand(
            rebuilt == *self,
            Code::VerificationFailed,
            "certified tower reconstruction",
        )
    }

    /// Verifies every level from its evidence, admitting nothing again (`verifyTowerEvidence`): a first level by its
    /// checker, a recursive or structured level by [`check`], each over the tower rebuilt so far.
    pub fn verify(&self, ctx: &mut Ctx) -> Res<()> {
        demand(
            self.tower.levels.len() == self.proofs.len(),
            Code::VerificationFailed,
            "certified tower coverage",
        )?;
        let rebuilt = CertifiedTower::from_proofs(ctx, self.proofs.clone())?;
        demand(
            rebuilt == *self,
            Code::VerificationFailed,
            "certified tower reconstruction",
        )
    }

    /// The certified tower its level proofs build, bottom first, each admission verified on the tower below it and
    /// none run again (PORT3 G5c: how a proof's tower is read back).
    pub fn from_proofs(ctx: &mut Ctx, proofs: Vec<LevelProof>) -> Res<CertifiedTower> {
        let mut rebuilt = CertifiedTower::rational_functions();
        for proof in &proofs {
            ctx.tick(1)?;
            rebuilt = match proof {
                LevelProof::FirstLevel(a) => {
                    demand(
                        rebuilt.height() == 1,
                        Code::VerificationFailed,
                        "certified first-level view coverage",
                    )?;
                    CertifiedTower::first_level(ctx, (**a).clone())?
                }
                LevelProof::Recursive(e) => {
                    verify_recursive_admission(ctx, &rebuilt, &e.construction, e)?;
                    demand(
                        e.admitted,
                        Code::VerificationFailed,
                        "recursive certified view evidence",
                    )?;
                    rebuilt.extended(level(&e.construction, &e.rate), proof.clone())
                }
                LevelProof::Structured(e) => {
                    verify_structured_admission(ctx, &rebuilt, &e.construction, e)?;
                    demand(
                        e.admitted,
                        Code::VerificationFailed,
                        "structured certified view evidence",
                    )?;
                    rebuilt.extended(level(&e.construction, &e.rate), proof.clone())
                }
            };
        }
        Ok(rebuilt)
    }

    /// The relations among inputs of the top field (`solveRecursiveLogarithmicRelations`).
    pub fn relations(&self, ctx: &mut Ctx, inputs: &[Element]) -> Res<TowerRelations> {
        tower_relations(ctx, &self.tower, self.height(), inputs)
    }

    /// Whether an element of the top field is a (radical) logarithmic derivative.
    pub fn membership(&self, ctx: &mut Ctx, input: &Element) -> Res<Membership> {
        tower_membership(ctx, &self.tower, self.height(), input)
    }

    /// The hyperexponential resonance of α (of the field below) at an exponential top level.
    pub fn resonance(&self, ctx: &mut Ctx, alpha: &Element) -> Res<Resonance> {
        hyperexponential_resonance(ctx, &self.tower, self.height(), alpha)
    }

    /// The homogeneous family of y′ + a·y = Σ c_j·f_j over the top field.
    pub fn homogeneous(&self, ctx: &mut Ctx, a: &Element, forcing: &[Element]) -> Res<Rc<Homogeneous>> {
        solve_homogeneous(ctx, &self.tower, self.height(), a, forcing)
    }

    /// The family of y′ + a·y = b + Σ c_j·f_j over the top field (`solveRecursiveParametricRde`).
    pub fn parametric(&self, ctx: &mut Ctx, a: &Element, b: &Element, forcing: &[Element]) -> Res<Rc<Parametric>> {
        solve_parametric(ctx, &self.tower, self.height(), a, b, forcing)
    }

    /// The same, with the rank-block solver's evidence (`solveCompactRecursiveParametricRde`).
    pub fn compact_parametric(&self, ctx: &mut Ctx, a: &Element, b: &Element, forcing: &[Element]) -> Res<Parametric> {
        solve_compact_parametric(ctx, &self.tower, self.height(), a, b, forcing)
    }

    /// Limited integration over the top field (`solveRecursiveLimitedIntegration`).
    pub fn limited(&self, ctx: &mut Ctx, f: &Element, generators: &[Element]) -> Res<Rc<Limited>> {
        solve_limited(ctx, &self.tower, self.height(), f, generators)
    }

    /// The same, with the rank-block solver's evidence (`solveCompactRecursiveLimitedIntegration`).
    pub fn compact_limited(&self, ctx: &mut Ctx, f: &Element, generators: &[Element]) -> Res<Limited> {
        solve_compact_limited(ctx, &self.tower, self.height(), f, generators)
    }
}

/// D(a), for a logarithm or an exponential, and η for a construction over the field of height h (`rate`).
fn rate(ctx: &mut Ctx, tower: &Tower, h: usize, c: &Construction) -> Res<(Option<Derivative>, Element)> {
    let derivative = match c {
        Construction::Logarithm(a) | Construction::Exponential(a) => Some(differentiate(ctx, tower, h, a)?),
        _ => None,
    };
    let eta = eta(ctx, tower, h, c, derivative.as_ref())?;
    Ok((derivative, eta))
}

/// η from the construction and its argument's derivative.
pub(crate) fn eta(ctx: &mut Ctx, tower: &Tower, h: usize, c: &Construction, d: Option<&Derivative>) -> Res<Element> {
    match (c, d) {
        (Construction::Primitive(eta) | Construction::Hyperexponential(eta), None) => Ok(eta.clone()),
        (Construction::Logarithm(a), Some(d)) => tower.div(ctx, h, &d.derivative, a),
        (Construction::Exponential(_), Some(d)) => Ok(d.derivative.clone()),
        _ => fail(Code::VerificationFailed, "admission exact native derivation"),
    }
}

/// The checks every admission makes of its construction (`validate`).
pub(crate) fn validate(ctx: &mut Ctx, parent: &CertifiedTower, c: &Construction) -> Res<()> {
    let h = parent.height();
    parent.tower.check(ctx, h, c.argument())?;
    if c.is_logarithm() {
        demand(
            !parent.tower.is_zero(c.argument()),
            Code::DivisionByZero,
            "zero logarithm argument",
        )?;
    }
    Ok(())
}

/// The new level of an admitted construction.
pub(crate) fn level(c: &Construction, eta: &Element) -> Level {
    Level {
        kind: if c.is_hyper() {
            Kind::Exponential
        } else {
            Kind::Logarithmic
        },
        argument: c.argument().clone(),
        rule: eta.clone(),
        logarithm: c.is_logarithm(),
    }
}

/// The conditions of an admission: the tower's, the argument's and the rate's, in the new field (`sources`). The
/// sources lie in the field below, so the parent tower holds every view they need.
pub(crate) fn admission_conditions(
    ctx: &mut Ctx,
    parent: &CertifiedTower,
    c: &Construction,
    eta: &Element,
) -> Res<Conditions> {
    let h = parent.height();
    let mut sources = tower_sources(ctx, parent.tower(), h)?;
    sources.push(ConditionSource {
        path: "construction.argument".into(),
        height: h,
        value: c.argument().clone(),
        nonzero: c.is_logarithm(),
    });
    sources.push(ConditionSource {
        path: "construction.rate".into(),
        height: h,
        value: eta.clone(),
        nonzero: false,
    });
    conditions(ctx, parent.tower(), h + 1, &sources)
}

/// The invariant of a dependent hyperexponential: the least-index relation.
fn multiplicative(m: &Membership) -> Res<Invariant> {
    let Some(w) = &m.witness else {
        return fail(Code::VerificationFailed, "dependent multiplicative witness");
    };
    Ok(Invariant::Multiplicative {
        index: w.index.clone(),
        factors: m.relations.factor_values(),
        powers: w.powers.clone(),
    })
}

/// Admits a primitive, hyperexponential, logarithm or exponential over a certified tower
/// (`certifyRecursiveDifferentialExtension`).
pub fn admit_recursive(
    ctx: &mut Ctx,
    parent: &CertifiedTower,
    construction: Construction,
) -> Res<Admission<RecursiveAdmission>> {
    validate(ctx, parent, &construction)?;
    let (tower, h) = (parent.tower(), parent.height());
    let (derivative, eta) = rate(ctx, tower, h, &construction)?;
    let (primitive, hyperexponential, admitted) = if construction.is_hyper() {
        let m = tower_membership(ctx, tower, h, &eta)?;
        let admitted = !m.radical;
        (None, Some(m), admitted)
    } else {
        let l = solve_limited(ctx, tower, h, &eta, &[])?;
        let admitted = l.family.is_none();
        (Some(l), None, admitted)
    };
    let conditions = admission_conditions(ctx, parent, &construction, &eta)?;
    let evidence = Rc::new(RecursiveAdmission {
        construction,
        derivative,
        rate: eta,
        primitive,
        hyperexponential,
        admitted,
        conditions,
    });
    if admitted {
        let next = parent.extended(
            level(&evidence.construction, &evidence.rate),
            LevelProof::Recursive(evidence.clone()),
        );
        return Ok(Admission::Admitted(next, evidence));
    }
    let invariant = match (&evidence.primitive, &evidence.hyperexponential) {
        (Some(l), _) => match &l.family {
            Some(f) => Invariant::Additive {
                representative: f.particular.value.clone(),
                derivative: f.particular.derivative.clone(),
            },
            None => return fail(Code::VerificationFailed, "dependent additive witness"),
        },
        (None, Some(m)) => multiplicative(m)?,
        _ => return fail(Code::VerificationFailed, "admission criterion coverage"),
    };
    Ok(Admission::Dependent(evidence, invariant))
}

/// The argument of a tagged level (`previousArgument`); fails for a level given by its integrand.
pub(crate) fn previous_argument(proof: &LevelProof, level: &Level) -> Res<Element> {
    match proof {
        LevelProof::FirstLevel(_) | LevelProof::Structured(_) => Ok(level.argument.clone()),
        LevelProof::Recursive(e) => match e.construction {
            Construction::Logarithm(_) | Construction::Exponential(_) => Ok(level.argument.clone()),
            _ => fail(Code::DomainMismatch, "structure theorem requires tagged parent chain"),
        },
    }
}

/// The value of a level used by the structure theorem: an exponential's argument, a logarithm's generator.
pub(crate) fn level_value(ctx: &mut Ctx, parent: &CertifiedTower, i: usize) -> Res<Element> {
    let (tower, h) = (parent.tower(), parent.height());
    let level = &tower.levels[i];
    let v = if level.kind == Kind::Exponential {
        let a = previous_argument(&parent.proofs[i], level)?;
        tower.embed(ctx, i + 1, h, &a)?
    } else {
        let g = tower.generator(ctx, i + 2)?;
        tower.embed(ctx, i + 2, h, &g)?
    };
    Ok(v)
}

/// The structure theorem's system (`structuredAdmissionSystem`): one row over the field of height h, its columns the
/// exponential's constant 1 first, then each level's rate (logarithm) or value (exponential).
pub(crate) fn structured_system(
    ctx: &mut Ctx,
    parent: &CertifiedTower,
    c: &Construction,
    eta: &Element,
) -> Res<TowerSystem> {
    let (tower, h) = (parent.tower(), parent.height());
    let exponential = matches!(c, Construction::Exponential(_));
    let mut columns = Vec::new();
    if exponential {
        columns.push(tower.one(h));
    }
    for i in 0..tower.levels.len() {
        ctx.allocate(1)?;
        columns.push(if exponential {
            level_value(ctx, parent, i)?
        } else {
            tower.embed(ctx, i + 1, h, &tower.levels[i].rule)?
        });
    }
    let rhs = if exponential { c.argument().clone() } else { eta.clone() };
    Ok(TowerSystem {
        columns: columns.len(),
        matrix: alloc::vec![columns],
        rhs: alloc::vec![rhs],
    })
}

/// Admits log a or e^a over a certified tower of logarithms and exponentials by the structure theorem
/// (`certifyStructuredDifferentialExtension`).
pub fn admit_structured(
    ctx: &mut Ctx,
    parent: &CertifiedTower,
    construction: Construction,
) -> Res<Admission<StructuredAdmission>> {
    demand(
        matches!(construction, Construction::Logarithm(_) | Construction::Exponential(_)),
        Code::InvalidInput,
        "tagged construction descriptor",
    )?;
    // The parent chain must be tagged (`requireExpLogTower`).
    for (proof, level) in parent.proofs.iter().zip(&parent.tower.levels) {
        if let Err(e) = previous_argument(proof, level) {
            return Err(crate::execution::Error {
                code: Code::Unsupported,
                reason: e.reason,
            });
        }
    }
    validate(ctx, parent, &construction)?;
    let (tower, h) = (parent.tower(), parent.height());
    let (derivative, eta) = rate(ctx, tower, h, &construction)?;
    let Some(derivative) = derivative else {
        return fail(Code::InvalidInput, "tagged construction descriptor");
    };
    let system = structured_system(ctx, parent, &construction, &eta)?;
    let comparison = descend_evidence(ctx, tower, h, &system)?;
    let linear = solve_linear_system(ctx, &RationalField, &comparison.system)?;
    let particular = match &linear.outcome {
        Outcome::Consistent { particular, .. } => Some(particular.clone()),
        Outcome::Inconsistent { .. } => None,
    };
    let admitted = particular.is_none();
    let (mut additive, mut membership) = (None, None);
    if let Some(p) = &particular {
        if construction.is_logarithm() {
            let values = (0..tower.levels.len())
                .map(|i| level_value(ctx, parent, i))
                .collect::<Res<Vec<_>>>()?;
            let v = native_combination(ctx, tower, h, &values, p)?;
            let d = differentiate(ctx, tower, h, &v)?;
            demand(
                d.derivative == eta,
                Code::VerificationFailed,
                "independent additive dependence identity",
            )?;
            additive = Some(d);
        } else {
            let m = tower_membership(ctx, tower, h, &eta)?;
            demand(
                m.radical && m.witness.is_some(),
                Code::VerificationFailed,
                "structure relation and complete valuations disagree",
            )?;
            membership = Some(m);
        }
    }
    let conditions = admission_conditions(ctx, parent, &construction, &eta)?;
    let evidence = Rc::new(StructuredAdmission {
        construction,
        derivative,
        rate: eta,
        comparison,
        linear,
        particular,
        additive,
        membership,
        admitted,
        conditions,
    });
    if admitted {
        let next = parent.extended(
            level(&evidence.construction, &evidence.rate),
            LevelProof::Structured(evidence.clone()),
        );
        return Ok(Admission::Admitted(next, evidence));
    }
    let invariant = match (&evidence.additive, &evidence.membership) {
        (Some(v), _) => Invariant::Additive {
            representative: v.input.clone(),
            derivative: evidence.rate.clone(),
        },
        (None, Some(m)) => multiplicative(m)?,
        _ => return fail(Code::VerificationFailed, "missing least-index witness"),
    };
    Ok(Admission::Dependent(evidence, invariant))
}

pub mod check;

pub use check::{verify_recursive_admission, verify_structured_admission};

#[cfg(test)]
mod tests;
