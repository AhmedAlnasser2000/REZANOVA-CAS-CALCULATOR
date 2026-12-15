// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G15e's round trips over G13's vectors (owner decisions 35–41 of 2026-12-15): every non-torsion answer is
//! proved by route D (a certified nonzero Coleman integral at a degree-one Katz prime), exported (checked against its
//! problem), encoded, replayed with every producer refused and re-encoded to the same bytes; forged copies are refused:
//! the outside review's two (f + 1/r^(J₀+1), f + x^(p^M), the second natively only: p^M + 1 coefficients do not fit
//! WebAssembly's memory), B moved by p^(M−1), and a moved function altered.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec;

use rezanova_bigint::BigInt;

use crate::alg_basis::Scope;
use crate::alg_certificate::{AlgebraicProof, ProofAnswer, Reason, problem, prove_by};
use crate::alg_decision::{Decision, decide};
use crate::alg_geometry::curve_geometry;
use crate::alg_infinity::reducer;
use crate::alg_non_torsion::{Prefer, Route};
use crate::contract::json::{self, Value};
use crate::execution::{Code, Ctx, Limits, Res, demand, fail};
use crate::field::Ring;
use crate::harness::R;
use crate::harness::port4_g2a::{BOUNDS, text_of};
use crate::harness::port4_g9::codec::native;
use crate::harness::port4_g9::{Cache, field, with_curve};
use crate::proof::DEFAULT_BOUNDS;
use crate::proof::algebraic::{encode_algebraic, export_algebraic, replay_algebraic};

/// What the round trips saw.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    /// Non-torsion answers.
    pub problems: usize,
    /// Proofs by route D.
    pub coleman: usize,
    /// The primes used.
    pub primes: alloc::vec::Vec<u64>,
    /// The bytes of every proof.
    pub bytes: usize,
    /// Work units: the decisions, and route D's producer.
    pub work: (u64, u64),
    /// Other decisions (elementary, holomorphic, …): count and work units.
    pub others: (usize, u64),
    /// Production proofs by route C at route D's prime with N = #J(F_p), at the predicted level.
    pub predicted: usize,
    /// Their levels.
    pub levels: alloc::vec::Vec<u32>,
    /// Residue pairings equal to route D's first digit (L59's cross-check).
    pub pairings: usize,
}

impl Tally {
    /// `problems coleman predicted pairings`, the counts `records-digest.txt` pins.
    pub fn summary(&self) -> String {
        format!(
            "{} {} {} {}",
            self.problems, self.coleman, self.predicted, self.pairings
        )
    }
}

fn limits() -> Ctx {
    Ctx::new(Limits {
        work: 200_000_000_000,
        allocation: 4_000_000_000_000,
    })
}

/// The forged copies the checker must refuse (module docs).
fn forged(proof: &AlgebraicProof) -> vec::Vec<AlgebraicProof> {
    let mut out = vec::Vec::new();
    let ProofAnswer::NotElementary(_, Reason::NonTorsion(nt)) = &proof.answer else {
        return out;
    };
    let Route::Coleman(d) = &nt.route else {
        return out;
    };
    let p = BigInt::from(d.prime.prime);
    let n = d.f[0].first().map_or(0, |l| l.len());
    let pc = p.pow(d.scale as u64);
    let set = |proof: &AlgebraicProof, edit: &dyn Fn(&mut crate::alg_route_d::RouteD)| {
        let mut f = proof.clone();
        if let ProofAnswer::NotElementary(_, Reason::NonTorsion(nt)) = &mut f.answer
            && let Route::Coleman(d) = &mut nt.route
        {
            edit(d);
        }
        f
    };
    // f₀ + 1/r^(J₀+1): a new top pole level with p^c on η₀.
    out.push(set(proof, &|d| {
        let mut level = vec![vec![]; n];
        level[0] = vec![pc.clone()];
        d.f[0].push(level);
    }));
    // f₀ + x^(p^M): invisible to d modulo p^M, refused by the precision bound. Natively only: its p^M + 1
    // coefficients (≈ 10⁷ at 5¹⁰) do not fit WebAssembly's memory, and the refusal does not depend on the target.
    #[cfg(not(target_arch = "wasm32"))]
    out.push(set(proof, &|d| {
        let e = p.pow(d.level as u64).to_u64().unwrap_or(1 << 20) as usize;
        let mut cs = vec![BigInt::ZERO; e + 1];
        cs[e] = pc.clone();
        let row = &mut d.f[0][0][0];
        if row.len() < cs.len() {
            row.resize(cs.len(), BigInt::ZERO);
        }
        row[e] = &row[e] + &cs[e];
    }));
    // B moved by p^(M−1).
    out.push(set(proof, &|d| {
        let m = p.pow(d.level as u64);
        d.a[0][0] = (&d.a[0][0] + &p.pow(d.level as u64 - 1)).div_rem_euclid(&m).1;
    }));
    // A moved function altered.
    out.push(set(proof, &|d| {
        if let Some(c) = d.moving.components.first_mut()
            && let Some(v) = c.vector.first_mut()
        {
            *v = crate::algebraic::Alg::Base(crate::rational::Rational::integer(BigInt::from(1u64)));
        }
    }));
    out
}

