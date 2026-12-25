// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! 9A G1: nonzero claims through a resultant over Q(c): elements of an algebraic constant field Q(c)(α), and the
//! leading coefficient and discriminant of a polynomial over Q(c) (decision 13).
//!
//! **An element of Q(c)(α)** (an [`AlgebraicTower`] over [`SymbolicConstants`] of height one, α a root of the monic
//! m ∈ Q(c)[t]) is x = p(α) with deg p < deg m. Its norm N(x) = res_t(m, p) = Π p(αⱼ) over the roots of m. The
//! resultant commutes with specialization at the true values wherever p's coefficients are defined (m is monic, so
//! no degree drops), so at the true values it is the product of x over every conjugate of α, the true α among them:
//! N(x) ≠ 0 there proves x ≠ 0. The claim ([`Through`]) is the resultant with its proof ([`crate::nf_resultant`]'s
//! remainder sequence, checked exactly), N(x) certified nonzero, and each coefficient of p certified defined (its
//! denominator nonzero, since poles could cancel in N(x)).
//!
//! **A polynomial R over Q(c)** behind a formal root sum, or an algebraic constant's minimal polynomial: its leading
//! coefficient is an element of Q(c) ([`crate::constant_nonzero::certify`]), and its discriminant is ±res(R, R′)/lc(R),
//! so with the leading coefficient nonzero it is nonzero exactly when res(R, R′) is. Then at the true values R keeps
//! its degree and stays square-free: the root sum keeps its distinct roots.
//!
//! **TODO (G2, G3):** towers of two or more algebraic constants (the norm level by level, or over a primitive
//! element), and root sums whose polynomial has coefficients in Q(c)(α) (the discriminant's norm). The tower's own
//! irreducibility certificate is checked with the tower, not here.

use alloc::vec::Vec;

use crate::algebraic::{Alg, AlgebraicTower};
use crate::constant_nonzero::{Nonzero, Verdict, certify, certify_polynomial, verify, verify_polynomial};
use crate::constant_symbols::{ConstantTable, Value};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::nf_proof::Resultant;
use crate::nf_resultant::{direct_resultant, schoolbook, verify_resultant};
use crate::poly::{Poly, PolyRing};
use crate::symbolic_constants::SymbolicConstants;
use crate::tower::Element;

/// A nonzero claim through a resultant over Q(c).
#[derive(Clone, Debug, PartialEq)]
pub struct Through {
    /// The resultant (N(x) = res(m, p), or res(R, R′)) with its proof.
    pub resultant: Resultant<Element>,
    /// Its value certified nonzero.
    pub value: Nonzero,
    /// The polynomial's coefficients (p, or R) certified defined: each denominator's verdict, lowest degree first.
    pub defined: Vec<Verdict>,
}

impl Through {
    /// Whether every part is proved.
    pub fn proved(&self) -> bool {
        self.value.proved() && self.defined.iter().all(Verdict::proved)
    }
}

/// Polynomials over the table's Q(c).
fn ring(table: &ConstantTable) -> Res<PolyRing<SymbolicConstants>> {
    PolyRing::new(SymbolicConstants::new(table.symbols().len())?, "t")
}

/// A polynomial over height zero of a tower over Q(c) as a polynomial over Q(c).
fn over_constants(ctx: &mut Ctx, r: &PolyRing<SymbolicConstants>, p: &Poly<Alg<Element>>) -> Res<Poly<Element>> {
    let mut cs = Vec::with_capacity(p.coefficients().len());
    for c in p.coefficients() {
        match c {
            Alg::Base(v) => {
                r.base.check(ctx, v)?;
                cs.push(v.clone());
            }
            Alg::Ext(_) => return fail(Code::DomainMismatch, "a coefficient of Q(c)"),
        }
    }
    r.make(ctx, cs)
}

/// m and x's representative p over Q(c), for a tower of height one over the table's constants.
fn norm_inputs(
    ctx: &mut Ctx,
    table: &ConstantTable,
    tower: &AlgebraicTower<SymbolicConstants>,
    x: &Alg<Element>,
) -> Res<(PolyRing<SymbolicConstants>, Poly<Element>, Poly<Element>)> {
    demand(
        tower.height() == 1,
        Code::Unsupported,
        "a nonzero claim over two or more algebraic constants waits for G2",
    )?;
    demand(
        tower.base().symbols() == table.symbols().len(),
        Code::DomainMismatch,
        "the tower over the table's constants",
    )?;
    let r = ring(table)?;
    let field = tower.top();
    field.check(x)?;
    let m = over_constants(ctx, &r, field.modulus()?)?;
    let p = over_constants(ctx, &r, field.representative(x)?)?;
    Ok((r, m, p))
}

