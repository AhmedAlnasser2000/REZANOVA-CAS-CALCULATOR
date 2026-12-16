// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L45 (PORT4 G15c): kind 12's third reason, a residue divisor that is not torsion (owner decisions 19–24 of
//! 2026-12-14; the review check in `.task_tmp/port4-g15/review-check-g15c`).
//!
//! **The theorem.** h = g′ + r with r·dx of at most simple poles (G15b checks D·r ∈ O_fin and x·r ∈ O_∞); G15b's
//! certificate gives a Q-basis of r's residues in C′ and, per basis element, the degree-zero divisor Dⱼ on the curve
//! over C′ (whole-number counts on certified components). If ∫h dx were elementary, so would ∫r dx be, and every Dⱼ
//! would be torsion in Pic⁰ (Risch; Trager 1984, ch. 5). So one Dⱼ shown not torsion proves ∫h dx not elementary.
//! Over a rupture field L (PORT4 G16) the components' values are the residues' normalized traces to L and the Dⱼ are
//! the trace divisors T_ψ: each is torsion when ∫r dx is elementary (Claim A, [`crate::alg_rupture`]: pulled back to
//! C′ it is a rational combination of Trager's divisors, and the norm brings torsion back to L), so the same holds.
//!
//! **Route A (two primes).** At a prime 𝔭₁ (G15c's [`crate::alg_katz`]: good reduction, e(𝔭₁|p) = 1 < p − 1) N·D̄ⱼ is
//! principal; at a prime 𝔭₂ (good reduction) it is not. If Dⱼ were torsion, N·Dⱼ would be torsion with zero reduction at
//! 𝔭₁, hence zero (Katz, *Galois properties of torsion points on abelian varieties*, Invent. Math. 62 (1981), appendix,
//! p. 502: reduction is injective on torsion when e < p − 1), hence zero at 𝔭₂. No exact order and no factoring of N.
//!
//! **Route B (a torsion bound).** Genus one, d = \[C′ : Q\] ∈ {1, 2, 3}: the Jacobian is an elliptic curve over C′, and
//! Pic⁰ of the curve injects into its points, so a torsion Dⱼ has an order among the element orders of the possible
//! torsion groups: m ≤ 10 or m = 12 over Q (Mazur, Publ. Math. IHÉS 47 (1977), Thm (7′), p. 35), all dividing 2520;
//! over quadratic and cubic fields every element order divides 720720 (Derickx, Etropolski, van Hoeij, Morrow,
//! Zureick-Brown, Algebra & Number Theory 15 (2021), Thm A and Thm 1.3, p. 2; over quadratic fields Kenku–Momose,
//! *Torsion points on elliptic curves defined over quadratic fields*, Nagoya Math. J. 109 (1988), Theorem (0.1) and
//! its list, pp. 125–126, with Kamienny, *Torsion points on elliptic curves and q-coefficients of modular forms*,
//! Invent. Math. 109 (1992), Theorem 3.1, p. 223: orders up to 16 and 18). So
//! N·D̄ⱼ not principal at one prime of good reduction, N the bound, shows Dⱼ not torsion; Katz is not needed.
//!
//! **Route C (one prime modulo 𝔭^r, G15d).** N·D̄ⱼ principal at a Katz prime and O(N·Dⱼ) not trivial modulo 𝔭^r
//! (L49: Khuri-Makdisi subspaces over GR(p^r, f), the end test of L48). The default is route A when G13's screen
//! refuted and route C otherwise (owner decision 28); the harness proves every route that applies.
//!
//! **The producer** takes N and the primes from G13's refuting screen (the first prime's order m; at the screen either
//! m·D̄ ≠ 0, so N = m is principal at the first and not at the screen, or (m/ℓ)·D̄ = 0, so N = m/ℓ is principal at the
//! screen and not at the first); route B searches the primes from n + 1 upward.

extern crate alloc;