fn round_trip(v: &Value, cache: &mut Cache, tally: &mut Tally) -> Res<()> {
    with_curve(v, Scope::Outside, cache, &mut |s, curve, _| {
        let c = &mut limits();
        let Ok(geometry) = curve_geometry(c, s, curve) else {
            return Ok(());
        };
        let r = reducer(c, s, curve, &geometry)?;
        let input = native(c, &s.owner, field(v, "input")?)?;
        let before = c.usage().work;
        let Ok(decision) = decide(c, s, curve, &geometry, &r, &input) else {
            return Ok(());
        };
        if !matches!(decision.decision, Decision::NonTorsion(_)) {
            tally.others.0 += 1;
            tally.others.1 += c.usage().work - before;
            return Ok(());
        }
        let decided = c.usage().work;
        tally.problems += 1;
        let proof = prove_by(c, s, curve, &geometry, &r, &input, &decision.decision, Prefer::Coleman)?;
        tally.work.0 += decided - before;
        tally.work.1 += c.usage().work - decided;
        let ProofAnswer::NotElementary(_, Reason::NonTorsion(nt)) = &proof.answer else {
            return fail(Code::VerificationFailed, "a non-torsion proof");
        };
        let Route::Coleman(d) = &nt.route else {
            return fail(Code::VerificationFailed, "route D");
        };
        tally.coleman += 1;
        tally.primes.push(d.prime.prime);
        let question = problem(&proof);
        let bytes = export_algebraic(c, &question, &proof)?;
        tally.bytes += bytes.len();
        let back = replay_algebraic(&mut limits(), &question, &bytes, DEFAULT_BOUNDS)?;
        demand(
            encode_algebraic(c, &back)? == bytes,
            Code::VerificationFailed,
            "a replayed proof re-encodes to its bytes",
        )?;
        // The production default: route C at route D's prime, N = #J(F_p), at the predicted level.
        let out = crate::alg_route_d::evaluate(
            &mut limits(),
            &crate::alg_route_c::Setting {
                s,
                curve,
                proof: match &proof.answer {
                    ProofAnswer::NotElementary(cp, _) => cp,
                    ProofAnswer::Elementary(_) => return fail(Code::VerificationFailed, "a curve proof"),
                },
            },
            &crate::alg_route_c::Divisor {
                normal: &nt.divisors.normal,
                splitting: &nt.divisors.splitting,
                image: &nt.divisors.image,
                components: &crate::alg_residue_divisors::check_residue_divisors(c, s, curve, &nt.divisors)?.components,
                counts: &crate::alg_residue_divisors::check_residue_divisors(c, s, curve, &nt.divisors)?.divisors
                    [nt.index],
            },
            d,
        )?;
        let main = prove_by(c, s, curve, &geometry, &r, &input, &decision.decision, Prefer::Default)?;
        let ProofAnswer::NotElementary(_, Reason::NonTorsion(mt)) = &main.answer else {
            return fail(Code::VerificationFailed, "a non-torsion proof");
        };
        let Route::Lift(l) = &mt.route else {
            return fail(Code::VerificationFailed, "route C by default");
        };
        demand(
            l.prime.prime == d.prime.prime && Some(l.lift.level) == out.level,
            Code::VerificationFailed,
            "route C at route D's prime and predicted level",
        )?;
        tally.predicted += 1;
        tally.levels.push(l.lift.level);
        pairing_matches(c, s, curve, &proof, nt, d, l, &out)?;
        tally.pairings += 1;
        let mq = problem(&main);
        let mbytes = export_algebraic(c, &mq, &main)?;
        let mback = replay_algebraic(&mut limits(), &mq, &mbytes, DEFAULT_BOUNDS)?;
        demand(
            encode_algebraic(c, &mback)? == mbytes,
            Code::VerificationFailed,
            "a replayed default proof re-encodes to its bytes",
        )?;
        for (k, f) in forged(&proof).iter().enumerate() {
            let forged = encode_algebraic(c, f)?;
            if replay_algebraic(&mut limits(), &question, &forged, DEFAULT_BOUNDS).is_ok() {
                return fail(Code::VerificationFailed, &format!("forged route D {k} accepted"));
            }
        }
        Ok(())
    })
}

