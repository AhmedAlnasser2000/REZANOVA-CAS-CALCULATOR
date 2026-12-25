// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L13 (9A G1): the symbol table of the symbolic constants: what each constant cᵢ of Q(c₁, …, c_k)
//! ([`SymbolicConstants`]) stands for, which requested constants it came from, which theorem proves its independence
//! ([`provenance`]), and the exact relations that put every requested constant in normal form.
//!
//! **Requests and symbols.** The builder asks for constants ([`Constant`]): e^α with α algebraic (rational, or in the
//! table's one number field K, given as an [`AlgebraicTower`] over Q), e^{π√d}, log q with q a positive rational,
//! log β with β a non-rational element of K, and π typed by the user (decision 16). Each request keeps its source
//! expression. The symbols ([`Kind`]) are the generators of the field, chosen so that the exact relations among the
//! requests become identities:
//! - **exponentials:** the Hermite basis ([`crate::integer_hnf`]) of the Z-module the exponents generate, in K's
//!   tensor basis over Q (1 first, so a rational exponent is its first coordinate), scaled to integers by the common
//!   denominator. Each e^{αᵢ} is a Laurent monomial in the e^{βⱼ}: e⁶ = (e³)², e^{3/2} = (e^{1/2})³, and with e,
//!   e^{√2+1} = e^{√2}·e. The βⱼ are echelon, hence linearly independent over Q, so the e^{βⱼ} are algebraically
//!   independent (Lindemann–Weierstrass). The basis is canonical (Hermite form), whatever the requests' order.
//! - **e^{π√d}:** classes of d with d·d′ a perfect square (√d/√d′ ∈ Q); a class's symbol is e^{π√g} with g the gcd
//!   of its d, and e^{π√d} = (e^{π√g})^s with d = s²·g (if d = s²·d₀ with d₀ square-free, g = gcd(s)²·d₀). No integer
//!   factoring.
//! - **logarithms of positive rationals:** the natural coprime base B of all numerators and denominators
//!   ([`crate::coprime_base`]); log(n/d) = Σ eⱼ·log bⱼ with unique integer eⱼ (log 4 = 2·log 2,
//!   log(12/9) = 2·log 2 − log 3). log 1 = 0 and e⁰ = 1 make no symbol.
//! - **logarithms of non-rational algebraic numbers:** one symbol per distinct β. Their relations wait for G7, except
//!   Zheng's exact branch ([`crate::root_relations`]) when they are roots of one polynomial.
//! - **π:** one symbol.
//!
//! A logarithm needs a positive argument (decision 17): a negative one is refused ([`NEGATIVE_LOGARITHM`]), and so is
//! one whose sign is not decided exactly ([`UNSIGNED_LOGARITHM`]). The sign is exact for a rational and for a number
//! of a real quadratic K positive in both real embeddings ([`signs`]: the table fixes no embedding, so both must
//! agree); every other algebraic argument waits for G7's certified numerics.
//!
//! **No symbol.** When every request is trivial (log 1, e⁰), the values are rationals: [`ConstantTable::constants`]
//! is then [`Constants::Rational`] and every [`ConstantTable::value`] a [`Value::Rational`].
//!
//! **Refinement.** Adding a request recomputes every group from all requests. A symbol whose kind is unchanged keeps
//! its place in the order; vanished symbols leave, new ones follow in group order. When the symbols change, the add
//! returns a [`Substitution`]: each old symbol as a Laurent monomial (exponentials) or an integer linear form
//! (logarithms) in the new ones, e = (e^{1/2})², log 6 = log 2 + log 3. Applied to elements it is the ring
//! homomorphism Q(c_old) → Q(c_new) that re-expresses them; [`verify_substitution`] checks it on the symbols.
//!
//! **Certificates.** The table's state is its own certificate, and [`ConstantTable::verify`] checks it with no
//! producer: each exponential request multiplied back from its monomial and each exponential symbol from its integer
//! combination of the requests (so the symbols generate exactly the requests' module), the Hermite form of the
//! symbols, each e^{π√d} by d = s²·g with distinct classes, the coprime base's pairwise gcds and each logarithm's
//! exponents multiplied back, the algebraic logarithms' symbols, and Zheng's certificate with g(βᵢ) = 0 for each.

pub mod provenance;
pub mod signs;
pub mod substitution;

use alloc::string::String;
use alloc::vec::Vec;

use rezanova_bigint::{BigInt, cost};