use alloc::boxed::Box;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_certificate::CurveProof;
use crate::alg_curve::{AlgebraicCurve, CurveSetting};
use crate::alg_decision::{Path, ResidueRoute};
use crate::alg_derivative::differentiate;
use crate::alg_fq_chain::certify_chain;
use crate::alg_fq_class::{ClassChain, End, Shown, check_chain};
use crate::alg_katz::{KatzPrime, Reduced, reduce_curve};
use crate::alg_log_term::LogOutcome;
use crate::alg_reduction::GoodReduction;
use crate::alg_residue_divisors::{
    Candidates, Checked, ResidueDivisors, certify_divisors, certify_residue_divisors, check_residue_divisors,
};
use crate::alg_route_c::{Divisor, LiftProof, Setting, certify_lift, verify_lift};
use crate::alg_rupture::refusal;
use crate::algebraic::Alg;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::Ring;
use crate::fq_factor::FqFactorization;
use crate::nf_reduce::NumberReduction;
use crate::poly::{PolyRing, divide, extended_gcd};
use crate::tower::Element;

const FAIL: Code = Code::VerificationFailed;

/// A prime with its chain.
#[derive(Clone, Debug, PartialEq)]
pub struct PrimeProof {
    /// The prime.
    pub prime: KatzPrime,
    /// N·D̄ⱼ there.
    pub chain: ClassChain,
}

/// The route (module docs).
#[derive(Clone, Debug, PartialEq)]
pub enum Route {
    /// N·D̄ⱼ principal at the first prime, not at the second.
    Primes(Box<PrimeProof>, Box<PrimeProof>),
    /// N the torsion bound's exponent; N·D̄ⱼ not principal.
    Bound(Box<PrimeProof>),
    /// One prime modulo 𝔭^r (route C).
    Lift(Box<LiftProof>),
    /// A certified nonzero Coleman integral (route D, G15e).
    Coleman(Box<crate::alg_route_d::RouteD>),
}

/// The reason (module docs).
#[derive(Clone, Debug)]
pub struct NonTorsion {
    /// g.
    pub field_part: Alg<Element>,
    /// r = h − g′ and its residue divisors.
    pub divisors: ResidueDivisors,
    /// j.
    pub index: usize,
    /// The route.
    pub route: Route,
}

/// The exponent of every torsion group of an elliptic curve over a number field of degree d, for d ≤ 3 (module docs).
pub fn torsion_exponent(degree: usize) -> Option<u64> {
    match degree {
        1 => Some(2520),
        2 | 3 => Some(720_720),
        _ => None,
    }
}

fn reduced<'a, 's: 'a>(
    ctx: &mut Ctx,
    s: &CurveSetting<'s>,
    curve: &AlgebraicCurve,
    proof: &CurveProof,
    divisors: &'a ResidueDivisors,
    prime: &KatzPrime,
) -> Res<Reduced<'a>> {
    reduce_curve(
        ctx,
        s,
        curve,
        proof,
        &divisors.normal,
        &divisors.splitting,
        &divisors.image,
        prime,
    )
}

fn shows(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    proof: &CurveProof,
    nt: &NonTorsion,
    checked: &Checked,
    p: &PrimeProof,
) -> Res<(Shown, u64)> {
    let red = reduced(ctx, s, curve, proof, &nt.divisors, &p.prime)?;
    let shown = check_chain(ctx, &red, &checked.components, &checked.divisors[nt.index], &p.chain)?;
    Ok((shown, red.genus))
}