/// L59's cross-check: route C's residue pairing at its level equals p^(−(r−1))·∫_([F − D₀]) ω modulo p for route D's
/// certified form, [F − D₀] = ±N·n·D (the chain's sign from its coefficients).
#[allow(clippy::too_many_arguments)]
fn pairing_matches(
    c: &mut Ctx,
    s: &crate::alg_curve::CurveSetting<'_>,
    curve: &crate::alg_curve::AlgebraicCurve,
    proof: &AlgebraicProof,
    nt: &crate::alg_non_torsion::NonTorsion,
    d: &crate::alg_route_d::RouteD,
    l: &crate::alg_route_c::LiftProof,
    out: &crate::alg_route_d::Outcome,
) -> Res<()> {
    let ProofAnswer::NotElementary(cp, _) = &proof.answer else {
        return fail(Code::VerificationFailed, "a curve proof");
    };
    let checked = crate::alg_residue_divisors::check_residue_divisors(c, s, curve, &nt.divisors)?;
    let st = crate::alg_route_c::Setting { s, curve, proof: cp };
    let div = crate::alg_route_c::Divisor {
        normal: &nt.divisors.normal,
        splitting: &nt.divisors.splitting,
        image: &nt.divisors.image,
        components: &checked.components,
        counts: &checked.divisors[nt.index],
    };
    let red = crate::alg_katz::reduce_curve(c, s, curve, cp, div.normal, div.splitting, div.image, &l.prime)?;
    let lm = crate::alg_lift_curve::level_map(c, &red.reducer, div.image, &l.lift)?;
    let lc = crate::alg_lift_curve::lift_curve(c, s, curve, div.normal, &lm)?;
    let Some(last) = l.steps.last() else {
        return fail(Code::VerificationFailed, "a chain");
    };
    let cl = crate::alg_pairing::class(c, &lc, l.r0, &last.data.result, &l.end.f0)?;
    let (rbar, forms) = crate::alg_route_d::holomorphic_reduced(c, &st, &div, d)?;
    let v = crate::alg_pairing::pair(c, &cl, &rbar, &forms[d.form])?;
    // The chain's coefficients: 0 the origin, the points, then −(a + b) per add-flip.
    let k = div.components.len();
    let mut values: alloc::vec::Vec<alloc::vec::Vec<BigInt>> = alloc::vec![alloc::vec![BigInt::ZERO; k]];
    for pt in &l.points {
        let mut e = alloc::vec![BigInt::ZERO; k];
        e[pt.component] = BigInt::from(1u64);
        values.push(e);
    }
    for st in &l.steps {
        let e = (0..k).map(|i| -(&values[st.left][i] + &values[st.right][i])).collect();
        values.push(e);
    }
    let final_ = values.last().expect("a value");
    let Some(i) = div.counts.iter().position(|x| !x.is_zero()) else {
        return fail(Code::VerificationFailed, "a nonzero divisor");
    };
    let sign = if (final_[i].is_negative()) == (div.counts[i].is_negative()) {
        1i64
    } else {
        -1
    };
    let Some(nj) = &out.jacobian else {
        return fail(Code::VerificationFailed, "#J(F_p)");
    };
    // ∫ in route D's field: integral·sign·|N|·n, divided by p^(r−1).
    let pf = &out.integrals[d.form];
    let gr = crate::gr::Gr::new(c, &red.reducer.prime, &red.reducer.field, 40, &l.lift.phi)?;
    let field = crate::alg_padic::PaField::new(gr, 40);
    let u = field.gr.from_poly(c, &pf.u.0[..1])?;
    let x = field.make(c, pf.e, u)?;
    let factor = BigInt::from(sign) * nj.abs() * BigInt::from(lc.n as u64);
    let fa = field.of_integer(c, &factor)?;
    let y = field.mul(c, &x, &fa)?;
    let r = l.lift.level as i64;
    demand(
        field.valuation(&y) == Some(r - 1),
        Code::VerificationFailed,
        "the integral's valuation r − 1",
    )?;
    let digit = field.gr.reduce(c, &y.u)?;
    demand(
        digit == v,
        Code::VerificationFailed,
        &format!("the pairing {v:?} equals route D's digit {digit:?}"),
    )
}

/// Round-trips every distinct non-torsion problem of a G13 file by route D; the tally, or the first failure.
pub fn replay_port4_g15e(text: &str) -> R<Tally> {
    let mut tally = Tally::default();
    let mut cache = Cache::default();
    let mut seen = BTreeMap::new();
    for (number, line) in text.lines().enumerate() {
        let v = json::parse(line, BOUNDS).map_err(|e| format!("vector {}: {e}", number + 1))?;
        let key = format!(
            "{}|{}",
            crate::harness::port4_g8::text(field(&v, "tower").map_err(|e| e.reason)?),
            crate::harness::port4_g8::text(field(&v, "input").map_err(|e| e.reason)?)
        );
        if seen.insert(key, ()).is_some() {
            continue;
        }
        round_trip(&v, &mut cache, &mut tally)
            .map_err(|e| format!("vector {} ({}): {e}", number + 1, text_of(&v, "k").unwrap_or("?")))?;
    }
    Ok(tally)
}