use crate::alg_diff_residue::characteristic;
use crate::algebraic::{Alg, AlgebraicTower};
use crate::coprime_base::{exponents, refine, verify_base, verify_exponents};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::integer::{iexact, igcd, imul};
use crate::integer_hnf::{check_form, combination, hnf};
use crate::lattice::Matrix;
use crate::mv_factor::factor_rational_evidence;
use crate::poly::{Poly, PolyRing};
use crate::rational::Rational;
use crate::root_relations::{ZhengCertificate, verify_zheng, zheng_generic};
use crate::symbolic_constants::SymbolicConstants;
use crate::tower::Element;
pub use substitution::{Substitution, form_value, verify_substitution};

/// Decision 17's refusal.
pub const NEGATIVE_LOGARITHM: &str = "decision 17: a logarithm of a negative constant is refused in 9A's real setting; \
     log(-q*x) = log q + log(-x) holds only on a stated region (x < 0, the region rule), and i*pi waits for the \
     complex domain";

/// Decision 17's refusal of an argument whose sign is not decided exactly.
pub const UNSIGNED_LOGARITHM: &str = "decision 17: log needs an argument proved positive, and the sign of this \
     algebraic number is not decided exactly (only rationals, and numbers of a real quadratic field positive in both \
     its real embeddings, are); the sign needs certified numerics, which arrive in G7";

/// The field of the requests' values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Constants {
    /// Q: every request is trivial (log 1, e⁰), so there is no symbol.
    Rational,
    /// Q(c₁, …, c_k), k ≥ 1.
    Symbolic(SymbolicConstants),
}

impl Constants {
    /// Q(c₁, …, c_k); fails when the field is Q.
    pub fn symbolic(&self) -> Res<&SymbolicConstants> {
        match self {
            Constants::Symbolic(f) => Ok(f),
            Constants::Rational => fail(Code::DomainMismatch, "no symbolic constant: the values are rational"),
        }
    }
}

/// A request's value, or any value of the table's field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// A rational (the value of every request when there is no symbol).
    Rational(Rational),
    /// An element of Q(c₁, …, c_k).
    Symbolic(Element),
}

impl Value {
    /// The element of Q(c₁, …, c_k); fails for a rational.
    pub fn symbolic(&self) -> Res<&Element> {
        match self {
            Value::Symbolic(e) => Ok(e),
            Value::Rational(_) => fail(Code::DomainMismatch, "a rational value where Q(c) was expected"),
        }
    }

    /// The value as an element of `field` (a rational embedded).
    pub fn in_field(&self, ctx: &mut Ctx, field: &SymbolicConstants) -> Res<Element> {
        match self {
            Value::Symbolic(e) => {
                field.check(ctx, e)?;
                Ok(e.clone())
            }
            Value::Rational(q) => field.rational(ctx, q),
        }
    }
}

/// A constant the builder asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Constant {
    /// e^α, α an element of the table's number field K (a rational through [`ConstantTable::rational_value`]).
    Exp(Alg<Rational>),
    /// e^{π√d}, d a positive integer.
    ExpPi(BigInt),
    /// log q, q a positive rational.
    Log(Rational),
    /// log β, β an element of K proved positive ([`UNSIGNED_LOGARITHM`]; a rational β is read as [`Constant::Log`]).
    LogAlgebraic(Alg<Rational>),
    /// π typed by the user (decision 16).
    Pi,
}

/// A request: the constant and the expression it came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    /// The constant.
    pub constant: Constant,
    /// Its source expression, as the builder printed it.
    pub source: String,
}

/// What a symbol stands for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    /// e^β, β by its coordinates over Q in K's tensor basis (the rational part first).
    Exp(Vec<Rational>),
    /// e^{π√g}, g a positive integer.
    ExpPi(BigInt),
    /// log b, b > 1 an element of the coprime base.
    Log(BigInt),
    /// log β, β a non-rational element of K, positive in every real embedding.
    LogAlgebraic(Alg<Rational>),
    /// π.
    Pi,
}

impl Kind {
    fn exponential(&self) -> bool {
        matches!(self, Kind::Exp(_) | Kind::ExpPi(_))
    }
}

/// A request, or an old symbol, in the symbols: (symbol index, integer) pairs, indices increasing, no zero entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NormalForm {
    /// The Laurent monomial Π cⱼ^{eⱼ} (exponentials; empty is 1).
    Monomial(Vec<(usize, BigInt)>),
    /// The linear form Σ eⱼ·cⱼ (logarithms and π; empty is 0).
    Linear(Vec<(usize, BigInt)>),
}

impl NormalForm {
    /// The entries.
    pub fn entries(&self) -> &[(usize, BigInt)] {
        match self {
            NormalForm::Monomial(e) | NormalForm::Linear(e) => e,
        }
    }

