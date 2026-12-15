// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G15c's round trips over G13's vectors (owner decisions 19–24 of 2026-12-14): every non-torsion answer is
//! proved by each route that applies (two primes from G13's refuting screen; the torsion bound in genus one over a
//! field of degree at most three), exported (checked against its problem), encoded, replayed with every producer
//! refused and re-encoded to the same bytes; a forged copy (N·D̄ claimed at another multiple) is refused.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;

use crate::alg_basis::Scope;
use crate::alg_certificate::{AlgebraicProof, ProofAnswer, Reason, problem, prove_by};
use crate::alg_decision::{Decision, decide};
use crate::alg_geometry::curve_geometry;
use crate::alg_infinity::reducer;
use crate::alg_non_torsion::{Prefer, Route};
use crate::contract::json::{self, Value};
use crate::execution::{Code, Ctx, Limits, Res, demand};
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
    /// Proofs by two primes.
    pub primes: usize,
    /// Proofs by the torsion bound.
    pub bound: usize,
    /// Steps of every chain.
    pub steps: usize,
    /// The bytes of every proof.
    pub bytes: usize,
}

impl Tally {
    /// `problems primes bound`, the counts `records-digest.txt` pins.
    pub fn summary(&self) -> String {
        format!("{} {} {}", self.problems, self.primes, self.bound)
    }
}

fn limits() -> Ctx {
    Ctx::new(Limits {
        work: 20_000_000_000,
        allocation: 1_000_000_000_000,
    })
}

fn steps(proof: &AlgebraicProof) -> usize {
    let ProofAnswer::NotElementary(_, Reason::NonTorsion(nt)) = &proof.answer else {
        return 0;
    };
    let count = |p: &crate::alg_non_torsion::PrimeProof| {
        p.chain
            .ideals
            .iter()
            .filter(|i| matches!(i.source, crate::alg_fq_class::Source::Step { .. }))
            .count()
    };
    match &nt.route {
        Route::Primes(a, b) => count(a) + count(b),
        Route::Bound(a) => count(a),
        Route::Lift(l) => l.steps.len(),
        Route::Coleman(_) => 0,
    }
}

/// A copy the checker must refuse: route A with its primes swapped (principal where it is not); route B claiming
/// N·D̄ principal through a nonzero vector the evaluation matrix does not kill.
fn forged(proof: &AlgebraicProof) -> AlgebraicProof {
    let mut out = proof.clone();
    if let ProofAnswer::NotElementary(_, Reason::NonTorsion(nt)) = &mut out.answer {
        match &mut nt.route {
            Route::Primes(a, b) => core::mem::swap(a, b),
            Route::Bound(a) => {
                if let crate::alg_fq_class::End::Empty { inverse, .. } = &a.chain.end
                    && let Some(row) = inverse.first()
                {
                    a.chain.end = crate::alg_fq_class::End::Principal(row.clone());
                }
            }
            Route::Lift(l) => l.end.lambda.iter_mut().for_each(|v| *v = crate::fq::FqE::W(0)),
            Route::Coleman(d) => d.form = usize::MAX,
        }
    }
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
        let Ok(decision) = decide(c, s, curve, &geometry, &r, &input) else {
            return Ok(());
        };
        if !matches!(decision.decision, Decision::NonTorsion(_)) {
            return Ok(());
        }
        tally.problems += 1;
        for prefer in [Prefer::Primes, Prefer::Bound] {
            let proof = match prove_by(c, s, curve, &geometry, &r, &input, &decision.decision, prefer) {
                Ok(p) => p,
                Err(_) if prefer == Prefer::Bound => continue,
                Err(e) => return Err(e),
            };
            let ProofAnswer::NotElementary(_, Reason::NonTorsion(nt)) = &proof.answer else {
                return crate::execution::fail(Code::VerificationFailed, "a non-torsion proof");
            };
            match (&nt.route, prefer) {
                (Route::Primes(..), Prefer::Primes) => tally.primes += 1,
                (Route::Bound(_), _) => tally.bound += 1,
                _ => return crate::execution::fail(Code::VerificationFailed, "the preferred route"),
            }
            tally.steps += steps(&proof);
            let question = problem(&proof);
            let bytes = export_algebraic(c, &question, &proof)?;
            tally.bytes += bytes.len();
            let back = replay_algebraic(&mut limits(), &question, &bytes, DEFAULT_BOUNDS)?;
            demand(
                encode_algebraic(c, &back)? == bytes,
                Code::VerificationFailed,
                "a replayed proof re-encodes to its bytes",
            )?;
            let forged = encode_algebraic(c, &forged(&proof))?;
            demand(
                replay_algebraic(&mut limits(), &question, &forged, DEFAULT_BOUNDS).is_err(),
                Code::VerificationFailed,
                "a forged chain refused",
            )?;
        }
        Ok(())
    })
}

/// Round-trips every distinct non-torsion problem of a G13 file; the tally, or the first failure.
pub fn replay_port4_g15c(text: &str) -> R<Tally> {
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
