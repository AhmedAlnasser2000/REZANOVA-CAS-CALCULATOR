// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L15 (9A G2a): decision 22's typed obligations beyond "x ≠ 0": a constant that is not rational or not an integer,
//! values that are Q-linearly independent, and symbols that are algebraically independent. Each is proved by a
//! certificate checked without producers, or assumed.
//!
//! **Why nonzero tests are not enough.** A Risch run also branches on facts that are infinitely many nonzero tests
//! (ρ ∉ Z is ρ ≠ 1, ρ ≠ 2, …) or on the absence of any relation among the constants:
//! - pole and degree bounds, and ratios in the structure theorem, ask that a constant not be an integer or rational;
//! - the structure theorem, limited integration and residues ask for Q-linear independence;
//! - irreducibility over Q(c) and torsion by generic specialization hold at the true values only if the constants
//!   have no hidden algebraic relation.
//!
//! The review's fixture F1, adjusted: s₁ = log(3 + 2√2) and s₂ = log(17 + 12√2) are both admissible symbols, yet
//! 17 + 12√2 = (3 + 2√2)², so s₂/s₁ = 2. A run that took "s₂/s₁ is not an integer" as proved would answer "not
//! elementary" for ∫ e^{(s₂/s₁)·log x + x} dx = (x² − 2x + 2)·eˣ. Here that claim stays assumed: the arguments are
//! non-rational with different minimal polynomials, so neither the coprime base nor Zheng's verdict covers them, and
//! two logarithms are not proved algebraically independent.
//!
//! **Formally false claims are refused.** Specialization at the true values is a ring homomorphism wherever it is
//! defined, so a formal rational is that rational there and formally dependent values are dependent there. The
//! producers refuse "not rational" for a formal rational, "not an integer" for a formal integer, and "Q-linearly
//! independent" for formally dependent values ([`formal_rational`] gives the run the rational to branch on). A claim
//! that holds formally may still fail at the true values (F1), so it needs a proof.
//!
//! **Algebraic independence** of a set S of symbols ([`Independence`]):
//! - one transcendental symbol: e^β with β ≠ 0 and log b (Hermite–Lindemann), π (Lindemann), e^{π√g}
//!   (Gel'fond–Schneider), as the nonzero certifier's tier 3;
//! - exponentials of the table's one Lindemann–Weierstrass group: their exponents are a Hermite basis, Q-linearly
//!   independent, so the e^{βⱼ} are algebraically independent (Baker 1975, Thm 1.4);
//! - π with one e^{π√g} (Nesterenko 1996, Cor. 6, p. 1322).
//!
//! Anything else is assumed: two logarithms (Baker gives linear independence only), a logarithm with an exponential,
//! e with π. Each is a case of Schanuel's conjecture, which is not assumed (decision 11).
//!
//! **Q-linear independence** of v₁, …, v_r ∈ Q(c) ([`Linear`]). Write vᵢ = nᵢ/dᵢ, let D be the product of the
//! distinct denominators and Pᵢ = nᵢ·D/dᵢ ∈ Z[c], and let M be the matrix of the Pᵢ's coefficients over their
//! monomials. A relation Σ qᵢ·vᵢ = 0 with rational qᵢ at the true values gives Σ qᵢ·Pᵢ = 0 there (D's value is
//! nonzero in both cases below). Then:
//! - **[`Linear::Baker`]:** every dᵢ is an integer and every nᵢ has degree at most one in the symbols of one basis:
//!   the coprime base's logarithms with π, or the algebraic logarithms under Zheng's verdict alone. 1 and the basis
//!   are linearly independent over Q̄ (Baker 1975, Thm 2.1, p. 10, as in [`crate::constant_nonzero`]'s tier 4; π
//!   enters as −i·log(−1) with an algebraic coefficient). So the linear form Σ qᵢ·Pᵢ has every coefficient zero,
//!   Σ qᵢ·Mᵢ = 0, and rank M = r gives every qᵢ = 0. Algebraic coefficients would be handled in the same way, since
//!   Thm 2.1 is over Q̄; the coefficients of Q(c) are rational.
//! - **[`Linear::Group`]:** every symbol of the vᵢ lies in a set S proved algebraically independent. A polynomial
//!   over Q in S vanishes there only if it is formally zero (so D ≠ 0 there), hence Σ qᵢ·Pᵢ = 0 formally, and again
//!   rank M = r gives every qᵢ = 0.
//!
//! The certificate holds a rank witness of M ([`RankWitness`]: r rows, r columns and the minor's inverse), so the
//! checker multiplies and solves nothing.
//!
//! **Not rational** ([`Irrational`]):
//! - **[`Irrational::Number`]:** an element of the table's number field K with a nonzero coordinate besides the
//!   first. The tensor basis is a Q-basis of K with 1 first.
//! - **[`Irrational::Ratio`]:** e = n/d ∈ Q(c) with the pair (n, d) proved Q-linearly independent by a [`Linear`]
//!   certificate. If e = q ∈ Q at the true values, then n − q·d = 0 there, a relation with coefficients (1, −q).
//!   With a Baker basis this is the ratio argument: for n = a₀ + Σ aⱼ·ℓⱼ and d = a′₀ + Σ a′ⱼ·ℓⱼ,
//!   (a₀ − q·a′₀) + Σ (aⱼ − q·a′ⱼ)·ℓⱼ = 0 forces aⱼ = q·a′ⱼ for every j by Thm 2.1, so the two coefficient vectors would
//!   be proportional, and rank 2 says they are not. So log 2/log 3 ∉ Q (Gel'fond–Schneider says more,
//!   transcendence, but irrationality is all a run needs). With a group, n − q·d is a nonzero polynomial over Q in
//!   algebraically independent numbers: for example a·s + b with s transcendental, a ≠ 0 and a, b rational.
//!   Either certificate also proves d ≠ 0 at the true values, so e is defined there.
//! - **An element of Q(c)(α)** is read as an element of Q(c) when its exact coordinates put it there (every
//!   coordinate but the first zero). Otherwise the claim is assumed.
//!
//! **Not an integer** ([`NonInteger`]): not rational, or a rational that is not an integer.
//!
//! **Checking.** The `verify_*` functions run only the named certificate's test and never a producer. Like
//! [`crate::constant_nonzero`] they read the table's symbols as given, so the table is checked separately
//! ([`ConstantTable::verify`], as [`crate::constant_conditions::Conditions::verify`] does).
//!
//! **TODO (G7):** certified numerics, and relations among logarithms of non-rational algebraic numbers, decide F1's
//! ratio (s₂/s₁ = 2) and upgrade other assumed claims.