    fn uses(&self, symbol: usize) -> bool {
        self.entries().iter().any(|(j, _)| *j == symbol)
    }
}

/// Entries sorted by index, zeros dropped.
fn tidy(mut e: Vec<(usize, BigInt)>) -> Vec<(usize, BigInt)> {
    e.retain(|(_, v)| !v.is_zero());
    e.sort_by_key(|(j, _)| *j);
    e
}

/// What an add returns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Added {
    /// The request's index.
    pub request: usize,
    /// When the symbols changed and there were symbols before: the old symbols in the new ones.
    pub substitution: Option<Substitution>,
}

/// The symbol table, growable within one build.
#[derive(Clone, Debug)]
pub struct ConstantTable {
    field: AlgebraicTower<RationalField>,
    requests: Vec<Request>,
    symbols: Vec<Kind>,
    forms: Vec<NormalForm>,
    /// Aligned with the symbols: an exponential symbol's integer combination of the exponential requests'
    /// exponents (in request order); empty for the other kinds.
    generation: Matrix,
    /// Zheng's certificate when the algebraic logarithms' symbols are proved multiplicatively independent.
    roots: Option<ZhengCertificate>,
}

/// The groups recomputed from the requests, before ordering: symbols with local forms.
struct Fresh {
    symbols: Vec<Kind>,
    forms: Vec<NormalForm>,
    generation: Matrix,
}

/// The least common multiple of the denominators.
fn common_denominator(ctx: &mut Ctx, values: &[&[Rational]]) -> Res<BigInt> {
    let mut d = BigInt::ONE;
    for v in values.iter().flat_map(|v| v.iter()) {
        let g = igcd(ctx, &d, v.denominator())?;
        let q = iexact(ctx, v.denominator(), &g)?;
        d = imul(ctx, &d, &q)?;
    }
    Ok(d)
}

/// The integer row d·v.
fn scaled(ctx: &mut Ctx, d: &BigInt, v: &[Rational]) -> Res<Vec<BigInt>> {
    let mut out = Vec::with_capacity(v.len());
    for x in v {
        let t = imul(ctx, d, x.numerator())?;
        out.push(iexact(ctx, &t, x.denominator())?);
    }
    Ok(out)
}

/// √n when n ≥ 0 is a perfect square.
fn square_root(ctx: &mut Ctx, n: &BigInt) -> Res<Option<BigInt>> {
    ctx.charge(cost::nth_root(n, 2))?;
    let Some(s) = n.isqrt() else {
        return Ok(None);
    };
    let back = imul(ctx, &s, &s)?;
    Ok((back == *n).then_some(s))
}

impl ConstantTable {
    /// An empty table whose algebraic exponents and arguments lie in `field` (any height; height 0 is Q).
    pub fn new(field: AlgebraicTower<RationalField>) -> ConstantTable {
        ConstantTable {
            field,
            requests: Vec::new(),
            symbols: Vec::new(),
            forms: Vec::new(),
            generation: Vec::new(),
            roots: None,
        }
    }

    /// An empty table over Q (rational exponents and arguments only).
    pub fn rational() -> ConstantTable {
        ConstantTable::new(AlgebraicTower::new(RationalField))
    }

    /// K, the field of the algebraic exponents and arguments.
    pub fn exponent_field(&self) -> &AlgebraicTower<RationalField> {
        &self.field
    }

    /// q as an element of K (for [`Constant::Exp`]).
    pub fn rational_value(&self, ctx: &mut Ctx, q: &Rational) -> Res<Alg<Rational>> {
        self.field.top().rational(ctx, q)
    }

    /// The requests, in order.
    pub fn requests(&self) -> &[Request] {
        &self.requests
    }

    /// The symbols: symbol i is c_{i+1}, at coordinate k − 1 − i of [`SymbolicConstants`].
    pub fn symbols(&self) -> &[Kind] {
        &self.symbols
    }

    /// Request i's normal form.
    pub fn form(&self, request: usize) -> Res<&NormalForm> {
        self.forms.get(request).ok_or_else(|| crate::execution::Error {
            code: Code::DomainMismatch,
            reason: String::from("constant request index"),
        })
    }

    /// The requests whose normal forms use the symbol: where it came from.
    pub fn sources(&self, symbol: usize) -> Vec<usize> {
        (0..self.forms.len()).filter(|&i| self.forms[i].uses(symbol)).collect()
    }

    /// Zheng's certificate for the algebraic logarithms, when it proves them independent.
    pub fn roots(&self) -> Option<&ZhengCertificate> {
        self.roots.as_ref()
    }