/// Checks the reason against the problem's h and the proof's curve.
pub fn verify_non_torsion(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    proof: &CurveProof,
    input: &Alg<Element>,
    nt: &NonTorsion,
) -> Res<()> {
    let k = s.owner;
    let dg = differentiate(ctx, k.tower, k.h, &nt.field_part)?.value;
    let sum = k.add(ctx, &dg, &nt.divisors.remainder)?;
    demand(sum == *input, FAIL, "non-torsion: h = g′ + r")?;
    let checked = check_residue_divisors(ctx, s, curve, &nt.divisors)?;
    demand(nt.index < checked.divisors.len(), FAIL, "non-torsion: the divisor")?;
    demand(
        checked.divisors[nt.index].iter().any(|c| !c.is_zero()),
        FAIL,
        "non-torsion: a nonzero divisor",
    )?;
    match &nt.route {
        Route::Primes(first, second) => {
            let (a, _) = shows(ctx, s, curve, proof, nt, &checked, first)?;
            let (b, _) = shows(ctx, s, curve, proof, nt, &checked, second)?;
            demand(
                a.principal && !b.principal && a.multiplier == b.multiplier,
                FAIL,
                "non-torsion: N·D̄ principal at a Katz prime, not at another",
            )
        }
        Route::Lift(lp) => verify_lift(
            ctx,
            &Setting { s, curve, proof },
            &Divisor {
                normal: &nt.divisors.normal,
                splitting: &nt.divisors.splitting,
                image: &nt.divisors.image,
                components: &checked.components,
                counts: &checked.divisors[nt.index],
            },
            lp,
        ),
        Route::Coleman(rd) => crate::alg_route_d::verify_route_d(
            ctx,
            &Setting { s, curve, proof },
            &Divisor {
                normal: &nt.divisors.normal,
                splitting: &nt.divisors.splitting,
                image: &nt.divisors.image,
                components: &checked.components,
                counts: &checked.divisors[nt.index],
            },
            rd,
        )
        .map(|_| ()),
        Route::Bound(p) => {
            let degree = nt.divisors.splitting.top().modulus()?.degree() as usize;
            let Some(e) = torsion_exponent(degree) else {
                return fail(FAIL, "non-torsion: a torsion bound for [C′ : Q] ≤ 3");
            };
            let (a, genus) = shows(ctx, s, curve, proof, nt, &checked, p)?;
            demand(
                genus == 1 && !a.principal && a.multiplier == BigInt::from(e),
                FAIL,
                "non-torsion: genus one and N·D̄ not principal for the bound's exponent",
            )
        }
    }
}

// ---- The producer. ----

/// A prime of C′ from a number reduction (its factor of the scaled relation, the cofactor and their Bézout identity).
pub fn katz_prime(ctx: &mut Ctx, r: &NumberReduction) -> Res<KatzPrime> {
    let FqFactorization::Factors { factors, .. } = &r.factors else {
        return fail(FAIL, "a factored relation");
    };
    let Some(factor) = factors.get(r.index) else {
        return fail(FAIL, "the prime's factor");
    };
    let ring = PolyRing::new(r.prime.clone(), "beta")?;
    let mut coefficients = Vec::with_capacity(r.integral.integral.len());
    for c in &r.integral.integral {
        coefficients.push(r.prime.of_integer(ctx, c)?);
    }
    let relation = ring.make(ctx, coefficients)?;
    let q = divide(ctx, &ring, &relation, &factor.polynomial)?;
    demand(q.remainder.is_zero(), FAIL, "φ divides μ̃")?;
    let coprime = extended_gcd(ctx, &ring, &factor.polynomial, &q.quotient)?;
    Ok(KatzPrime {
        prime: r.prime.characteristic(),
        modulus: factor.polynomial.clone(),
        evidence: factor.irreducibility.clone(),
        cofactor: q.quotient,
        coprime,
    })
}

struct Context<'c, 's> {
    s: &'c CurveSetting<'s>,
    curve: &'c AlgebraicCurve,
    proof: &'c CurveProof,
    divisors: &'c ResidueDivisors,
    checked: &'c Checked,
}

fn prime_proof(ctx: &mut Ctx, c: &Context<'_, '_>, index: usize, prime: KatzPrime, n: &BigInt) -> Res<PrimeProof> {
    let red = reduced(ctx, c.s, c.curve, c.proof, c.divisors, &prime)?;
    let anchor = red.genus.div_ceil(red.n as u64).max(1);
    let chain = certify_chain(ctx, &red, &c.checked.components, &c.checked.divisors[index], anchor, n)?;
    Ok(PrimeProof { prime, chain })
}

fn principal(p: &PrimeProof) -> bool {
    matches!(p.chain.end, End::Principal(_))
}