use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;

use crate::algebraic::{Alg, AlgebraicTower};
use crate::constant_nonzero::{LogBasis, kind, parts, passes, present, transcendence};
use crate::constant_symbols::provenance::Theorem;
use crate::constant_symbols::{ConstantTable, Kind, Value};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::lecerf::{RankWitness, rank_witness, verify_rank};
use crate::rational::Rational;
use crate::symbolic_constants::SymbolicConstants;
use crate::tower::Element;
use crate::zmv::{ZPoly, ZRing};

/// The four types of obligation a run may rely on (decision 22).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Obligation {
    /// x ≠ 0 ([`crate::constant_nonzero`]).
    NonZero,
    /// x ∉ Z.
    NotInteger,
    /// x ∉ Q.
    NotRational,
    /// v₁, …, v_r linearly independent over Q.
    QLinearlyIndependent,
    /// A set of symbols algebraically independent over Q.
    AlgebraicallyIndependent,
}

/// A claim's status: proved by a certificate, or assumed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status<C> {
    /// Proved, with its certificate.
    Proved(C),
    /// Assumed.
    Assumed,
}

impl<C> Status<C> {
    /// Whether it is proved.
    pub fn proved(&self) -> bool {
        matches!(self, Status::Proved(_))
    }

    fn map<D>(self, f: impl FnOnce(C) -> D) -> Status<D> {
        match self {
            Status::Proved(c) => Status::Proved(f(c)),
            Status::Assumed => Status::Assumed,
        }
    }
}