    /// The field of the values: Q(c₁, …, c_k) of the current symbols, or Q when there is none.
    pub fn constants(&self) -> Constants {
        match SymbolicConstants::new(self.symbols.len()) {
            Ok(f) => Constants::Symbolic(f),
            Err(_) => Constants::Rational,
        }
    }

    /// Request i's value in [`ConstantTable::constants`]: with no symbol, 1 for a trivial exponential (e⁰) and 0 for
    /// a trivial logarithm (log 1).
    pub fn value(&self, ctx: &mut Ctx, request: usize) -> Res<Value> {
        let form = self.form(request)?;
        match self.constants() {
            Constants::Symbolic(field) => form_value(ctx, &field, form).map(Value::Symbolic),
            Constants::Rational => {
                demand(
                    form.entries().is_empty(),
                    Code::VerificationFailed,
                    "no symbol, empty forms",
                )?;
                Ok(Value::Rational(match form {
                    NormalForm::Monomial(_) => Rational::one(),
                    NormalForm::Linear(_) => Rational::zero(),
                }))
            }
        }
    }

    /// The signs in every real embedding of K of the element with these tensor coordinates, when decided exactly
    /// ([`signs::real_signs`]); `None` otherwise.
    pub fn real_signs(&self, ctx: &mut Ctx, coordinates: &[Rational]) -> Res<Option<Vec<i8>>> {
        signs::real_signs(ctx, &self.field, coordinates)
    }

    /// The tensor coordinates of an element of K over Q.
    pub fn coordinates_of(&self, ctx: &mut Ctx, a: &Alg<Rational>) -> Res<Vec<Rational>> {
        self.coordinates(ctx, a)
    }

    fn coordinates(&self, ctx: &mut Ctx, a: &Alg<Rational>) -> Res<Vec<Rational>> {
        let top = self.field.top();
        top.check(a)?;
        top.coordinates(ctx, a)
    }

    /// The rational value of an element of K, if it is one.
    fn as_rational(&self, ctx: &mut Ctx, a: &Alg<Rational>) -> Res<Option<Rational>> {
        let c = self.coordinates(ctx, a)?;
        Ok(c[1..].iter().all(Rational::is_zero).then(|| c[0].clone()))
    }

    /// The constant in canonical shape, refused where decision 17 or the domains refuse it.
    fn admit(&self, ctx: &mut Ctx, constant: Constant) -> Res<Constant> {
        match constant {
            Constant::Exp(a) => {
                self.field.top().check(&a)?;
                Ok(Constant::Exp(a))
            }
            Constant::ExpPi(d) => {
                demand(
                    d.is_positive(),
                    Code::InvalidInput,
                    "e^(pi*sqrt(d)) needs an integer d > 0",
                )?;
                Ok(Constant::ExpPi(d))
            }
            Constant::Log(q) => {
                demand(!q.is_zero(), Code::InvalidInput, "log 0 is undefined")?;
                demand(q.numerator().is_positive(), Code::Unsupported, NEGATIVE_LOGARITHM)?;
                Ok(Constant::Log(q))
            }
            Constant::LogAlgebraic(b) => match self.as_rational(ctx, &b)? {
                Some(q) => self.admit(ctx, Constant::Log(q)),
                None => {
                    let v = self.coordinates(ctx, &b)?;
                    let s = self.real_signs(ctx, &v)?;
                    if signs::all(&s, 1) {
                        Ok(Constant::LogAlgebraic(b))
                    } else if signs::all(&s, -1) {
                        fail(Code::Unsupported, NEGATIVE_LOGARITHM)
                    } else {
                        fail(Code::Unsupported, UNSIGNED_LOGARITHM)
                    }
                }
            },
            Constant::Pi => Ok(Constant::Pi),
        }
    }

    /// Adds a request with its source expression, refining the symbols when its relations demand it.
    pub fn add(&mut self, ctx: &mut Ctx, constant: Constant, source: &str) -> Res<Added> {
        let constant = self.admit(ctx, constant)?;
        let mut next = self.clone();
        next.requests.push(Request {
            constant,
            source: String::from(source),
        });
        let substitution = next.rebuild(ctx)?;
        *self = next;
        Ok(Added {
            request: self.requests.len() - 1,
            substitution,
        })
    }

