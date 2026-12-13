// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::admission::Qx;
use crate::execution::Limits;
use crate::field::{Field, RationalField, Ring};
use crate::hyper_decision::{HyperResult, integrate_hyperexponential};
use crate::log_admission::build_logarithm;
use crate::log_decision::log_candidate;
use crate::poly::PolyRing;
use crate::primitive::FormalDomain;
use crate::rational::Rational;
use crate::rational_function::FractionField;
use crate::tower_admission::{Admission, admit_structured};
use crate::tower_decision::integrate_transcendental;
use crate::tower_decision_check::{compact_elementary, compact_negative};
use alloc::boxed::Box;
use rezanova_bigint::BigInt;

use super::super::tree::TREE_BOUNDS;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn q(c: &mut Ctx, k: &Qx, num: &[i64], den: &[i64]) -> QxElement {
    let p = |c: &mut Ctx, cs: &[i64]| {
        k.ring
            .make(c, cs.iter().map(|&n| Rational::integer(BigInt::from(n))).collect())
            .unwrap()
    };
    let (n, d) = (p(c, num), p(c, den));
    k.make(c, &n, &d).unwrap()
}

/// Q(x)(log x)(e^x) and the integrands 1/(x·log x) (elementary) and 1/log x (not), over the top field.
fn tower_proofs(c: &mut Ctx) -> Vec<(TowerProblem, TowerProof)> {
    let k = qx().unwrap();
    let x = q(c, &k, &[0, 1], &[1]);
    let log = build_logarithm(c, &k, "t1", &x).unwrap().unwrap();
    let l = CertifiedTower::first_level(c, FirstLevel::Logarithmic(log.admission)).unwrap();
    let t = l.tower().clone();
    let bx = t.generator(c, 1).unwrap();
    let bx = t.embed(c, 1, 2, &bx).unwrap();
    let Admission::Admitted(top, _) = admit_structured(c, &l, Construction::Exponential(bx)).unwrap() else {
        panic!("e^x is admitted over Q(x)(log x)")
    };
    let tt = top.tower().clone();
    let g = tt.generator(c, 2).unwrap();
    let g3 = tt.embed(c, 2, 3, &g).unwrap();
    let x3 = tt.generator(c, 1).unwrap();
    let x3 = tt.embed(c, 1, 3, &x3).unwrap();
    let xg = tt.mul(c, 3, &x3, &g3).unwrap();
    let mut out = Vec::new();
    for input in [tt.inverse(c, 3, &xg).unwrap(), tt.inverse(c, 3, &g3).unwrap()] {
        let d = integrate_transcendental(c, &top, &input).unwrap();
        let answer = if d.top().unwrap().kind == DecisionKind::Elementary {
            TowerAnswer::Elementary(Box::new(compact_elementary(c, &top, &d).unwrap()))
        } else {
            TowerAnswer::NonElementary(compact_negative(c, &top, &d).unwrap())
        };
        let problem = TowerProblem {
            constructions: constructions(c, &top).unwrap(),
            input: input.clone(),
        };
        out.push((
            problem,
            TowerProof {
                tower: top.clone(),
                input,
                answer,
            },
        ));
    }
    out
}

#[test]
fn tower_proofs_replay_and_bind_to_their_problem() {
    let c = &mut ctx();
    let proofs = tower_proofs(c);
    let kinds: Vec<u64> = proofs
        .iter()
        .map(|(problem, proof)| {
            let bytes = export_tower(c, problem, proof).unwrap();
            assert_eq!(replay_tower(&mut ctx(), problem, &bytes, TREE_BOUNDS).unwrap(), *proof);
            tree::kind_of(c, &bytes, TREE_BOUNDS).unwrap()
        })
        .collect();
    assert_eq!(kinds, [KIND_TOWER_ELEMENTARY, KIND_TOWER_NONELEMENTARY]);
    // Each proof belongs to its own integrand, and to its own tower.
    let (a, b) = (&proofs[0], &proofs[1]);
    let bytes = encode_tower(c, &a.1).unwrap();
    let e = replay_tower(&mut ctx(), &b.0, &bytes, TREE_BOUNDS).unwrap_err();
    assert_eq!(e.code, Code::VerificationFailed);
    let mut other = a.0.clone();
    other.constructions.swap(0, 1);
    assert!(replay_tower(&mut ctx(), &other, &bytes, TREE_BOUNDS).is_err());
    other.constructions.truncate(1);
    assert!(replay_tower(&mut ctx(), &other, &bytes, TREE_BOUNDS).is_err());
}

#[test]
fn damaged_tower_proofs_are_refused_without_panicking() {
    let c = &mut ctx();
    for (problem, proof) in tower_proofs(c) {
        let bytes = encode_tower(c, &proof).unwrap();
        // Truncations and appended bytes.
        for cut in [0, 4, 6, bytes.len() / 2, bytes.len() - 1] {
            assert!(replay_tower(&mut ctx(), &problem, &bytes[..cut], TREE_BOUNDS).is_err());
        }
        let mut longer = bytes.clone();
        longer.push(0);
        assert!(replay_tower(&mut ctx(), &problem, &longer, TREE_BOUNDS).is_err());
        // Every byte changed in turn (three ways): refused, or else a proof of the same problem that re-encodes to the
        // changed bytes.
        let mut refused = 0;
        for i in 0..bytes.len() {
            for delta in [1u8, 0x80, 0xff] {
                let mut changed = bytes.clone();
                changed[i] = changed[i].wrapping_add(delta);
                match replay_tower(&mut ctx(), &problem, &changed, TREE_BOUNDS) {
                    Err(_) => refused += 1,
                    Ok(p) => assert_eq!(encode_tower(&mut ctx(), &p).unwrap(), changed),
                }
            }
        }
        assert!(refused > 0);
        // Another kind's header.
        let mut kind = bytes.clone();
        kind[5] = if kind[5] == KIND_TOWER_ELEMENTARY as u8 { 6 } else { 5 };
        assert!(replay_tower(&mut ctx(), &problem, &kind, TREE_BOUNDS).is_err());
        assert!(decode_log(&mut ctx(), &bytes, TREE_BOUNDS).is_err());
        assert!(decode_hyper(&mut ctx(), &bytes, TREE_BOUNDS).is_err());
    }
}

