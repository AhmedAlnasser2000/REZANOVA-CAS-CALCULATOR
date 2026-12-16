// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G15d's round trips over G13's vectors (owner decisions 26–33 of 2026-12-14): every non-torsion answer is
//! proved by route C (one Katz prime modulo 𝔭^r, Khuri-Makdisi subspaces over GR(p^r, f)), exported (checked against
//! its problem), encoded, replayed with every producer refused and re-encoded to the same bytes; forged copies (λ set
//! to zero; an add-flip's result moved by p^(r−1)) are refused.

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
use crate::execution::{Code, Ctx, Limits, Res, demand, fail};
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
    /// Proofs by route C.
    pub lifts: usize,
    /// The highest level used.
    pub level: u32,
    /// Add-flips of every chain.
    pub steps: usize,
    /// The bytes of every proof.
    pub bytes: usize,
}

impl Tally {
    /// `problems lifts`, the counts `records-digest.txt` pins.
    pub fn summary(&self) -> String {
        format!("{} {}", self.problems, self.lifts)
    }
}

fn limits() -> Ctx {
    Ctx::new(Limits {
        work: 20_000_000_000,
        allocation: 1_000_000_000_000,
    })
}

/// The forged copies the checker must refuse.
fn forged(proof: &AlgebraicProof) -> [AlgebraicProof; 2] {
    let mut zero = proof.clone();
    let mut moved = proof.clone();
    if let ProofAnswer::NotElementary(_, Reason::NonTorsion(nt)) = &mut zero.answer
        && let Route::Lift(l) = &mut nt.route
    {
        l.end.lambda.iter_mut().for_each(|v| *v = crate::fq::FqE::W(0));
    }
    if let ProofAnswer::NotElementary(_, Reason::NonTorsion(nt)) = &mut moved.answer
        && let Route::Lift(l) = &mut nt.route
        && let Some(step) = l.steps.last_mut()
        && let Some(row) = step.data.result.block.first_mut()
        && let Some(e) = row.first_mut()
    {
        // + p^(r−1) in the first coordinate (reduced again modulo p^r).
        let p = rezanova_bigint::BigInt::from(l.prime.prime);
        let m = p.pow(l.lift.level as u64);
        let shift = p.pow(l.lift.level as u64 - 1);
        e.0[0] = (&e.0[0] + &shift).div_rem_euclid(&m).1;
    }
    [zero, moved]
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
        let proof = prove_by(c, s, curve, &geometry, &r, &input, &decision.decision, Prefer::Lift)?;
        let ProofAnswer::NotElementary(_, Reason::NonTorsion(nt)) = &proof.answer else {
            return fail(Code::VerificationFailed, "a non-torsion proof");
        };
        let Route::Lift(l) = &nt.route else {
            return fail(Code::VerificationFailed, "route C");
        };
        tally.lifts += 1;
        tally.level = tally.level.max(l.lift.level);
        tally.steps += l.steps.len();
        let question = problem(&proof);
        let bytes = export_algebraic(c, &question, &proof)?;
        tally.bytes += bytes.len();
        let back = replay_algebraic(&mut limits(), &question, &bytes, DEFAULT_BOUNDS)?;
        demand(
            encode_algebraic(c, &back)? == bytes,
            Code::VerificationFailed,
            "a replayed proof re-encodes to its bytes",
        )?;
        for f in forged(&proof) {
            let forged = encode_algebraic(c, &f)?;
            demand(
                replay_algebraic(&mut limits(), &question, &forged, DEFAULT_BOUNDS).is_err(),
                Code::VerificationFailed,
                "a forged route C refused",
            )?;
        }
        Ok(())
    })
}

/// Round-trips every distinct non-torsion problem of a G13 file by route C; the tally, or the first failure.
pub fn replay_port4_g15d(text: &str) -> R<Tally> {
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