    /// The exponential group: the Hermite basis of the exponents' module.
    fn exponentials(&self, ctx: &mut Ctx, fresh: &mut Fresh, local: &mut [Option<NormalForm>]) -> Res<()> {
        let mut alphas = Vec::new();
        let mut which = Vec::new();
        for (i, r) in self.requests.iter().enumerate() {
            if let Constant::Exp(a) = &r.constant {
                alphas.push(self.coordinates(ctx, a)?);
                which.push(i);
            }
        }
        if alphas.is_empty() {
            return Ok(());
        }
        let width = self.field.top().dimension()?;
        let refs: Vec<&[Rational]> = alphas.iter().map(Vec::as_slice).collect();
        let d = common_denominator(ctx, &refs)?;
        let rows = alphas.iter().map(|a| scaled(ctx, &d, a)).collect::<Res<Matrix>>()?;
        let h = hnf(ctx, &rows, width)?;
        let offset = fresh.symbols.len();
        for (row, v) in h.basis.iter().zip(&h.combinations) {
            let beta = row.iter().map(|x| Rational::new(ctx, x, &d)).collect::<Res<Vec<_>>>()?;
            fresh.symbols.push(Kind::Exp(beta));
            fresh.generation.push(v.clone());
        }
        for (i, m) in which.into_iter().zip(&h.coordinates) {
            let e = m.iter().cloned().enumerate().map(|(j, x)| (offset + j, x)).collect();
            local[i] = Some(NormalForm::Monomial(e));
        }
        Ok(())
    }

    /// The e^{π√d} classes.
    fn pi_exponentials(&self, ctx: &mut Ctx, fresh: &mut Fresh, local: &mut [Option<NormalForm>]) -> Res<()> {
        // (representative, gcd) per class.
        let mut classes: Vec<(BigInt, BigInt)> = Vec::new();
        let mut members = Vec::new();
        for (i, r) in self.requests.iter().enumerate() {
            let Constant::ExpPi(d) = &r.constant else { continue };
            let mut found = None;
            for (c, (rep, _)) in classes.iter().enumerate() {
                let product = imul(ctx, d, rep)?;
                if square_root(ctx, &product)?.is_some() {
                    found = Some(c);
                    break;
                }
            }
            let c = match found {
                Some(c) => {
                    classes[c].1 = igcd(ctx, &classes[c].1, d)?;
                    c
                }
                None => {
                    classes.push((d.clone(), d.clone()));
                    classes.len() - 1
                }
            };
            members.push((i, d.clone(), c));
        }
        let mut order: Vec<usize> = (0..classes.len()).collect();
        order.sort_by(|&a, &b| classes[a].1.cmp(&classes[b].1));
        let offset = fresh.symbols.len();
        for &c in &order {
            fresh.symbols.push(Kind::ExpPi(classes[c].1.clone()));
            fresh.generation.push(Vec::new());
        }
        for (i, d, c) in members {
            let g = &classes[c].1;
            let quotient = iexact(ctx, &d, g)?;
            let Some(s) = square_root(ctx, &quotient)? else {
                return fail(Code::VerificationFailed, "e^(pi*sqrt(d)) class quotient a square");
            };
            let position = order.iter().position(|&x| x == c).unwrap_or(0);
            local[i] = Some(NormalForm::Monomial(alloc::vec![(offset + position, s)]));
        }
        Ok(())
    }

    /// The logarithms of positive rationals: the natural coprime base.
    fn logarithms(&self, ctx: &mut Ctx, fresh: &mut Fresh, local: &mut [Option<NormalForm>]) -> Res<()> {
        let mut inputs = Vec::new();
        for r in &self.requests {
            if let Constant::Log(q) = &r.constant {
                inputs.push(q.numerator().clone());
                inputs.push(q.denominator().clone());
            }
        }
        let base = refine(ctx, &inputs)?;
        let offset = fresh.symbols.len();
        for b in &base {
            fresh.symbols.push(Kind::Log(b.clone()));
            fresh.generation.push(Vec::new());
        }
        for (i, r) in self.requests.iter().enumerate() {
            let Constant::Log(q) = &r.constant else { continue };
            let (Some(up), Some(down)) = (
                exponents(ctx, &base, q.numerator())?,
                exponents(ctx, &base, q.denominator())?,
            ) else {
                return fail(Code::VerificationFailed, "coprime base covers every argument");
            };
            let e = up
                .iter()
                .zip(&down)
                .enumerate()
                .map(|(j, (u, d))| (offset + j, BigInt::from(*u) - BigInt::from(*d)))
                .collect();
            local[i] = Some(NormalForm::Linear(tidy(e)));
        }
        Ok(())
    }

