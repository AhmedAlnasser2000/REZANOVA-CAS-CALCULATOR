// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! A test curve shared by the reduced-curve modules' tests: y² = x³ + 3 over F_7 (genus 1, 13 points over F_7),
//! with its finite order F_7[x][y] and its order at infinity spanned by 1 and w = y/x² (w² = u(1 + 3u³), u = 1/x).

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Ctx, Limits};
use crate::field::Ring;
use crate::fq::{Fq, FqE};
use crate::fq_lattice::{FqFraction, lattice};
use crate::poly::{Poly, PolyRing};
use crate::reduced_curve::{CurveAlgebra, CurveView, chart_field, construct_order};
use crate::reduced_model::{CurveModel, construct_model};
use crate::reduced_normality::certify_maximality;

pub(crate) fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 44,
        allocation: 1 << 44,
    })
}

pub(crate) fn poly(c: &mut Ctx, r: &PolyRing<Fq>, v: &[u64]) -> Poly<FqE> {
    r.make(c, v.iter().map(|x| FqE::W(*x)).collect()).unwrap()
}

/// The model of y² = x³ + 3 over F_7.
pub(crate) fn elliptic(c: &mut Ctx) -> CurveModel {
    let k = Fq::prime(c, &BigInt::from(7u64)).unwrap();
    let x = chart_field(&k, "x").unwrap();
    let u = chart_field(&k, "u").unwrap();
    let ring = PolyRing::new(x.clone(), "y").unwrap();
    let f = poly(c, &x.ring, &[3, 0, 0, 1]);
    let one = x.ring.one();
    let f = x.make(c, &f, &one).unwrap();
    let minus = x.neg(c, &f).unwrap();
    let relation = ring.make(c, vec![minus, x.zero(), x.one()]).unwrap();
    let algebra = CurveAlgebra::new(k.clone(), x.clone(), ring, relation).unwrap();
    let identity = |f: &crate::fq_lattice::FqFrac| -> Vec<Vec<FqFraction>> {
        vec![vec![f.one(), f.zero()], vec![f.zero(), f.one()]]
    };
    let fl = lattice(c, &x, &identity(&x), 2).unwrap();
    let u2 = poly(c, &u.ring, &[0, 0, 1]);
    let uone = u.ring.one();
    let u2 = u.make(c, &u2, &uone).unwrap();
    let il = lattice(c, &u, &vec![vec![u.one(), u.zero()], vec![u.zero(), u2]], 2).unwrap();
    let finite = construct_order(c, &algebra, false, &x, &fl).unwrap();
    let infinity = construct_order(c, &algebra, true, &u, &il).unwrap();
    let fm = certify_maximality(c, &algebra, &finite).unwrap();
    let im = certify_maximality(c, &algebra, &infinity).unwrap();
    construct_model(c, &algebra, &finite, &infinity, fm, im).unwrap()
}

/// The curve of [`elliptic`].
pub(crate) fn view(c: &mut Ctx) -> CurveView {
    elliptic(c).view
}

/// The model of y² = h(x) over a finite field of odd characteristic, h square-free with coefficients given as
/// integers (constant first): the finite order F_q[x][y] and the order at infinity spanned by 1 and y/x^k,
/// k = ⌈deg h/2⌉ (whose square u^{2k}·h(1/u) is a polynomial in u = 1/x).
pub(crate) fn hyperelliptic(c: &mut Ctx, k: &Fq, h: &[i64]) -> CurveModel {
    let x = chart_field(k, "x").unwrap();
    let u = chart_field(k, "u").unwrap();
    let ring = PolyRing::new(x.clone(), "y").unwrap();
    let values: Vec<FqE> = h.iter().map(|n| k.of_integer(c, &BigInt::from(*n)).unwrap()).collect();
    let f = x.ring.make(c, values).unwrap();
    let half = (f.degree() as usize).div_ceil(2);
    let one = x.ring.one();
    let f = x.make(c, &f, &one).unwrap();
    let minus = x.neg(c, &f).unwrap();
    let relation = ring.make(c, vec![minus, x.zero(), x.one()]).unwrap();
    let algebra = CurveAlgebra::new(k.clone(), x.clone(), ring, relation).unwrap();
    let fl = lattice(c, &x, &vec![vec![x.one(), x.zero()], vec![x.zero(), x.one()]], 2).unwrap();
    let power = u.ring.monomial(c, k.one(), half).unwrap();
    let uone = u.ring.one();
    let power = u.make(c, &power, &uone).unwrap();
    let il = lattice(c, &u, &vec![vec![u.one(), u.zero()], vec![u.zero(), power]], 2).unwrap();
    let finite = construct_order(c, &algebra, false, &x, &fl).unwrap();
    let infinity = construct_order(c, &algebra, true, &u, &il).unwrap();
    let fm = certify_maximality(c, &algebra, &finite).unwrap();
    let im = certify_maximality(c, &algebra, &infinity).unwrap();
    construct_model(c, &algebra, &finite, &infinity, fm, im).unwrap()
}
