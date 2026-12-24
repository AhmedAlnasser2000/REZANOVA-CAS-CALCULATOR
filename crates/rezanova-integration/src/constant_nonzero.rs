// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L14 (9A G1): the per-step certifier (decision 15): the claim that an element of Q(c₁, …, c_k) is nonzero at the
//! true values of the constants, proved by a certificate that is checked without producers, or recorded as assumed.
//!
//! **Why only nonzero claims.** Specialization at the true values is a ring homomorphism wherever it is defined, so a
//! formal zero is a true zero ([`crate::symbolic_constants`]); the certifier refuses one. A formal nonzero may still
//! vanish at the true values when the symbols are only assumed independent (decision 5): log(2 + √2) + log(2 − √2) −
//! log 2 is formally nonzero and truly 0. Each nonzero step a run takes therefore needs its own proof.
//!
//! **A fraction is two claims.** x = n/d is nonzero exactly when its numerator n is, and defined only when its
//! denominator d is: both polynomials of Z[c] are certified, each with its own verdict ([`Nonzero`]). A rational
//! (the values when there is no symbol) is the constant case.
//!
//! **The tiers,** tried in order on a nonzero polynomial P ∈ Z[c]; each certificate names its tier and is checked
//! from P, the table's symbols and the certificate alone ([`verify_polynomial`]):
//! 1. **[`Certificate::Rational`]:** P is a nonzero integer.
//! 2. **[`Certificate::Monomial`]:** P is one term a·c^m, a ≠ 0, and every symbol in it is nonzero: e^α ≠ 0,
//!    e^{π√g} ≠ 0, π ≠ 0, log b ≠ 0 for b ≠ 1 (a coprime base element b > 1, or a non-rational β).
//! 3. **[`Certificate::Transcendental`]:** P is a polynomial in one symbol, which is transcendental, so P ≠ 0 at its
//!    value: e^β with β ≠ 0 and log b (Hermite–Lindemann), π (Lindemann), e^{π√g} = (−1)^{−i√g} (Gel'fond–Schneider).
//! 4. **[`Certificate::Baker`]:** P = β₀ + Σ βⱼ·ℓⱼ has total degree at most one in logarithm symbols ℓⱼ.
//!    - [`LogBasis::CoprimeBase`]: every symbol in P is a logarithm of the coprime base, or π. The base's logarithms
//!      are Q-linearly independent ([`crate::coprime_base`]), and so are they with iπ = log(−1), its real part
//!      being 0. 1 and they are then linearly independent over Q̄ (Baker 1975, Thm 2.1, p. 10), and π = −i·log(−1)
//!      has an algebraic coefficient.
//!    - [`LogBasis::Zheng`]: every symbol is an algebraic logarithm, and Zheng's verdict proves them multiplicatively
//!      independent ([`crate::root_relations`]), so their logarithms are Q-linearly independent; Thm 2.1 again.
//!    - [`LogBasis::ConstantTerm`]: β₀ ≠ 0 and every symbol is a logarithm of any kind, or π: Λ ≠ 0 with no
//!      independence at all (Thm 2.2, p. 11: a nonzero Σ βⱼ log αⱼ is transcendental, so it is not −β₀).
//! 5. **[`Certificate::Group`]:** P is a polynomial in one algebraically independent group listed by the certificate:
//!    the exponential symbols, whose exponents are Q-linearly independent (the table's Hermite basis), so the e^{βⱼ}
//!    are algebraically independent over Q̄ (Lindemann–Weierstrass; Baker, Thm 1.4); or π with one e^{π√g}
//!    (Nesterenko 1996, Cor. 6, p. 1322).
//! 6. **[`Certificate::Sign`]:** every symbol in P has a known sign, the same in every real embedding of K
//!    (e^β > 0 for β real, e^{π√g} > 0, π > 0, log b > 0 for b > 1, log β of the sign of β − 1), and every term of P
//!    has the certificate's strict sign: the sum of terms of one strict sign is not zero. This proves e + π ≠ 0 and
//!    e^{1/2} + log 2 + 3 ≠ 0 across kinds, where no independence is known.
//! 7. **[`Verdict::Assumed`]**, recorded with the claim (decision 5: an answer is still returned; "not elementary"
//!    becomes "undecided", decision 15).
//!
//! **Checking.** [`verify_polynomial`] runs only the named tier's test and never a producer; it reads the table's
//! symbols as given, so the table itself is checked separately ([`ConstantTable::verify`], as
//! [`crate::constant_conditions::Conditions::verify`] does). The Hermite form of the exponents (tier 5), the coprime
//! base (tier 4) and Zheng's certificate (tier 4) are the table's certificates.
//!
//! **Algebraic constants** ([`algebraic`]): an element of Q(c)(α) of height one is nonzero when its norm, a resultant
//! over Q(c), is; and the leading coefficient and discriminant of a polynomial over Q(c) (decision 13's root sums and
//! an algebraic constant's minimal polynomial) are certified the same way.
//!
//! **TODO (G2):** a numerator could be factored first, and each factor certified (a product is nonzero when every
//! factor is), so that log 3·(log 3 − log 2) is proved; factoring over Q(c)(α) and towers of several algebraic
//! constants are G2's. **TODO (G7):** certified numerics upgrade assumed claims (a ball excluding 0), and decide the
//! signs of algebraic numbers outside real quadratic fields.