    /// The algebraic logarithms (one symbol per distinct argument) and π.
    fn others(&self, fresh: &mut Fresh, local: &mut [Option<NormalForm>]) {
        let push = |fresh: &mut Fresh, kind: Kind| -> usize {
            if let Some(j) = fresh.symbols.iter().position(|s| *s == kind) {
                return j;
            }
            fresh.symbols.push(kind);
            fresh.generation.push(Vec::new());
            fresh.symbols.len() - 1
        };
        for (i, r) in self.requests.iter().enumerate() {
            let kind = match &r.constant {
                Constant::LogAlgebraic(b) => Kind::LogAlgebraic(b.clone()),
                Constant::Pi => Kind::Pi,
                _ => continue,
            };
            let j = push(fresh, kind);
            local[i] = Some(NormalForm::Linear(alloc::vec![(j, BigInt::ONE)]));
        }
    }

    /// The minimal polynomial of β over Q: the irreducible factor of the characteristic polynomial of
    /// multiplication by β on K's basis. Producer side only.
    fn minimal_polynomial(&self, ctx: &mut Ctx, b: &Alg<Rational>) -> Res<Option<Poly<Rational>>> {
        let top = self.field.top();
        let mut matrix = Vec::new();
        for e in top.basis(ctx)? {
            let product = top.mul(ctx, b, &e)?;
            matrix.push(top.coordinates(ctx, &product)?);
        }
        let ring = PolyRing::new(RationalField, "x")?;
        let chi = characteristic(ctx, &RationalField, &matrix)?;
        let chi = ring.make(ctx, chi)?;
        let Some(e) = factor_rational_evidence(ctx, &ring, &chi)? else {
            return Ok(None);
        };
        let f = &e.factorization.factors;
        Ok((f.len() == 1).then(|| f[0].0.clone()))
    }

    /// Zheng's exact branch on the algebraic logarithms' arguments, when they are roots of one polynomial.
    fn zheng(&self, ctx: &mut Ctx) -> Res<Option<ZhengCertificate>> {
        let betas: Vec<&Alg<Rational>> = self
            .symbols
            .iter()
            .filter_map(|s| match s {
                Kind::LogAlgebraic(b) => Some(b),
                _ => None,
            })
            .collect();
        let Some(first) = betas.first() else {
            return Ok(None);
        };
        let Some(g) = self.minimal_polynomial(ctx, first)? else {
            return Ok(None);
        };
        for b in &betas[1..] {
            if self.minimal_polynomial(ctx, b)?.as_ref() != Some(&g) {
                return Ok(None);
            }
        }
        Ok(zheng_generic(ctx, &g)?.filter(|z| z.independent(betas.len())))
    }

    /// Recomputes every group from the requests, orders the symbols (unchanged ones first, in their old order) and
    /// returns the substitution when the symbols changed.
    fn rebuild(&mut self, ctx: &mut Ctx) -> Res<Option<Substitution>> {
        let mut fresh = Fresh {
            symbols: Vec::new(),
            forms: Vec::new(),
            generation: Vec::new(),
        };
        let mut local = alloc::vec![None; self.requests.len()];
        self.exponentials(ctx, &mut fresh, &mut local)?;
        self.pi_exponentials(ctx, &mut fresh, &mut local)?;
        self.logarithms(ctx, &mut fresh, &mut local)?;
        self.others(&mut fresh, &mut local);
        for (i, f) in local.into_iter().enumerate() {
            fresh.forms.push(f.unwrap_or_else(|| match self.requests[i].constant {
                Constant::Exp(_) | Constant::ExpPi(_) => NormalForm::Monomial(Vec::new()),
                _ => NormalForm::Linear(Vec::new()),
            }));
        }
        // Unchanged kinds first, in their old order; then the new ones in group order.
        let mut order: Vec<usize> = (0..fresh.symbols.len()).collect();
        let old_place = |s: &Kind| self.symbols.iter().position(|o| o == s);
        order.sort_by_key(|&j| match old_place(&fresh.symbols[j]) {
            Some(p) => (0, p),
            None => (1, j),
        });
        let mut place = alloc::vec![0usize; order.len()];
        for (final_index, &j) in order.iter().enumerate() {
            place[j] = final_index;
        }
        let remap = |e: &[(usize, BigInt)]| tidy(e.iter().map(|(j, v)| (place[*j], v.clone())).collect());
        let forms = fresh
            .forms
            .iter()
            .map(|f| match f {
                NormalForm::Monomial(e) => NormalForm::Monomial(remap(e)),
                NormalForm::Linear(e) => NormalForm::Linear(remap(e)),
            })
            .collect();
        let symbols: Vec<Kind> = order.iter().map(|&j| fresh.symbols[j].clone()).collect();
        let generation = order.iter().map(|&j| fresh.generation[j].clone()).collect();
        let old = core::mem::replace(&mut self.symbols, symbols);
        self.forms = forms;
        self.generation = generation;
        self.roots = self.zheng(ctx)?;
        if old.is_empty() || old == self.symbols {
            return Ok(None);
        }
        substitution::between(ctx, &old, &self.symbols).map(Some)
    }

