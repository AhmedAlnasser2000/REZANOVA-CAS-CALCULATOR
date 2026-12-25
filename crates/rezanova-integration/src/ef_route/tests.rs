// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use alloc::vec;

use super::*;
use crate::execution::Limits;
use crate::field::Ring;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 44,
        allocation: 1 << 44,
    })
}

fn replay() -> Ctx {
    let mut c = ctx();
    c.forbid_producers();
    c
}

/// (x² − c)²·(x − 1) over Q(c)(√c), with the tower.
fn fixture(c: &mut Ctx) -> (AlgebraicTower<SymbolicConstants>, P) {
    let mut t = AlgebraicTower::new(SymbolicConstants::new(1).unwrap());
    let s = t.base().symbol(c, 0).unwrap();
    let k0 = t.field(0).unwrap();
    let neg_s = t.base().neg(c, &s).unwrap();
    let cs = vec![Alg::Base(neg_s), k0.zero(), k0.one()];
    let relation = t.ring(0, "a").unwrap().make(c, cs).unwrap();
    crate::alg_factor::extend(c, &mut t, "a", relation).unwrap();
    let k = t.field(1).unwrap();
    let r = t.ring(1, "x").unwrap();
    let sc = k.base(c, s).unwrap();
    let neg_sc = k.neg(c, &sc).unwrap();
    let quadratic = r.make(c, vec![neg_sc, k.zero(), k.one()]).unwrap();
    let one = k.one();
    let neg_one = k.neg(c, &one).unwrap();
    let linear = r.make(c, vec![neg_one, k.one()]).unwrap();
    let square = r.mul(c, &quadratic, &quadratic).unwrap();
    let f = r.mul(c, &square, &linear).unwrap();
    (t, f)
}

fn multiplicities(f: &ConstantsFactorization) -> Vec<(isize, u64)> {
    let mut out: Vec<(isize, u64)> = f.factors.iter().map(|(g, m)| (g.degree(), *m)).collect();
    out.sort_unstable();
    out
}

#[test]
fn square_free_parts_by_efactor() {
    let c = &mut ctx();
    let (t, f) = fixture(c);
    let result = factor_over_constants(c, &t, 1, &f).unwrap().expect("a factorization");
    assert_eq!(multiplicities(&result), vec![(1, 1), (1, 2), (1, 2)]);
    assert!(matches!(
        result.parts[..],
        [PartEvidence::Linear, PartEvidence::Efactor(_)]
    ));
    verify_over_constants(&mut replay(), &t.field(1).unwrap(), &f, &result).unwrap();
}

#[test]
fn a_part_through_trager_when_efactor_is_off() {
    let c = &mut ctx();
    let (t, f) = fixture(c);
    let with = factor_over_constants(c, &t, 1, &f).unwrap().unwrap();
    FORCE_NORMS.with(|f| f.set(true));
    let without = factor_over_constants(c, &t, 1, &f);
    FORCE_NORMS.with(|f| f.set(false));
    let without = without.unwrap().unwrap();
    assert!(matches!(
        without.parts[..],
        [PartEvidence::Linear, PartEvidence::Norms(_)]
    ));
    verify_over_constants(&mut replay(), &t.field(1).unwrap(), &f, &without).unwrap();
    for pair in &with.factors {
        assert!(without.factors.contains(pair), "the same factors by both routes");
    }
}

#[test]
fn tampered_factorizations_are_refused() {
    let c = &mut ctx();
    let (t, f) = fixture(c);
    let good = factor_over_constants(c, &t, 1, &f).unwrap().unwrap();
    let k = t.field(1).unwrap();
    let mut wrong = good.clone();
    wrong.factors[1].1 = 1;
    assert!(verify_over_constants(&mut replay(), &k, &f, &wrong).is_err());
    let mut swapped = good.clone();
    swapped.parts.swap(0, 1);
    assert!(verify_over_constants(&mut replay(), &k, &f, &swapped).is_err());
    // Yun's certificate: a witness prime that is not prime.
    let mut yun = good.clone();
    if let Some(w) = &mut yun.square_free.witness {
        w.prime = 4;
    }
    assert!(yun.square_free.witness.is_some());
    assert!(verify_over_constants(&mut replay(), &k, &f, &yun).is_err());
}

/// The entry's certificate on the proof wire: read back, re-encoded the same, and replayed without producers.
fn round_trip(c: &mut Ctx, t: &AlgebraicTower<SymbolicConstants>, f: &P, result: &ConstantsFactorization) {
    use crate::proof::ef_wire::{constants_factorization, read_constants_factorization};
    let node = constants_factorization(result).unwrap();
    let back = read_constants_factorization(c, t, 1, &node).unwrap();
    assert_eq!(constants_factorization(&back).unwrap(), node);
    verify_over_constants(&mut replay(), &t.field(1).unwrap(), f, &back).unwrap();
}

#[test]
fn both_routes_survive_the_proof_wire() {
    let c = &mut ctx();
    let (t, f) = fixture(c);
    let with = factor_over_constants(c, &t, 1, &f).unwrap().unwrap();
    round_trip(c, &t, &f, &with);
    FORCE_NORMS.with(|f| f.set(true));
    let without = factor_over_constants(c, &t, 1, &f);
    FORCE_NORMS.with(|f| f.set(false));
    round_trip(c, &t, &f, &without.unwrap().unwrap());
}