pub mod algebraic;

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::constant_symbols::provenance::Theorem;
use crate::constant_symbols::signs;
use crate::constant_symbols::{ConstantTable, Kind, Value};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::multivariate::Term;
use crate::rational::Rational;
use crate::symbolic_constants::SymbolicConstants;
use crate::zmv::{ZPoly, ZRing};

/// The logarithms a Baker certificate rests on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogBasis {
    /// Logarithms of the coprime base, and π (Thm 2.1).
    CoprimeBase,
    /// Algebraic logarithms that Zheng's verdict proves independent (Thm 2.1).
    Zheng,
    /// A nonzero constant term, any logarithms (Thm 2.2).
    ConstantTerm,
}

/// Why a polynomial of Z[c] is nonzero at the true values: its tier and data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Certificate {
    /// Tier 1: a nonzero integer.
    Rational,
    /// Tier 2: one term, every symbol in it nonzero.
    Monomial,
    /// Tier 3: a polynomial in one transcendental symbol.
    Transcendental {
        /// The symbol.
        symbol: usize,
        /// The theorem proving it transcendental.
        theorem: Theorem,
    },
    /// Tier 4: a linear form in logarithms (Baker).
    Baker {
        /// What the form rests on.
        basis: LogBasis,
    },
    /// Tier 5: a polynomial in one algebraically independent group.
    Group {
        /// Lindemann–Weierstrass (exponentials) or Nesterenko (π with one e^{π√g}).
        theorem: Theorem,
        /// The group's symbols, increasing.
        symbols: Vec<usize>,
    },
    /// Tier 6: every term of one strict sign.
    Sign {
        /// The sign, 1 or −1.
        sign: i8,
    },
}

/// A polynomial's verdict.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Proved nonzero at the true values.
    Proved(Certificate),
    /// Assumed nonzero (tier 7).
    Assumed,
}

impl Verdict {
    /// Whether it is proved.
    pub fn proved(&self) -> bool {
        matches!(self, Verdict::Proved(_))
    }
}

/// The claim "x ≠ 0" for x = n/d: n nonzero (x ≠ 0) and d nonzero (x defined), two claims.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Nonzero {
    /// The numerator's verdict.
    pub numerator: Verdict,
    /// The denominator's verdict.
    pub denominator: Verdict,
}

impl Nonzero {
    /// Whether both are proved.
    pub fn proved(&self) -> bool {
        self.numerator.proved() && self.denominator.proved()
    }
}

/// The exponent of symbol i in a term of arity k (symbol i at coordinate k − 1 − i).
fn exponent(t: &Term<BigInt>, i: usize) -> u64 {
    t.powers[t.powers.len() - 1 - i]
}

/// The symbols with a positive exponent somewhere in p, increasing.
pub(crate) fn present(p: &ZPoly, k: usize) -> Vec<usize> {
    (0..k)
        .filter(|&i| p.terms().iter().any(|t| exponent(t, i) > 0))
        .collect()
}