    /// Checks the whole table without producers (the module documentation lists the checks).
    pub fn verify(&self, ctx: &mut Ctx) -> Res<()> {
        self.field.verify(ctx)?;
        let k = self.symbols.len();
        demand(
            self.forms.len() == self.requests.len() && self.generation.len() == k,
            Code::VerificationFailed,
            "constant table shape",
        )?;
        for (i, s) in self.symbols.iter().enumerate() {
            demand(
                !self.symbols[..i].contains(s),
                Code::VerificationFailed,
                "distinct symbols",
            )?;
            demand(
                !self.sources(i).is_empty(),
                Code::VerificationFailed,
                "every symbol used by a request",
            )?;
        }
        for (r, f) in self.requests.iter().zip(&self.forms) {
            demand(
                self.admit(ctx, r.constant.clone())? == r.constant,
                Code::VerificationFailed,
                "admitted request",
            )?;
            demand(
                f.entries().iter().all(|(j, v)| *j < k && !v.is_zero())
                    && f.entries().windows(2).all(|w| w[0].0 < w[1].0),
                Code::VerificationFailed,
                "normal form entries",
            )?;
        }
        self.verify_exponentials(ctx)?;
        self.verify_pi_exponentials(ctx)?;
        self.verify_logarithms(ctx)?;
        self.verify_others(ctx)
    }

    /// The indices of the symbols of a kind.
    fn indices(&self, test: impl Fn(&Kind) -> bool) -> Vec<usize> {
        (0..self.symbols.len()).filter(|&j| test(&self.symbols[j])).collect()
    }

    /// A form's dense integer vector over `symbols`, failing if it uses another symbol or is of the other shape.
    fn dense(&self, f: &NormalForm, monomial: bool, symbols: &[usize]) -> Res<Vec<BigInt>> {
        demand(
            matches!(f, NormalForm::Monomial(_)) == monomial,
            Code::VerificationFailed,
            "normal form shape",
        )?;
        let mut out = alloc::vec![BigInt::ZERO; symbols.len()];
        for (j, v) in f.entries() {
            let Some(p) = symbols.iter().position(|s| s == j) else {
                return fail(Code::VerificationFailed, "normal form over its own group");
            };
            out[p] = v.clone();
        }
        Ok(out)
    }

    fn verify_exponentials(&self, ctx: &mut Ctx) -> Res<()> {
        let symbols = self.indices(|s| matches!(s, Kind::Exp(_)));
        let betas: Vec<&[Rational]> = symbols
            .iter()
            .filter_map(|&j| match &self.symbols[j] {
                Kind::Exp(b) => Some(b.as_slice()),
                _ => None,
            })
            .collect();
        let mut alphas = Vec::new();
        let mut forms = Vec::new();
        for (r, f) in self.requests.iter().zip(&self.forms) {
            if let Constant::Exp(a) = &r.constant {
                alphas.push(self.coordinates(ctx, a)?);
                forms.push(self.dense(f, true, &symbols)?);
            }
        }
        let width = self.field.top().dimension()?;
        let mut all: Vec<&[Rational]> = betas.clone();
        all.extend(alphas.iter().map(Vec::as_slice));
        demand(
            all.iter().all(|v| v.len() == width),
            Code::VerificationFailed,
            "exponent width",
        )?;
        let d = common_denominator(ctx, &all)?;
        let basis = betas.iter().map(|b| scaled(ctx, &d, b)).collect::<Res<Matrix>>()?;
        let generators = alphas.iter().map(|a| scaled(ctx, &d, a)).collect::<Res<Matrix>>()?;
        // The symbols in Hermite form (sorted by pivot: the table's order keeps unchanged symbols first).
        let mut sorted = basis.clone();
        sorted.sort_by_key(|row| row.iter().position(|v| !v.is_zero()));
        check_form(ctx, &sorted)?;
        for (g, m) in generators.iter().zip(&forms) {
            let back = combination(ctx, m, &basis, width)?;
            demand(
                back == *g,
                Code::VerificationFailed,
                "exponential request from its monomial",
            )?;
        }
        for (j, row) in symbols.iter().zip(&basis) {
            let back = combination(ctx, &self.generation[*j], &generators, width)?;
            demand(
                back == *row,
                Code::VerificationFailed,
                "exponential symbol from the requests",
            )?;
        }
        for (j, g) in self.generation.iter().enumerate() {
            demand(
                symbols.contains(&j) || g.is_empty(),
                Code::VerificationFailed,
                "generation only for exponential symbols",
            )?;
        }
        Ok(())
    }