/// Route A from G13's refuting screen, for divisor `index`.
fn two_primes(ctx: &mut Ctx, c: &Context<'_, '_>, index: usize, outcome: &LogOutcome) -> Res<Route> {
    let LogOutcome::Refuted(_, order) = outcome else {
        return fail(Code::Unsupported, "two primes need a refuting screen");
    };
    let Some(screen) = order.screens.last() else {
        return fail(FAIL, "a refuting screen");
    };
    let m = &order.first.order.order;
    let (n, at_first): (BigInt, bool) = if !screen.annihilated {
        (m.clone(), true)
    } else {
        let Some((l, _)) = screen.smaller.iter().find(|(_, zero)| *zero) else {
            return fail(FAIL, "a refuting screen's evidence");
        };
        (crate::integer::iquot(ctx, m, l)?, false)
    };
    let (yes, no): (&GoodReduction, &GoodReduction) = if at_first {
        (&order.first.reduction, &screen.reduction)
    } else {
        (&screen.reduction, &order.first.reduction)
    };
    let pa = katz_prime(ctx, &yes.number)?;
    let a = prime_proof(ctx, c, index, pa, &n)?;
    let pb = katz_prime(ctx, &no.number)?;
    let b = prime_proof(ctx, c, index, pb, &n)?;
    demand(
        principal(&a) && !principal(&b),
        FAIL,
        "the screen's evidence on this divisor",
    )?;
    Ok(Route::Primes(Box::new(a), Box::new(b)))
}

/// Route B: the primes from n + 1 upward (at most `limit` of them) until N·D̄ is not principal.
fn bound(ctx: &mut Ctx, c: &Context<'_, '_>, index: usize, limit: usize) -> Res<Route> {
    let target = c.divisors.splitting.top();
    let degree = target.modulus()?.degree() as usize;
    let Some(e) = torsion_exponent(degree) else {
        return fail(Code::Unsupported, "no torsion bound for [C′ : Q] > 3");
    };
    let n = BigInt::from(e);
    let first = c.curve.coordinates.degree as u64 + 1;
    let mut p = first.max(3);
    let mut tried = 0;
    while tried < limit {
        if crate::finite::is_small_prime(ctx, p)? {
            tried += 1;
            if let Ok(reductions) = crate::nf_reduce::number_reductions(ctx, &target, &BigInt::from(p)) {
                for r in &reductions {
                    let Ok(prime) = katz_prime(ctx, r) else { continue };
                    let Ok(proof) = prime_proof(ctx, c, index, prime, &n) else {
                        continue;
                    };
                    if !principal(&proof) {
                        return Ok(Route::Bound(Box::new(proof)));
                    }
                }
            }
        }
        p += 1;
    }
    fail(Code::Unsupported, "no prime within the search limit")
}

/// Route D's lift level M and working level W (G15e).
pub const COLEMAN_LEVELS: (u32, u32) = (10, 24);

/// Route D at the first degree-one Katz prime from n + 1 upward (at most `limit` primes) where it certifies.
fn coleman(ctx: &mut Ctx, c: &Context<'_, '_>, index: usize, limit: usize) -> Res<Route> {
    let target = c.divisors.splitting.top();
    let first = c.curve.coordinates.degree as u64 + 1;
    let mut p = first.max(3);
    let mut tried = 0;
    let st = Setting {
        s: c.s,
        curve: c.curve,
        proof: c.proof,
    };
    let d = Divisor {
        normal: &c.divisors.normal,
        splitting: &c.divisors.splitting,
        image: &c.divisors.image,
        components: &c.checked.components,
        counts: &c.checked.divisors[index],
    };
    let mut first_error = None;
    while tried < limit {
        if crate::finite::is_small_prime(ctx, p)? {
            tried += 1;
            if let Ok(reductions) = crate::nf_reduce::number_reductions(ctx, &target, &BigInt::from(p)) {
                for r in &reductions {
                    let Ok(prime) = katz_prime(ctx, r) else { continue };
                    if prime.modulus.degree() != 1 {
                        continue;
                    }
                    let (level, working) = COLEMAN_LEVELS;
                    match crate::alg_route_d::certify_route_d(ctx, &st, &d, &prime, level, working, 4096) {
                        Ok(rd) => return Ok(Route::Coleman(Box::new(rd))),
                        Err(e) => {
                            first_error.get_or_insert(e);
                        }
                    }
                }
            }
        }
        p += 1;
    }
    Err(first_error.unwrap_or_else(|| crate::execution::Error {
        code: Code::Unsupported,
        reason: "no degree-one prime certifies route D".into(),
    }))
}