/// The table's symbol i.
pub(crate) fn kind(table: &ConstantTable, i: usize) -> Res<&Kind> {
    match table.symbols().get(i) {
        Some(s) => Ok(s),
        None => fail(Code::VerificationFailed, "certificate symbol index"),
    }
}

/// Whether symbol i's value is nonzero.
fn nonzero_symbol(ctx: &mut Ctx, table: &ConstantTable, i: usize) -> Res<bool> {
    Ok(match kind(table, i)? {
        Kind::Exp(_) | Kind::ExpPi(_) | Kind::Pi => true,
        Kind::Log(b) => *b > BigInt::ONE,
        Kind::LogAlgebraic(b) => {
            let v = table.coordinates_of(ctx, b)?;
            v[1..].iter().any(|x| !x.is_zero())
        }
    })
}

/// The theorem proving symbol i transcendental, if its premise holds.
pub(crate) fn transcendence(ctx: &mut Ctx, table: &ConstantTable, i: usize) -> Res<Option<Theorem>> {
    Ok(match kind(table, i)? {
        Kind::Exp(beta) => beta.iter().any(|x| !x.is_zero()).then_some(Theorem::HermiteLindemann),
        Kind::Log(b) => (*b > BigInt::ONE).then_some(Theorem::HermiteLindemann),
        Kind::LogAlgebraic(_) => nonzero_symbol(ctx, table, i)?.then_some(Theorem::HermiteLindemann),
        Kind::Pi => Some(Theorem::Lindemann),
        Kind::ExpPi(g) => g.is_positive().then_some(Theorem::GelfondSchneider),
    })
}

/// Symbol i's sign when it is the same in every real embedding of K.
fn symbol_sign(ctx: &mut Ctx, table: &ConstantTable, i: usize) -> Res<Option<i8>> {
    Ok(match kind(table, i)? {
        Kind::Exp(beta) => table.real_signs(ctx, beta)?.map(|_| 1),
        Kind::ExpPi(g) => g.is_positive().then_some(1),
        Kind::Pi => Some(1),
        Kind::Log(b) => (*b > BigInt::ONE).then_some(1),
        Kind::LogAlgebraic(b) => {
            let mut v = table.coordinates_of(ctx, b)?;
            if !signs::all(&table.real_signs(ctx, &v)?, 1) {
                return Ok(None);
            }
            v[0] = v[0].sub(ctx, &Rational::one())?;
            let s = table.real_signs(ctx, &v)?;
            if signs::all(&s, 1) {
                Some(1)
            } else if signs::all(&s, -1) {
                Some(-1)
            } else {
                None
            }
        }
    })
}

/// Whether symbol i is a logarithm (π counts: π = −i·log(−1)).
fn logarithm(table: &ConstantTable, i: usize) -> Res<bool> {
    Ok(matches!(
        kind(table, i)?,
        Kind::Log(_) | Kind::LogAlgebraic(_) | Kind::Pi
    ))
}

/// Checks one certificate for a nonzero p over the table's k symbols. Never calls a producer.
fn check(ctx: &mut Ctx, table: &ConstantTable, p: &ZPoly, c: &Certificate) -> Res<()> {
    let k = table.symbols().len();
    demand(
        !p.is_zero(),
        Code::VerificationFailed,
        "a certified polynomial is nonzero",
    )?;
    demand(
        p.terms().iter().all(|t| t.powers.len() == k),
        Code::VerificationFailed,
        "certified polynomial arity",
    )?;
    let symbols = present(p, k);
    match c {
        Certificate::Rational => demand(
            symbols.is_empty(),
            Code::VerificationFailed,
            "tier 1: a nonzero rational",
        ),
        Certificate::Monomial => {
            demand(p.terms().len() == 1, Code::VerificationFailed, "tier 2: one term")?;
            for &i in &symbols {
                demand(
                    nonzero_symbol(ctx, table, i)?,
                    Code::VerificationFailed,
                    "tier 2: every symbol nonzero",
                )?;
            }
            Ok(())
        }
        Certificate::Transcendental { symbol, theorem } => {
            demand(
                symbols == [*symbol],
                Code::VerificationFailed,
                "tier 3: a polynomial in its one symbol",
            )?;
            demand(
                transcendence(ctx, table, *symbol)? == Some(*theorem),
                Code::VerificationFailed,
                "tier 3: the symbol's transcendence theorem",
            )
        }
        Certificate::Baker { basis } => check_baker(table, p, &symbols, *basis),
        Certificate::Group {
            theorem,
            symbols: group,
        } => check_group(table, &symbols, *theorem, group),
        Certificate::Sign { sign } => {
            demand(
                *sign == 1 || *sign == -1,
                Code::VerificationFailed,
                "tier 6: a strict sign",
            )?;
            let mut signs = alloc::vec![0i8; k];
            for &i in &symbols {
                let Some(s) = symbol_sign(ctx, table, i)? else {
                    return fail(Code::VerificationFailed, "tier 6: every symbol of known sign");
                };
                signs[i] = s;
            }
            for t in p.terms() {
                let mut s = t.coefficient.signum() as i8;
                for &i in &symbols {
                    if exponent(t, i) % 2 == 1 {
                        s *= signs[i];
                    }
                }
                demand(
                    s == *sign,
                    Code::VerificationFailed,
                    "tier 6: every term of the certificate's sign",
                )?;
            }
            Ok(())
        }
    }
}