/// The resultant's value certified, and the polynomial's coefficients certified defined.
fn through(ctx: &mut Ctx, table: &ConstantTable, resultant: Resultant<Element>, p: &Poly<Element>) -> Res<Through> {
    let value = certify(ctx, table, &Value::Symbolic(resultant.resultant.clone()))?;
    let mut defined = Vec::with_capacity(p.coefficients().len());
    for c in p.coefficients() {
        defined.push(certify_polynomial(ctx, table, &c.den)?);
    }
    Ok(Through {
        resultant,
        value,
        defined,
    })
}

/// Checks the value's claim and the coefficients' verdicts (the resultant's proof is checked by the caller).
fn verify_through(ctx: &mut Ctx, table: &ConstantTable, claim: &Through, p: &Poly<Element>) -> Res<()> {
    verify(
        ctx,
        table,
        &Value::Symbolic(claim.resultant.resultant.clone()),
        &claim.value,
    )?;
    demand(
        claim.defined.len() == p.coefficients().len(),
        Code::VerificationFailed,
        "a definedness verdict per coefficient",
    )?;
    for (c, v) in p.coefficients().iter().zip(&claim.defined) {
        verify_polynomial(ctx, table, &c.den, v)?;
    }
    Ok(())
}

/// The claim "x ≠ 0" for x in Q(c)(α) (height one), through its norm. A producer; refuses a formal zero.
pub fn certify_algebraic(
    ctx: &mut Ctx,
    table: &ConstantTable,
    tower: &AlgebraicTower<SymbolicConstants>,
    x: &Alg<Element>,
) -> Res<Through> {
    ctx.producer("constant_nonzero_algebraic")?;
    let (r, m, p) = norm_inputs(ctx, table, tower, x)?;
    demand(
        !p.is_zero(),
        Code::InvalidInput,
        "a formal zero is zero at the true values",
    )?;
    let resultant = direct_resultant(ctx, &r, &m, &p)?;
    through(ctx, table, resultant, &p)
}

/// Checks the claim "x ≠ 0" for x in Q(c)(α) without producers: the norm's inputs rebuilt from the tower and x, its
/// remainder-sequence proof, and the value's and coefficients' certificates.
pub fn verify_algebraic(
    ctx: &mut Ctx,
    table: &ConstantTable,
    tower: &AlgebraicTower<SymbolicConstants>,
    x: &Alg<Element>,
    claim: &Through,
) -> Res<()> {
    let (r, m, p) = norm_inputs(ctx, table, tower, x)?;
    verify_resultant(ctx, &r, &m, &p, &claim.resultant, &mut schoolbook(&r))?;
    verify_through(ctx, table, claim, &p)
}

/// R and R′ over the table's Q(c), R of degree at least one.
fn discriminant_inputs(
    ctx: &mut Ctx,
    table: &ConstantTable,
    polynomial: &Poly<Element>,
) -> Res<(PolyRing<SymbolicConstants>, Poly<Element>, Poly<Element>)> {
    let r = ring(table)?;
    let p = r.make(ctx, polynomial.coefficients().to_vec())?;
    for c in p.coefficients() {
        r.base.check(ctx, c)?;
    }
    demand(
        p == *polynomial && p.degree() >= 1,
        Code::InvalidInput,
        "a canonical polynomial of degree one or more over Q(c)",
    )?;
    let d = r.derivative(ctx, &p)?;
    Ok((r, p, d))
}

/// The claim "disc R ≠ 0" for R over Q(c), through res(R, R′) (with R's leading coefficient claimed separately). A
/// producer.
pub fn certify_discriminant(ctx: &mut Ctx, table: &ConstantTable, polynomial: &Poly<Element>) -> Res<Through> {
    ctx.producer("constant_nonzero_discriminant")?;
    let (r, p, d) = discriminant_inputs(ctx, table, polynomial)?;
    let resultant = direct_resultant(ctx, &r, &p, &d)?;
    through(ctx, table, resultant, &p)
}

/// Checks the claim "disc R ≠ 0" without producers.
pub fn verify_discriminant(
    ctx: &mut Ctx,
    table: &ConstantTable,
    polynomial: &Poly<Element>,
    claim: &Through,
) -> Res<()> {
    let (r, p, d) = discriminant_inputs(ctx, table, polynomial)?;
    verify_resultant(ctx, &r, &p, &d, &claim.resultant, &mut schoolbook(&r))?;
    verify_through(ctx, table, claim, &p)
}

/// The defining relation of a height-one tower's constant α as given (its leading coefficient the relation's), as a
/// polynomial over Q(c): the polynomial whose leading coefficient and discriminant decision 13 claims nonzero.
pub fn minimal_polynomial(
    ctx: &mut Ctx,
    table: &ConstantTable,
    tower: &AlgebraicTower<SymbolicConstants>,
) -> Res<Poly<Element>> {
    demand(
        tower.height() == 1,
        Code::Unsupported,
        "a nonzero claim over two or more algebraic constants waits for G2",
    )?;
    let r = ring(table)?;
    over_constants(ctx, &r, &tower.level(1)?.relation)
}