/// Route C at route D's prime with N = #J(F_p) and the predicted level (owner decisions 38 and 42).
fn lift_from_coleman(ctx: &mut Ctx, c: &Context<'_, '_>, index: usize) -> Res<Route> {
    let Route::Coleman(rd) = coleman(ctx, c, index, 24)? else {
        return fail(FAIL, "route D");
    };
    let st = Setting {
        s: c.s,
        curve: c.curve,
        proof: c.proof,
    };
    let d = Divisor {
        normal: &c.divisors.normal,
        splitting: &c.divisors.splitting,
        image: &c.divisors.image,
        components: &c.checked.components,
        counts: &c.checked.divisors[index],
    };
    let out = crate::alg_route_d::evaluate(ctx, &st, &d, &rd)?;
    let (Some(n), Some(level)) = (out.jacobian, out.level) else {
        return fail(Code::Unsupported, "#J(F_p) and the level from route D");
    };
    let proof = certify_lift(ctx, &st, &d, rd.prime.clone(), &n.abs(), level.max(2).max(LIFT_LEVELS))?;
    Ok(Route::Lift(Box::new(proof)))
}

/// Which route the producer takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prefer {
    /// Route A from G13's refuting screen, else route C (owner decision 28).
    Primes,
    /// Route B only.
    Bound,
    /// Route C only.
    Lift,
    /// Route D only (G15e).
    Coleman,
    /// The production default (owner decisions 38 and 42 of 2026-12-15): route C at route D's degree-one prime with
    /// N = #J(F_p) = det(I − A_p) at the level predicted from the integral; else route A from G13's refuting
    /// screen; else route C at G13's first prime.
    Default,
}

/// The levels route C's producer tries (2 to this).
pub const LIFT_LEVELS: u32 = 8;

/// G13's first prime and order for the divisor, from any non-torsion outcome.
fn first_order(outcome: &LogOutcome) -> Option<&crate::alg_torsion_order::TorsionOrder> {
    use crate::alg_hyper_torsion::HyperTorsion;
    use crate::alg_log_term::ComponentTorsion;
    use crate::alg_torsion::Torsion;
    match outcome {
        LogOutcome::Refuted(_, order) => Some(order),
        LogOutcome::NonTorsion(_, t) => match t.as_ref() {
            ComponentTorsion::General(Torsion::Refuted(o) | Torsion::Mazur(o) | Torsion::Tested(o, _)) => Some(o),
            ComponentTorsion::Hyper(HyperTorsion::Refuted(_, o) | HyperTorsion::Tested { order: o, .. }) => Some(o),
            _ => None,
        },
        LogOutcome::Complete { .. } => None,
    }
}

/// Route C at G13's first prime with its order.
fn lift(ctx: &mut Ctx, c: &Context<'_, '_>, index: usize, outcome: &LogOutcome) -> Res<Route> {
    let Some(order) = first_order(outcome) else {
        return fail(Code::Unsupported, "route C needs G13's first prime");
    };
    let prime = katz_prime(ctx, &order.first.reduction.number)?;
    let proof = certify_lift(
        ctx,
        &Setting {
            s: c.s,
            curve: c.curve,
            proof: c.proof,
        },
        &Divisor {
            normal: &c.divisors.normal,
            splitting: &c.divisors.splitting,
            image: &c.divisors.image,
            components: &c.checked.components,
            counts: &c.checked.divisors[index],
        },
        prime,
        &order.first.order.order,
        LIFT_LEVELS,
    )?;
    Ok(Route::Lift(Box::new(proof)))
}