#[test]
fn replay_runs_no_producer() {
    let c = &mut ctx();
    let (problem, proof) = tower_proofs(c).remove(0);
    let bytes = encode_tower(c, &proof).unwrap();
    let mut v = ctx();
    replay_tower(&mut v, &problem, &bytes, TREE_BOUNDS).unwrap();
    // The context stays in replay mode: a producer is refused.
    assert!(integrate_transcendental(&mut v, &proof.tower, &problem.input).is_err());
}

#[test]
fn logarithmic_proofs_replay_and_bind() {
    let c = &mut ctx();
    let k: Qx = FractionField::new(PolyRing::new(RationalField, "x").unwrap());
    let x = q(c, &k, &[0, 1], &[1]);
    let log = build_logarithm(c, &k, "t", &x).unwrap().unwrap();
    let o = FormalDomain::new("x").unwrap();
    let t = log.generator(c).unwrap();
    // 1/log x (no elementary antiderivative) and 1/(x·log x) = (log log x)′.
    let inv_t = log.field.inverse(c, &t).unwrap();
    let ex = log.field.embed(c, x.clone()).unwrap();
    let xt = log.field.mul(c, &ex, &t).unwrap();
    let inv_xt = log.field.inverse(c, &xt).unwrap();
    let mut kinds = Vec::new();
    for input in [inv_t, inv_xt] {
        let candidate = log_candidate(c, &o, &log, &input).unwrap();
        let problem = LogProblem {
            argument: x.clone(),
            input: input.clone(),
        };
        let proof = LogProof {
            field: log.clone(),
            input,
            candidate,
        };
        let bytes = export_log(c, &problem, &proof).unwrap();
        assert_eq!(replay_log(&mut ctx(), &problem, &bytes, TREE_BOUNDS).unwrap(), proof);
        kinds.push(tree::kind_of(c, &bytes, TREE_BOUNDS).unwrap());
        // Another argument: log(2x).
        let other = LogProblem {
            argument: q(c, &k, &[0, 2], &[1]),
            input: problem.input.clone(),
        };
        assert!(replay_log(&mut ctx(), &other, &bytes, TREE_BOUNDS).is_err());
    }
    assert_eq!(kinds, [KIND_LOG_NONELEMENTARY, KIND_LOG_ELEMENTARY]);
}

#[test]
fn hyperexponential_proofs_replay_and_bind() {
    let c = &mut ctx();
    let k = qx().unwrap();
    let r = q(c, &k, &[0, 1], &[1]);
    let mut kinds = Vec::new();
    // x·e^x (elementary) and e^x/x (not).
    for b in [q(c, &k, &[0, 1], &[1]), q(c, &k, &[1], &[0, 1])] {
        let HyperResult::Decided(d) = integrate_hyperexponential(c, &k, &b, &r).unwrap() else {
            panic!("x is not constant")
        };
        let problem = HyperProblem {
            coefficient: b,
            exponent: r.clone(),
        };
        let proof = HyperProof {
            problem: problem.clone(),
            decision: *d,
        };
        let bytes = export_hyper(c, &proof).unwrap();
        assert_eq!(replay_hyper(&mut ctx(), &problem, &bytes, TREE_BOUNDS).unwrap(), proof);
        kinds.push(tree::kind_of(c, &bytes, TREE_BOUNDS).unwrap());
        let other = HyperProblem {
            coefficient: q(c, &k, &[2], &[1]),
            exponent: r.clone(),
        };
        assert!(replay_hyper(&mut ctx(), &other, &bytes, TREE_BOUNDS).is_err());
    }
    assert_eq!(kinds, [KIND_HYPER_ELEMENTARY, KIND_HYPER_NONELEMENTARY]);
}

#[test]
fn a_hyperexponential_alias_must_be_its_power_of_t() {
    // ∫ x·e^x proved with e^x's alias replaced by t² throughout (alias, integrand, antiderivative): consistent, but
    // about x·e^{2x}, so refused.
    let c = &mut ctx();
    let k = qx().unwrap();
    let (b, r) = (q(c, &k, &[0, 1], &[1]), q(c, &k, &[0, 1], &[1]));
    let HyperResult::Decided(d) = integrate_hyperexponential(c, &k, &b, &r).unwrap() else {
        panic!("x is not constant")
    };
    let mut bad = (*d).clone();
    let field = bad.field.field.clone();
    let t = field.generator(c).unwrap();
    let t2 = field.mul(c, &t, &t).unwrap();
    bad.alias = t2.clone();
    bad.field.aliases[0] = t2.clone();
    let eb = field.embed(c, b.clone()).unwrap();
    bad.integrand = field.mul(c, &eb, &t2).unwrap();
    bad.primitive = None;
    bad.certificate = None;
    let e = verify_hyperexponential(c, &k, &b, &r, &bad).unwrap_err();
    assert_eq!(
        (e.code, e.reason.as_str()),
        (Code::VerificationFailed, "hyperexponential alias power")
    );
}