    fn verify_pi_exponentials(&self, ctx: &mut Ctx) -> Res<()> {
        let symbols = self.indices(|s| matches!(s, Kind::ExpPi(_)));
        let mut gcds: Vec<Option<BigInt>> = alloc::vec![None; self.symbols.len()];
        for (r, f) in self.requests.iter().zip(&self.forms) {
            let Constant::ExpPi(d) = &r.constant else { continue };
            let e = self.dense(f, true, &symbols)?;
            let used: Vec<usize> = (0..e.len()).filter(|&p| !e[p].is_zero()).collect();
            demand(used.len() == 1, Code::VerificationFailed, "e^(pi*sqrt(d)) in one class")?;
            let (j, s) = (symbols[used[0]], &e[used[0]]);
            let Kind::ExpPi(g) = &self.symbols[j] else {
                return fail(Code::VerificationFailed, "e^(pi*sqrt(d)) class symbol");
            };
            let square = imul(ctx, s, s)?;
            let back = imul(ctx, &square, g)?;
            demand(s.is_positive() && back == *d, Code::VerificationFailed, "d = s^2 * g")?;
            gcds[j] = Some(match &gcds[j] {
                Some(x) => igcd(ctx, x, d)?,
                None => d.clone(),
            });
        }
        for (p, &j) in symbols.iter().enumerate() {
            let Kind::ExpPi(g) = &self.symbols[j] else { continue };
            demand(
                gcds[j].as_ref() == Some(g),
                Code::VerificationFailed,
                "class symbol the gcd",
            )?;
            for &i in &symbols[..p] {
                let Kind::ExpPi(h) = &self.symbols[i] else { continue };
                let product = imul(ctx, g, h)?;
                demand(
                    square_root(ctx, &product)?.is_none(),
                    Code::VerificationFailed,
                    "e^(pi*sqrt(d)) classes distinct",
                )?;
            }
        }
        Ok(())
    }

    fn verify_logarithms(&self, ctx: &mut Ctx) -> Res<()> {
        let symbols = self.indices(|s| matches!(s, Kind::Log(_)));
        let base: Vec<BigInt> = symbols
            .iter()
            .filter_map(|&j| match &self.symbols[j] {
                Kind::Log(b) => Some(b.clone()),
                _ => None,
            })
            .collect();
        let mut sorted = base.clone();
        sorted.sort();
        verify_base(ctx, &sorted)?;
        for (r, f) in self.requests.iter().zip(&self.forms) {
            let Constant::Log(q) = &r.constant else { continue };
            let e = self.dense(f, false, &symbols)?;
            verify_exponents(ctx, &base, q.numerator(), q.denominator(), &e)?;
        }
        Ok(())
    }

    fn verify_others(&self, ctx: &mut Ctx) -> Res<()> {
        let top = self.field.top();
        for (r, f) in self.requests.iter().zip(&self.forms) {
            let kind = match &r.constant {
                Constant::LogAlgebraic(b) => Kind::LogAlgebraic(b.clone()),
                Constant::Pi => Kind::Pi,
                _ => continue,
            };
            let single = match f.entries() {
                [(j, v)] => matches!(f, NormalForm::Linear(_)) && v.is_one() && self.symbols[*j] == kind,
                _ => false,
            };
            demand(
                single,
                Code::VerificationFailed,
                "algebraic logarithm or pi as its symbol",
            )?;
        }
        let betas: Vec<&Alg<Rational>> = self
            .symbols
            .iter()
            .filter_map(|s| match s {
                Kind::LogAlgebraic(b) => Some(b),
                _ => None,
            })
            .collect();
        for b in &betas {
            demand(
                self.as_rational(ctx, b)?.is_none(),
                Code::VerificationFailed,
                "algebraic logarithm of a non-rational number",
            )?;
        }
        let Some(z) = &self.roots else {
            return Ok(());
        };
        verify_zheng(ctx, &z.minimal, z)?;
        demand(z.independent(betas.len()), Code::VerificationFailed, "Zheng's verdict")?;
        let ring = self.field.ring(self.field.height(), "y")?;
        let coefficients = z
            .minimal
            .coefficients()
            .iter()
            .map(|c| top.rational(ctx, c))
            .collect::<Res<Vec<_>>>()?;
        let g = ring.make(ctx, coefficients)?;
        for b in betas {
            let value = ring.evaluate(ctx, &g, b)?;
            demand(top.is_zero(&value), Code::VerificationFailed, "argument a root of g")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