/// Why a set of symbols is algebraically independent: one transcendence theorem for a single symbol
/// (Hermite–Lindemann, Lindemann, Gel'fond–Schneider), Lindemann–Weierstrass, or Nesterenko.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Independence {
    /// The theorem.
    pub theorem: Theorem,
}

/// Why v₁, …, v_r are Q-linearly independent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Linear {
    /// Linear forms in one Baker basis, with a coefficient matrix of rank r.
    Baker {
        /// The basis: [`LogBasis::CoprimeBase`] or [`LogBasis::Zheng`].
        basis: LogBasis,
        /// rank M = r.
        witness: RankWitness,
    },
    /// Elements of Q(S) for S proved algebraically independent, with a coefficient matrix of rank r.
    Group {
        /// S, increasing.
        symbols: Vec<usize>,
        /// S's algebraic independence.
        independence: Independence,
        /// rank M = r.
        witness: RankWitness,
    },
}

/// Why an element is not rational.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Irrational {
    /// An element of K with a nonzero coordinate besides the first.
    Number,
    /// n/d ∈ Q(c) with n and d Q-linearly independent.
    Ratio(Linear),
}

/// Why an element is not an integer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NonInteger {
    /// It is not rational.
    Irrational(Irrational),
    /// It is a rational that is not an integer.
    Fraction,
}

/// What a "not rational" or "not an integer" claim is about.
#[derive(Clone, Debug, PartialEq)]
pub enum Subject {
    /// An element of Q(c) (a rational when there is no symbol).
    Value(Value),
    /// An element of the table's number field K.
    Number(Alg<Rational>),
    /// An element of Q(c)(α), a tower over the table's constants.
    Algebraic(Alg<Element>),
}

/// A subject read exactly.
enum Reduced {
    /// K's tensor coordinates.
    Number(Vec<Rational>),
    /// n/d ∈ Q(c).
    Fraction(ZPoly, ZPoly),
    /// An element of Q(c)(α) not in Q(c) by its coordinates.
    Opaque,
}