/// The field with a level-one admission the proof format carries: a field admitted by construction (an absolute
/// presentation, G4) is admitted again by its relation's certified factorization over Q (PORT4 G16).
fn carried(
    ctx: &mut Ctx,
    field: &crate::algebraic::AlgebraicTower<crate::field::RationalField>,
) -> Res<crate::algebraic::AlgebraicTower<crate::field::RationalField>> {
    let level = field.level(1)?;
    match &level.irreducible {
        crate::algebraic::Irreducibility::Linear | crate::algebraic::Irreducibility::Base(_) => Ok(field.clone()),
        _ => {
            let mut t = crate::algebraic::AlgebraicTower::new(crate::field::RationalField);
            t.extend(ctx, &level.variable, level.relation.clone())?;
            Ok(t)
        }
    }
}

/// The reason for a non-torsion decision's path (producer).
pub fn certify_non_torsion(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    proof: &CurveProof,
    normal: &crate::alg_infinity::NormalBasis,
    path: &Path,
    prefer: Prefer,
) -> Res<NonTorsion> {
    ctx.producer("certify_non_torsion")?;
    let gamma = s.c.generator(ctx)?;
    let (divisors, end) = match &path.route {
        ResidueRoute::Split(r) => {
            let (split, logarithms) = (&r.split, &r.logarithms);
            let image = split
                .splitting
                .embedding
                .map(ctx, &s.c, &split.splitting.target.top(), &gamma)?;
            let target = carried(ctx, &split.splitting.target)?;
            let d = certify_residue_divisors(
                ctx,
                s,
                curve,
                normal,
                &path.remainder,
                &path.residues.denominator,
                &target,
                &image,
                &split.values,
            )?;
            (d, &logarithms.outcome)
        }
        ResidueRoute::Rupture(route) => {
            let Some((field, end)) = refusal(route) else {
                return fail(FAIL, "a refusing rupture field");
            };
            let ext = &field.extension;
            let target = &carried(ctx, &ext.change.constants)?;
            let image = ext.embedding.map(ctx, &s.c, &ext.change.constants.top(), &gamma)?;
            let mut polynomials = Vec::new();
            for e in &field.residues.entries {
                if let Some(m) = &e.minimal
                    && !polynomials.contains(m)
                {
                    polynomials.push(m.clone());
                }
            }
            let d = certify_divisors(
                ctx,
                s,
                curve,
                normal,
                &path.remainder,
                &path.residues.denominator,
                target,
                &image,
                Candidates::Polynomials(&polynomials),
            )?;
            (d, end)
        }
    };
    let checked = check_residue_divisors(ctx, s, curve, &divisors)?;
    let c = Context {
        s,
        curve,
        proof,
        divisors: &divisors,
        checked: &checked,
    };
    let preferred = match end {
        LogOutcome::Refuted(i, _) | LogOutcome::NonTorsion(i, _) => *i,
        LogOutcome::Complete { .. } => return fail(FAIL, "a non-torsion path"),
    };
    let mut order: Vec<usize> = (0..checked.divisors.len()).collect();
    if preferred < order.len() {
        order.retain(|i| *i != preferred);
        order.insert(0, preferred);
    }
    let mut found = None;
    let mut first_error = None;
    for &index in &order {
        if checked.divisors[index].iter().all(|k| k.is_zero()) {
            continue;
        }
        let route = match prefer {
            Prefer::Primes => two_primes(ctx, &c, index, end).or_else(|_| lift(ctx, &c, index, end)),
            Prefer::Bound => bound(ctx, &c, index, 24),
            Prefer::Lift => lift(ctx, &c, index, end),
            Prefer::Coleman => coleman(ctx, &c, index, 24),
            Prefer::Default => lift_from_coleman(ctx, &c, index)
                .or_else(|_| two_primes(ctx, &c, index, end))
                .or_else(|_| lift(ctx, &c, index, end)),
        };
        match route {
            Ok(route) => {
                found = Some((index, route));
                break;
            }
            Err(e) => {
                first_error.get_or_insert(e);
            }
        }
    }
    let Some((index, route)) = found else {
        return Err(first_error.unwrap_or_else(|| crate::execution::Error {
            code: Code::Unsupported,
            reason: "no route proves a residue divisor non-torsion".into(),
        }));
    };
    Ok(NonTorsion {
        field_part: path.field_part.clone(),
        divisors,
        index,
        route,
    })
}

#[cfg(test)]
mod tests;
