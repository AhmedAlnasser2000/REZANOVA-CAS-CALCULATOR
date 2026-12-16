// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G15b's round trips over G13's vectors (owner decisions 11–18 of 2026-12-13/14): every problem whose decision
//! reaches the residues (elementary with logarithms, a holomorphic remainder, a non-torsion divisor) has its residue
//! divisors certified, checked with every producer refused, encoded as a piece, decoded, checked again with every
//! producer refused and re-encoded to the same bytes; a forged copy and another remainder are refused.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;

use crate::alg_basis::Scope;
use crate::alg_decision::{Decision, decide};
use crate::alg_geometry::curve_geometry;
use crate::alg_infinity::reducer;
use crate::alg_residue_divisors::{certify_residue_divisors, check_residue_divisors};
use crate::contract::json::{self, Value};
use crate::execution::{Code, Ctx, Limits, Res, demand};
use crate::field::{RationalField, Ring};
use crate::harness::R;
use crate::harness::port4_g2a::{BOUNDS, text_of};
use crate::harness::port4_g9::codec::native;
use crate::harness::port4_g9::{Cache, field, with_curve};
use crate::proof::DEFAULT_BOUNDS;
use crate::proof::residues::{decode_residue_divisors, encode_residue_divisors};
use crate::rational::Rational;

/// What the round trips saw.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    /// Problems whose residue divisors were certified.
    pub problems: usize,
    /// Their components.
    pub components: usize,
    /// Their divisors.
    pub divisors: usize,
    /// Components at ramified places (Kummer–Dedekind) among them.
    pub ramified: usize,
    /// Problems without residues (genus zero, an infinity obstruction) or without an answer.
    pub other: usize,
    /// The bytes of every piece.
    pub bytes: usize,
}

impl Tally {
    /// `problems components divisors`, the counts `records-digest.txt` pins.
    pub fn summary(&self) -> String {
        format!("{} {} {}", self.problems, self.components, self.divisors)
    }
}

fn limits() -> Ctx {
    Ctx::new(Limits {
        work: 20_000_000_000,
        allocation: 1_000_000_000_000,
    })
}

fn round_trip(v: &Value, cache: &mut Cache, tally: &mut Tally) -> Res<()> {
    with_curve(v, Scope::Outside, cache, &mut |s, curve, _| {
        let c = &mut limits();
        let Ok(geometry) = curve_geometry(c, s, curve) else {
            tally.other += 1;
            return Ok(());
        };
        let red = reducer(c, s, curve, &geometry)?;
        let input = native(c, &s.owner, field(v, "input")?)?;
        let Ok(decision) = decide(c, s, curve, &geometry, &red, &input) else {
            tally.other += 1;
            return Ok(());
        };
        let path = match &decision.decision {
            Decision::Elementary(p, _) | Decision::Holomorphic(p, ..) | Decision::NonTorsion(p) => p,
            _ => {
                tally.other += 1;
                return Ok(());
            }
        };
        let Some((split, _, _)) = path.split_route() else {
            tally.other += 1;
            return Ok(());
        };
        let target = &split.splitting.target;
        let gamma = s.c.generator(c)?;
        let image = split.splitting.embedding.map(c, &s.c, &target.top(), &gamma)?;
        let cert = certify_residue_divisors(
            c,
            s,
            curve,
            &red.normal,
            &path.remainder,
            &path.residues.denominator,
            target,
            &image,
            &split.values,
        )?;
        let replay = &mut limits();
        replay.forbid_producers();
        let checked = check_residue_divisors(replay, s, curve, &cert)?;
        let bytes = encode_residue_divisors(c, &cert)?;
        let replay = &mut limits();
        replay.forbid_producers();
        let back = decode_residue_divisors(replay, s.owner.tower, s.constants_tower(), &bytes, DEFAULT_BOUNDS)?;
        let again = check_residue_divisors(replay, s, curve, &back)?;
        demand(
            again.divisors == checked.divisors && encode_residue_divisors(c, &back)? == bytes,
            Code::VerificationFailed,
            "a replayed piece re-encodes to its bytes",
        )?;
        let mut forged = back.clone();
        if let Some(row) = forged.coordinates.first_mut()
            && let Some(x) = row.first_mut()
        {
            *x = RationalField.add(c, x, &Rational::integer(rezanova_bigint::BigInt::from(1u64)))?;
            demand(
                check_residue_divisors(&mut limits(), s, curve, &forged).is_err(),
                Code::VerificationFailed,
                "a forged piece refused",
            )?;
        }
        let mut other = back.clone();
        other.remainder = s.owner.add(c, &other.remainder, &s.owner.one())?;
        demand(
            check_residue_divisors(&mut limits(), s, curve, &other).is_err(),
            Code::VerificationFailed,
            "a piece refused for another remainder",
        )?;
        tally.problems += 1;
        tally.components += checked.components.len();
        tally.divisors += checked.divisors.len();
        tally.ramified += cert.finite_primes.iter().map(|p| p.places.len()).sum::<usize>()
            + cert.infinity_prime.as_ref().map_or(0, |p| p.places.len());
        tally.bytes += bytes.len();
        Ok(())
    })
}

/// Round-trips every distinct problem of a G13 file; the tally, or the first failure.
pub fn replay_port4_g15b(text: &str) -> R<Tally> {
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