/// Tier 4's test.
fn check_baker(table: &ConstantTable, p: &ZPoly, symbols: &[usize], basis: LogBasis) -> Res<()> {
    let linear = p
        .terms()
        .iter()
        .all(|t| t.powers.iter().all(|&e| e <= 1) && t.powers.iter().filter(|&&e| e == 1).count() <= 1);
    demand(linear, Code::VerificationFailed, "tier 4: a linear form")?;
    for &i in symbols {
        demand(
            logarithm(table, i)?,
            Code::VerificationFailed,
            "tier 4: logarithms only",
        )?;
    }
    match basis {
        LogBasis::CoprimeBase => {
            for &i in symbols {
                demand(
                    matches!(kind(table, i)?, Kind::Log(_) | Kind::Pi),
                    Code::VerificationFailed,
                    "tier 4: logarithms of the coprime base, and pi",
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
                "tier 4: Zheng's verdict",
            )?;
            for &i in symbols {
                demand(
                    matches!(kind(table, i)?, Kind::LogAlgebraic(_)),
                    Code::VerificationFailed,
                    "tier 4: algebraic logarithms under Zheng's verdict",
                )?;
            }
            Ok(())
        }
        LogBasis::ConstantTerm => {
            let constant = p.terms().iter().any(|t| t.powers.iter().all(|&e| e == 0));
            demand(
                constant,
                Code::VerificationFailed,
                "tier 4: a nonzero constant term (Baker's Thm 2.2)",
            )
        }
    }
}

/// Tier 5's test.
fn check_group(table: &ConstantTable, symbols: &[usize], theorem: Theorem, group: &[usize]) -> Res<()> {
    demand(
        group.windows(2).all(|w| w[0] < w[1]) && group.iter().all(|&i| i < table.symbols().len()),
        Code::VerificationFailed,
        "tier 5: group indices",
    )?;
    demand(
        symbols.iter().all(|i| group.contains(i)),
        Code::VerificationFailed,
        "tier 5: a symbol outside the group",
    )?;
    let kinds: Vec<&Kind> = group.iter().map(|&i| &table.symbols()[i]).collect();
    match theorem {
        Theorem::LindemannWeierstrass => demand(
            kinds.iter().all(|s| matches!(s, Kind::Exp(_))),
            Code::VerificationFailed,
            "tier 5: a Lindemann-Weierstrass group of exponentials",
        ),
        Theorem::Nesterenko => {
            let pi = kinds.iter().filter(|s| matches!(s, Kind::Pi)).count();
            let exp_pi = kinds.iter().filter(|s| matches!(s, Kind::ExpPi(_))).count();
            demand(
                pi <= 1 && exp_pi <= 1 && pi + exp_pi == kinds.len(),
                Code::VerificationFailed,
                "tier 5: Nesterenko's pi with one e^(pi*sqrt(g))",
            )
        }
        _ => fail(Code::VerificationFailed, "tier 5: a group theorem"),
    }
}

/// Whether a check passed; a failed check is `false`, any other error (a resource stop) is returned.
pub(crate) fn passes(r: Res<()>) -> Res<bool> {
    match r {
        Ok(()) => Ok(true),
        Err(e) if e.code == Code::VerificationFailed => Ok(false),
        Err(e) => Err(e),
    }
}

/// The candidate certificates for p, in tier order.
fn candidates(ctx: &mut Ctx, table: &ConstantTable, p: &ZPoly) -> Res<Vec<Certificate>> {
    let symbols = present(p, table.symbols().len());
    let mut out = alloc::vec![Certificate::Rational, Certificate::Monomial];
    if let [s] = symbols[..]
        && let Some(theorem) = transcendence(ctx, table, s)?
    {
        out.push(Certificate::Transcendental { symbol: s, theorem });
    }
    for basis in [LogBasis::CoprimeBase, LogBasis::Zheng, LogBasis::ConstantTerm] {
        out.push(Certificate::Baker { basis });
    }
    for theorem in [Theorem::LindemannWeierstrass, Theorem::Nesterenko] {
        out.push(Certificate::Group {
            theorem,
            symbols: symbols.clone(),
        });
    }
    out.push(Certificate::Sign { sign: 1 });
    out.push(Certificate::Sign { sign: -1 });
    Ok(out)
}

/// The verdict for a nonzero polynomial p of Z[c] at the table's arity: the first tier that proves it, else assumed.
/// A producer (it searches the tiers); [`verify_polynomial`] checks its answer.
pub fn certify_polynomial(ctx: &mut Ctx, table: &ConstantTable, p: &ZPoly) -> Res<Verdict> {
    ctx.producer("constant_nonzero")?;
    demand(
        !p.is_zero(),
        Code::InvalidInput,
        "a formal zero is zero at the true values",
    )?;
    let k = table.symbols().len();
    demand(
        p.terms().iter().all(|t| t.powers.len() == k),
        Code::DomainMismatch,
        "a polynomial in the table's symbols",
    )?;
    for c in candidates(ctx, table, p)? {
        if passes(check(ctx, table, p, &c))? {
            return Ok(Verdict::Proved(c));
        }
    }
    Ok(Verdict::Assumed)
}

/// Checks a polynomial's verdict without producers: a proved one by its certificate; an assumed one needs nothing.
pub fn verify_polynomial(ctx: &mut Ctx, table: &ConstantTable, p: &ZPoly, v: &Verdict) -> Res<()> {
    demand(
        !p.is_zero(),
        Code::VerificationFailed,
        "a certified polynomial is nonzero",
    )?;
    match v {
        Verdict::Proved(c) => check(ctx, table, p, c),
        Verdict::Assumed => Ok(()),
    }
}

/// x's numerator and denominator in Z[c] at the table's arity.
pub(crate) fn parts(ctx: &mut Ctx, table: &ConstantTable, x: &Value) -> Res<(ZPoly, ZPoly)> {
    let k = table.symbols().len();
    match x {
        Value::Rational(q) => {
            let r = ZRing::new(k);
            Ok((r.constant(q.numerator().clone()), r.constant(q.denominator().clone())))
        }
        Value::Symbolic(e) => {
            SymbolicConstants::new(k)?.check(ctx, e)?;
            Ok((e.num.clone(), e.den.clone()))
        }
    }
}

/// The claim "x ≠ 0" for a value of the table's field: both its numerator and its denominator certified. A
/// producer; refuses a formal zero.
pub fn certify(ctx: &mut Ctx, table: &ConstantTable, x: &Value) -> Res<Nonzero> {
    ctx.producer("constant_nonzero")?;
    let (n, d) = parts(ctx, table, x)?;
    demand(
        !n.is_zero(),
        Code::InvalidInput,
        "a formal zero is zero at the true values",
    )?;
    Ok(Nonzero {
        numerator: certify_polynomial(ctx, table, &n)?,
        denominator: certify_polynomial(ctx, table, &d)?,
    })
}

/// Checks the claim "x ≠ 0" without producers.
pub fn verify(ctx: &mut Ctx, table: &ConstantTable, x: &Value, claim: &Nonzero) -> Res<()> {
    let (n, d) = parts(ctx, table, x)?;
    verify_polynomial(ctx, table, &n, &claim.numerator)?;
    verify_polynomial(ctx, table, &d, &claim.denominator)
}

#[cfg(test)]
mod tests;