/// The symbols present in the fractions, increasing.
fn symbols_of(k: usize, fractions: &[(ZPoly, ZPoly)]) -> Vec<usize> {
    let mut out: Vec<usize> = fractions
        .iter()
        .flat_map(|(n, d)| present(n, k).into_iter().chain(present(d, k)))
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// The rows Pᵢ = nᵢ·D/dᵢ (D the product of the distinct denominators) of the matrix of coefficients over all their
/// monomials, in the monomials' order.
fn matrix(ctx: &mut Ctx, k: usize, fractions: &[(ZPoly, ZPoly)]) -> Res<Vec<Vec<Rational>>> {
    let ring = ZRing::new(k);
    let mut distinct: Vec<&ZPoly> = Vec::new();
    for (_, d) in fractions {
        if !distinct.contains(&d) {
            distinct.push(d);
        }
    }
    let mut polys = Vec::with_capacity(fractions.len());
    let mut monomials: BTreeMap<Vec<u64>, usize> = BTreeMap::new();
    for (n, d) in fractions {
        let mut p = n.clone();
        for &u in distinct.iter().filter(|&&u| u != d) {
            p = ring.mul(ctx, &p, u)?;
        }
        for t in p.terms() {
            monomials.insert(t.powers.clone(), 0);
        }
        polys.push(p);
    }
    for (i, column) in monomials.values_mut().enumerate() {
        *column = i;
    }
    ctx.allocate((fractions.len() * monomials.len()) as u64)?;
    let mut rows = Vec::with_capacity(polys.len());
    for p in &polys {
        let mut row = vec![Rational::zero(); monomials.len()];
        for t in p.terms() {
            row[monomials[&t.powers]] = Rational::integer(t.coefficient.clone());
        }
        rows.push(row);
    }
    Ok(rows)
}

/// Fails unless every symbol lies in the Baker basis.
fn check_basis(table: &ConstantTable, symbols: &[usize], basis: LogBasis) -> Res<()> {
    match basis {
        LogBasis::CoprimeBase => {
            for &i in symbols {
                demand(
                    matches!(kind(table, i)?, Kind::Log(_) | Kind::Pi),
                    Code::VerificationFailed,
                    "linear: a symbol outside the basis (the coprime base's logarithms and pi)",
                )?;
            }
            Ok(())
        }
        LogBasis::Zheng => {
            let all = table
                .symbols()
                .iter()
                .filter(|s| matches!(s, Kind::LogAlgebraic(_)))
                .count();
            demand(
                table.roots().is_some_and(|z| z.independent(all)),
                Code::VerificationFailed,
                "linear: Zheng's verdict",
            )?;
            for &i in symbols {
                demand(
                    matches!(kind(table, i)?, Kind::LogAlgebraic(_)),
                    Code::VerificationFailed,
                    "linear: a symbol outside the basis (Zheng's roots alone)",
                )?;
            }
            Ok(())
        }
        LogBasis::ConstantTerm => fail(
            Code::VerificationFailed,
            "linear: not a basis (Baker's Thm 2.2 proves one form nonzero, not an independence)",
        ),
    }
}

/// Fails unless every fraction is a linear form in the Baker basis: an integer denominator, a numerator of degree
/// at most one, and its symbols in the basis.
fn check_forms(table: &ConstantTable, fractions: &[(ZPoly, ZPoly)], basis: LogBasis) -> Res<()> {
    let k = table.symbols().len();
    for (n, d) in fractions {
        demand(
            present(d, k).is_empty(),
            Code::VerificationFailed,
            "linear: a linear form has a rational denominator",
        )?;
        let linear = n
            .terms()
            .iter()
            .all(|t| t.powers.iter().all(|&e| e <= 1) && t.powers.iter().filter(|&&e| e == 1).count() <= 1);
        demand(linear, Code::VerificationFailed, "linear: forms of degree at most one")?;
    }
    check_basis(table, &symbols_of(k, fractions), basis)
}

/// Fails unless the certificate proves the symbols (increasing, nonempty) algebraically independent.
fn check_independence(ctx: &mut Ctx, table: &ConstantTable, symbols: &[usize], proof: &Independence) -> Res<()> {
    let k = table.symbols().len();
    demand(
        !symbols.is_empty() && symbols.windows(2).all(|w| w[0] < w[1]) && symbols.iter().all(|&i| i < k),
        Code::VerificationFailed,
        "independence: symbol indices",
    )?;
    let kinds: Vec<&Kind> = symbols.iter().map(|&i| &table.symbols()[i]).collect();
    match proof.theorem {
        Theorem::HermiteLindemann | Theorem::Lindemann | Theorem::GelfondSchneider => {
            let one = match symbols {
                [s] => transcendence(ctx, table, *s)? == Some(proof.theorem),
                _ => false,
            };
            demand(
                one,
                Code::VerificationFailed,
                "independence: one symbol, transcendental by the theorem",
            )
        }
        Theorem::LindemannWeierstrass => demand(
            kinds.iter().all(|s| matches!(s, Kind::Exp(_))),
            Code::VerificationFailed,
            "independence: a Lindemann-Weierstrass group of exponentials",
        ),
        Theorem::Nesterenko => {
            let pi = kinds.iter().filter(|s| matches!(s, Kind::Pi)).count();
            let exp_pi = kinds.iter().filter(|s| matches!(s, Kind::ExpPi(_))).count();
            demand(
                pi <= 1 && exp_pi <= 1 && pi + exp_pi == kinds.len(),
                Code::VerificationFailed,
                "independence: Nesterenko's pi with one e^(pi*sqrt(g))",
            )
        }
        _ => fail(
            Code::VerificationFailed,
            "independence: an algebraic-independence theorem",
        ),
    }
}

/// The first theorem that proves the symbols algebraically independent, else assumed.
fn independence(ctx: &mut Ctx, table: &ConstantTable, symbols: &[usize]) -> Res<Status<Independence>> {
    let mut theorems = Vec::with_capacity(3);
    if let [s] = symbols
        && let Some(t) = transcendence(ctx, table, *s)?
    {
        theorems.push(t);
    }
    theorems.extend([Theorem::LindemannWeierstrass, Theorem::Nesterenko]);
    for theorem in theorems {
        let proof = Independence { theorem };
        if passes(check_independence(ctx, table, symbols, &proof))? {
            return Ok(Status::Proved(proof));
        }
    }
    Ok(Status::Assumed)
}

/// Checks a Q-linear independence certificate for the fractions.
fn check_linear(ctx: &mut Ctx, table: &ConstantTable, fractions: &[(ZPoly, ZPoly)], c: &Linear) -> Res<()> {
    let k = table.symbols().len();
    let m = matrix(ctx, k, fractions)?;
    match c {
        Linear::Baker { basis, witness } => {
            check_forms(table, fractions, *basis)?;
            verify_rank(ctx, &m, fractions.len(), witness)
        }
        Linear::Group {
            symbols,
            independence,
            witness,
        } => {
            demand(
                symbols_of(k, fractions).iter().all(|i| symbols.contains(i)),
                Code::VerificationFailed,
                "linear: a symbol outside the group",
            )?;
            check_independence(ctx, table, symbols, independence)?;
            verify_rank(ctx, &m, fractions.len(), witness)
        }
    }
}

/// The tiers for formally independent fractions (refused when formally dependent).
fn linear(ctx: &mut Ctx, table: &ConstantTable, fractions: &[(ZPoly, ZPoly)]) -> Res<Status<Linear>> {
    let k = table.symbols().len();
    let m = matrix(ctx, k, fractions)?;
    let witness = rank_witness(ctx, &m)?;
    demand(
        witness.rows.len() == fractions.len(),
        Code::InvalidInput,
        "the values are formally dependent over Q, so they are dependent at the true values",
    )?;
    for basis in [LogBasis::CoprimeBase, LogBasis::Zheng] {
        if passes(check_forms(table, fractions, basis))? {
            return Ok(Status::Proved(Linear::Baker { basis, witness }));
        }
    }
    let symbols = symbols_of(k, fractions);
    if symbols.is_empty() {
        return Ok(Status::Assumed);
    }
    Ok(independence(ctx, table, &symbols)?.map(|independence| Linear::Group {
        symbols,
        independence,
        witness,
    }))
}

/// The values' numerators and denominators in Z[c].
fn fractions(ctx: &mut Ctx, table: &ConstantTable, values: &[Value]) -> Res<Vec<(ZPoly, ZPoly)>> {
    values.iter().map(|v| parts(ctx, table, v)).collect()
}

/// The claim "v₁, …, v_r are Q-linearly independent" for values of the table's field. A producer; refuses an empty
/// list and formally dependent values.
pub fn certify_independent(ctx: &mut Ctx, table: &ConstantTable, values: &[Value]) -> Res<Status<Linear>> {
    ctx.producer("constant_obligations")?;
    demand(!values.is_empty(), Code::InvalidInput, "at least one value")?;
    let f = fractions(ctx, table, values)?;
    linear(ctx, table, &f)
}

/// Checks a Q-linear independence claim without producers.
pub fn verify_independent(ctx: &mut Ctx, table: &ConstantTable, values: &[Value], claim: &Status<Linear>) -> Res<()> {
    demand(!values.is_empty(), Code::VerificationFailed, "at least one value")?;
    let f = fractions(ctx, table, values)?;
    match claim {
        Status::Proved(c) => check_linear(ctx, table, &f, c),
        Status::Assumed => Ok(()),
    }
}

/// Fails unless the symbols are increasing, nonempty and within the table.
fn symbol_set(table: &ConstantTable, symbols: &[usize], code: Code) -> Res<()> {
    demand(
        !symbols.is_empty()
            && symbols.windows(2).all(|w| w[0] < w[1])
            && symbols.iter().all(|&i| i < table.symbols().len()),
        code,
        "independence: symbols increasing, nonempty, within the table",
    )
}

/// The claim "these symbols are algebraically independent". A producer.
pub fn certify_algebraically_independent(
    ctx: &mut Ctx,
    table: &ConstantTable,
    symbols: &[usize],
) -> Res<Status<Independence>> {
    ctx.producer("constant_obligations")?;
    symbol_set(table, symbols, Code::InvalidInput)?;
    independence(ctx, table, symbols)
}

/// Checks an algebraic independence claim without producers.
pub fn verify_algebraically_independent(
    ctx: &mut Ctx,
    table: &ConstantTable,
    symbols: &[usize],
    claim: &Status<Independence>,
) -> Res<()> {
    symbol_set(table, symbols, Code::VerificationFailed)?;
    match claim {
        Status::Proved(proof) => check_independence(ctx, table, symbols, proof),
        Status::Assumed => Ok(()),
    }
}

/// The subject read exactly (`tower` for an element of Q(c)(α)).
fn reduce(
    ctx: &mut Ctx,
    table: &ConstantTable,
    tower: Option<&AlgebraicTower<SymbolicConstants>>,
    subject: &Subject,
) -> Res<Reduced> {
    match subject {
        Subject::Value(v) => {
            let (n, d) = parts(ctx, table, v)?;
            Ok(Reduced::Fraction(n, d))
        }
        Subject::Number(b) => Ok(Reduced::Number(table.coordinates_of(ctx, b)?)),
        Subject::Algebraic(x) => {
            let Some(t) = tower else {
                return fail(Code::DomainMismatch, "an element of Q(c)(alpha) needs its field");
            };
            demand(
                t.base().symbols() == table.symbols().len(),
                Code::DomainMismatch,
                "the tower over the table's constants",
            )?;
            let field = t.top();
            field.check(x)?;
            let c = field.coordinates(ctx, x)?;
            if c[1..].iter().all(|e| e.num.is_zero()) {
                t.base().check(ctx, &c[0])?;
                Ok(Reduced::Fraction(c[0].num.clone(), c[0].den.clone()))
            } else {
                Ok(Reduced::Opaque)
            }
        }
    }
}

/// The rational a reduced subject formally is, if it is one.
fn rational_of(ctx: &mut Ctx, k: usize, r: &Reduced) -> Res<Option<Rational>> {
    match r {
        Reduced::Number(c) => Ok(c[1..].iter().all(Rational::is_zero).then(|| c[0].clone())),
        Reduced::Fraction(n, d) if present(n, k).is_empty() && present(d, k).is_empty() => {
            Rational::new(ctx, &n.leading(), &d.leading()).map(Some)
        }
        _ => Ok(None),
    }
}

/// The rational the subject formally is, if it is one: then it is that rational at the true values, and a run
/// branches on it exactly with no obligation. Not a producer.
pub fn formal_rational(
    ctx: &mut Ctx,
    table: &ConstantTable,
    tower: Option<&AlgebraicTower<SymbolicConstants>>,
    subject: &Subject,
) -> Res<Option<Rational>> {
    let r = reduce(ctx, table, tower, subject)?;
    rational_of(ctx, table.symbols().len(), &r)
}

/// n and d as the pair of polynomials whose independence proves n/d ∉ Q.
fn pair(k: usize, n: &ZPoly, d: &ZPoly) -> [(ZPoly, ZPoly); 2] {
    let one = ZRing::new(k).one();
    [(n.clone(), one.clone()), (d.clone(), one)]
}

/// The tiers for a subject that is not formally rational.
fn irrational(ctx: &mut Ctx, table: &ConstantTable, r: &Reduced) -> Res<Status<Irrational>> {
    match r {
        Reduced::Number(_) => Ok(Status::Proved(Irrational::Number)),
        Reduced::Fraction(n, d) => {
            let pair = pair(table.symbols().len(), n, d);
            Ok(linear(ctx, table, &pair)?.map(Irrational::Ratio))
        }
        Reduced::Opaque => Ok(Status::Assumed),
    }
}

/// Checks a "not rational" certificate for a reduced subject.
fn check_irrational(ctx: &mut Ctx, table: &ConstantTable, r: &Reduced, c: &Irrational) -> Res<()> {
    match (c, r) {
        (Irrational::Number, Reduced::Number(v)) => demand(
            v[1..].iter().any(|x| !x.is_zero()),
            Code::VerificationFailed,
            "irrational: a non-rational number of K",
        ),
        (Irrational::Number, _) => fail(Code::VerificationFailed, "irrational: a non-rational number of K"),
        (Irrational::Ratio(l), Reduced::Fraction(n, d)) => {
            let pair = pair(table.symbols().len(), n, d);
            check_linear(ctx, table, &pair, l)
        }
        (Irrational::Ratio(_), _) => fail(Code::VerificationFailed, "irrational: a ratio in Q(c)"),
    }
}

/// The claim "the subject is not rational" (`tower` for an element of Q(c)(α)). A producer; refuses a formal
/// rational.
pub fn certify_not_rational(
    ctx: &mut Ctx,
    table: &ConstantTable,
    tower: Option<&AlgebraicTower<SymbolicConstants>>,
    subject: &Subject,
) -> Res<Status<Irrational>> {
    ctx.producer("constant_obligations")?;
    let r = reduce(ctx, table, tower, subject)?;
    demand(
        rational_of(ctx, table.symbols().len(), &r)?.is_none(),
        Code::InvalidInput,
        "a formal rational is that rational at the true values: the claim is false",
    )?;
    irrational(ctx, table, &r)
}

/// Checks a "not rational" claim without producers.
pub fn verify_not_rational(
    ctx: &mut Ctx,
    table: &ConstantTable,
    tower: Option<&AlgebraicTower<SymbolicConstants>>,
    subject: &Subject,
    claim: &Status<Irrational>,
) -> Res<()> {
    let r = reduce(ctx, table, tower, subject)?;
    match claim {
        Status::Proved(c) => check_irrational(ctx, table, &r, c),
        Status::Assumed => Ok(()),
    }
}

/// The claim "the subject is not an integer" (`tower` for an element of Q(c)(α)). A producer; refuses a formal
/// integer.
pub fn certify_not_integer(
    ctx: &mut Ctx,
    table: &ConstantTable,
    tower: Option<&AlgebraicTower<SymbolicConstants>>,
    subject: &Subject,
) -> Res<Status<NonInteger>> {
    ctx.producer("constant_obligations")?;
    let r = reduce(ctx, table, tower, subject)?;
    match rational_of(ctx, table.symbols().len(), &r)? {
        Some(q) => {
            demand(
                !q.is_integer(),
                Code::InvalidInput,
                "a formal integer is that integer at the true values: the claim is false",
            )?;
            Ok(Status::Proved(NonInteger::Fraction))
        }
        None => Ok(irrational(ctx, table, &r)?.map(NonInteger::Irrational)),
    }
}

/// Checks a "not an integer" claim without producers.
pub fn verify_not_integer(
    ctx: &mut Ctx,
    table: &ConstantTable,
    tower: Option<&AlgebraicTower<SymbolicConstants>>,
    subject: &Subject,
    claim: &Status<NonInteger>,
) -> Res<()> {
    let r = reduce(ctx, table, tower, subject)?;
    match claim {
        Status::Proved(NonInteger::Fraction) => {
            let q = rational_of(ctx, table.symbols().len(), &r)?;
            demand(
                q.is_some_and(|q| !q.is_integer()),
                Code::VerificationFailed,
                "integer: a rational that is not an integer",
            )
        }
        Status::Proved(NonInteger::Irrational(c)) => check_irrational(ctx, table, &r, c),
        Status::Assumed => Ok(()),
    }
}

#[cfg(test)]
mod tests;
