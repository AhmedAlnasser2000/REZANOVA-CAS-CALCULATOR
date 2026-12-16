// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G15a's round trips over G13's vectors (owner decision 3 of 2026-12-13): every answer Rust gives that G15a
//! proves (elementary, a nonzero holomorphic remainder, an infinity obstruction) is proved, exported (checked against
//! its problem), encoded, replayed with every producer refused and re-encoded to the same bytes; the same bytes are
//! refused for another problem, and a forged copy of each proof is refused. Non-torsion answers are proved since
//! G15c (two primes from G13's refuting screen).

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;

use crate::alg_basis::Scope;
use crate::alg_certificate::{AlgebraicProof, ProofAnswer, Reason, problem, prove};
use crate::alg_decision::{Decision, decide};
use crate::alg_geometry::curve_geometry;
use crate::alg_infinity::reducer;
use crate::contract::json::{self, Value};
use crate::execution::{Ctx, Limits, Res};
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
    /// Elementary answers proved (kind 11).
    pub elementary: usize,
    /// Holomorphic remainders proved (kind 12).
    pub holomorphic: usize,
    /// Infinity obstructions proved (kind 12).
    pub infinity: usize,
    /// Non-torsion answers proved (kind 12, G15c).
    pub non_torsion: usize,
    /// Vectors where Rust gives no answer (a stop on a limit).
    pub no_answer: usize,
    /// Forged copies and wrong problems refused.
    pub refused: usize,
    /// The bytes of every proof.
    pub bytes: usize,
    /// The largest proof.
    pub largest: usize,
    /// Irreducible images certified by degree patterns, by large-prime witnesses, by the full certificate.
    pub irreducibility: [usize; 3],
}

impl Tally {
    /// `elementary holomorphic infinity non-torsion`, the counts `records-digest.txt` pins.
    pub fn summary(&self) -> String {
        format!(
            "{} {} {} {}",
            self.elementary, self.holomorphic, self.infinity, self.non_torsion
        )
    }
}

fn limits() -> Ctx {
    Ctx::new(Limits {
        work: 20_000_000_000,
        allocation: 1_000_000_000_000,
    })
}

/// A copy the checker must refuse: the field part moved by x (another derivative), or the obstruction's witness
/// zeroed.
fn forged(c: &mut Ctx, proof: &AlgebraicProof) -> Res<AlgebraicProof> {
    let mut out = proof.clone();
    let k = proof.tower.top();
    let qr = crate::alg_model::qx_ring()?;
    let xn = qr.x(c)?;
    let e = crate::alg_model::qx_value(c, proof.tower.base(), &xn, &qr.one())?;
    let x = k.base(c, e)?;
    match &mut out.answer {
        ProofAnswer::Elementary(p) | ProofAnswer::NotElementary(_, Reason::Holomorphic(p)) => {
            p.field_part = k.add(c, &p.field_part, &x)?;
        }
        ProofAnswer::NotElementary(_, Reason::Infinity(o)) => {
            let zero = proof.constants.field.top().zero();
            o.witness.iter_mut().for_each(|w| *w = zero.clone());
        }
        ProofAnswer::NotElementary(_, Reason::NonTorsion(nt)) => {
            nt.field_part = k.add(c, &nt.field_part, &x)?;
        }
    }
    Ok(out)
}

/// One vector's round trip; its kind, or `None` without an answer.
fn round_trip(v: &Value, cache: &mut Cache, tally: &mut Tally) -> Res<()> {
    with_curve(v, Scope::Outside, cache, &mut |s, curve, _| {
        let c = &mut limits();
        let Ok(geometry) = curve_geometry(c, s, curve) else {
            tally.no_answer += 1;
            return Ok(());
        };
        let r = reducer(c, s, curve, &geometry)?;
        let input = native(c, &s.owner, field(v, "input")?)?;
        let Ok(decision) = decide(c, s, curve, &geometry, &r, &input) else {
            tally.no_answer += 1;
            return Ok(());
        };
        match &decision.decision {
            Decision::NonTorsion(_) => tally.non_torsion += 1,
            Decision::Holomorphic(..) => tally.holomorphic += 1,
            Decision::Infinity(_) => tally.infinity += 1,
            _ => tally.elementary += 1,
        }
        let proof = prove(c, s, curve, &geometry, &r, &input, &decision.decision)?;
        let counts = crate::alg_certificate::irreducibility_counts(c, &proof)?;
        for (t, n) in tally.irreducibility.iter_mut().zip(counts) {
            *t += n;
        }
        let question = problem(&proof);
        let bytes = export_algebraic(c, &question, &proof)?;
        tally.bytes += bytes.len();
        tally.largest = tally.largest.max(bytes.len());
        let back = replay_algebraic(&mut limits(), &question, &bytes, DEFAULT_BOUNDS)?;
        crate::execution::demand(
            encode_algebraic(c, &back)? == bytes,
            crate::execution::Code::VerificationFailed,
            "a replayed proof re-encodes to its bytes",
        )?;
        let mut other = question.clone();
        other.input = s.owner.add(c, &input, &s.owner.one())?;
        crate::execution::demand(
            replay_algebraic(&mut limits(), &other, &bytes, DEFAULT_BOUNDS).is_err(),
            crate::execution::Code::VerificationFailed,
            "a proof refused for another problem",
        )?;
        let forged = forged(c, &proof)?;
        let forged = encode_algebraic(c, &forged)?;
        crate::execution::demand(
            replay_algebraic(&mut limits(), &question, &forged, DEFAULT_BOUNDS).is_err(),
            crate::execution::Code::VerificationFailed,
            "a forged proof refused",
        )?;
        tally.refused += 2;
        Ok(())
    })
}

/// Each distinct vector's proof (its case name, problem and bytes), for timing replay alone.
pub fn proofs_port4_g15a(
    text: &str,
) -> R<alloc::vec::Vec<(String, crate::alg_certificate::AlgebraicProblem, alloc::vec::Vec<u8>)>> {
    let mut out = alloc::vec::Vec::new();
    let mut cache = Cache::default();
    let mut seen = BTreeMap::new();
    for line in text.lines() {
        let v = json::parse(line, BOUNDS).map_err(|e| format!("{e}"))?;
        let key = format!(
            "{}|{}",
            crate::harness::port4_g8::text(field(&v, "tower").map_err(|e| e.reason)?),
            crate::harness::port4_g8::text(field(&v, "input").map_err(|e| e.reason)?)
        );
        if seen.insert(key, ()).is_some() {
            continue;
        }
        let case = String::from(text_of(&v, "case").unwrap_or(""));
        with_curve(&v, Scope::Outside, &mut cache, &mut |s, curve, _| {
            let c = &mut limits();
            let geometry = curve_geometry(c, s, curve)?;
            let r = reducer(c, s, curve, &geometry)?;
            let input = native(c, &s.owner, field(&v, "input")?)?;
            let decision = decide(c, s, curve, &geometry, &r, &input)?;
            let proof = prove(c, s, curve, &geometry, &r, &input, &decision.decision)?;
            let question = problem(&proof);
            let bytes = export_algebraic(c, &question, &proof)?;
            out.push((case.clone(), question, bytes));
            Ok(())
        })
        .map_err(|e| format!("{e:?}"))?;
    }
    Ok(out)
}

/// Round-trips every vector of a G13 file; the tally, or the first failure.
pub fn replay_port4_g15a(text: &str) -> R<Tally> {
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
