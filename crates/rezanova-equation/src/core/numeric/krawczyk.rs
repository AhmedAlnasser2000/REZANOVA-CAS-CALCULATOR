// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The Krawczyk test for square systems (port of `core/numeric/krawczyk.ts`, W0C-1 PORT4). For F = (f₁ … fₙ) in
//! x₁ … xₙ on a bounded box X where every kernel of F is defined and continuously differentiable (`domain_needs`),
//! with m the midpoint, J(X) the certified ranges of the Jacobian over X and Y any real matrix,
//!
//!   K(X) = m − Y·F(m) + (I − Y·J(X))·(X − m).
//!
//! Every solution of F = 0 in X lies in K(X) (mean-value theorem); so K(X) ∩ X = ∅ proves X holds none, and
//! K(X) ⊂ int X proves X holds exactly one (Krawczyk, Moore; Y is then nonsingular and x ↦ x − Y·F(x) contracts X
//! into itself). Y is a floating-point approximate inverse of the midpoint Jacobian, converted exactly: it only makes
//! the test likely to succeed, never makes it true. All interval arithmetic is rational, rounded outward.
//!
//! Isolated points are refined here for `enclose` (TypeScript installs the refiner with `setPointRefiner`).

use std::cmp::Ordering;
use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{Rational, r_compare, r_subtract, rational};
use crate::core::composition::derivative::derivative;
use crate::core::composition::range::{XRange, range_over_box};
use crate::core::execution::{Code, EqError, Res};
use crate::core::numeric::interval::{
    Iv, approximate_inverse, from_double, from_range, identity_minus, iv_add, iv_intersect, iv_mat_vec, iv_mid, iv_sub,
    mat_vec, point, strictly_inside, to_double, to_range,
};
use crate::core::numeric::isolated::{Need, domain_needs};
use crate::core::representation::enclosure::{Enclosed, enclose};
use crate::core::representation::expression::{ExprId, ExpressionStore, Node, PointBound, point_variable};

fn fail<T>(reason: &'static str) -> Res<T> {
    Err(EqError {
        code: Code::VerificationFailed,
        reason,
    })
}

/// A square system with its Jacobian and the kernel conditions of its equations.
#[derive(Clone, Debug)]
pub struct SquareSystem {
    /// The equations (each = 0).
    pub fs: Vec<ExprId>,
    /// The unknowns.
    pub vars: Vec<String>,
    /// ∂fᵢ/∂xⱼ.
    pub jacobian: Vec<Vec<ExprId>>,
    /// Where the kernels are defined.
    pub needs: Vec<Need>,
}

/// The system with its Jacobian, or `None` when some partial derivative is outside the vocabulary (`squareSystem`).
pub fn square_system(store: &mut ExpressionStore, fs: &[ExprId], vars: &[String]) -> Res<Option<SquareSystem>> {
    let mut jacobian = Vec::with_capacity(fs.len());
    for &f in fs {
        let mut row = Vec::with_capacity(vars.len());
        for v in vars {
            match derivative(store, f, v)? {
                Some(d) => row.push(d),
                None => return Ok(None),
            }
        }
        jacobian.push(row);
    }
    let names: Vec<&str> = vars.iter().map(String::as_str).collect();
    let mut needs = Vec::new();
    for &f in fs {
        needs.extend(domain_needs(store, f, &names)?);
    }
    Ok(Some(SquareSystem {
        fs: fs.to_vec(),
        vars: vars.to_vec(),
        jacobian,
        needs,
    }))
}

/// The outcome of one Krawczyk step.
#[derive(Clone, Debug)]
pub enum KrawczykResult {
    /// Exactly one solution, in this box (K(X)).
    Unique(Vec<Iv>),
    /// No solution in X.
    None,
    /// Undecided; every solution lies in this box (K(X) ∩ X, or X itself).
    Unknown(Vec<Iv>),
}

/// Working precision for a box: well below its narrowest side (`bitsFor`).
pub fn bits_for(bx: &[Iv]) -> u64 {
    let mut k: i64 = 0;
    for b in bx {
        let num = &(&b.hi.num * &b.lo.den) - &(&b.lo.num * &b.hi.den);
        let den = &b.hi.den * &b.lo.den;
        if !num.is_positive() {
            continue;
        }
        k = k.max(den.bit_len() as i64 - num.bit_len() as i64);
    }
    (64i64.max(k + 48)) as u64
}

/// The box as ranges by variable (`boxMap`).
pub fn box_map(vars: &[String], bx: &[Iv]) -> BTreeMap<String, XRange> {
    vars.iter().cloned().zip(bx.iter().map(to_range)).collect()
}

/// Whether every kernel is defined on the box: `Some(true)`, `Some(false)` (undefined throughout for some kernel)
/// or `None` (`definedOn`).
pub fn defined_on(store: &mut ExpressionStore, sys: &SquareSystem, bx: &[Iv], bits: u64) -> Res<Option<bool>> {
    let map = box_map(&sys.vars, bx);
    let mut all = true;
    for n in &sys.needs {
        let r = range_over_box(store, n.arg, &map, bits)?;
        match n.test(&mut store.ctx, &r)? {
            Some(false) => return Ok(Some(false)),
            None => all = false,
            Some(true) => {}
        }
    }
    Ok(if all { Some(true) } else { None })
}

/// One Krawczyk step on a bounded box (`krawczyk`).
pub fn krawczyk(store: &mut ExpressionStore, sys: &SquareSystem, x: &[Iv], bits: u64) -> Res<KrawczykResult> {
    let n = sys.vars.len();
    store.ctx.tick(1)?;
    match defined_on(store, sys, x, bits)? {
        Some(false) => return Ok(KrawczykResult::None),
        None => return Ok(KrawczykResult::Unknown(x.to_vec())),
        Some(true) => {}
    }
    let mut m = Vec::with_capacity(n);
    for b in x {
        m.push(iv_mid(&mut store.ctx, b)?);
    }
    let mut at = BTreeMap::new();
    for (i, v) in sys.vars.iter().enumerate() {
        let c = store.number(m[i].clone())?;
        at.insert(v.clone(), c);
    }
    let mut fm = Vec::with_capacity(n);
    for &f in &sys.fs {
        let s = store.substitute(f, &at)?;
        match enclose(store, s, bits)? {
            Enclosed::Bounds(e) => fm.push(Iv { lo: e.lo, hi: e.hi }),
            _ => return Ok(KrawczykResult::Unknown(x.to_vec())),
        }
    }
    let map = box_map(&sys.vars, x);
    let mut jm = Vec::with_capacity(n);
    for row in &sys.jacobian {
        let mut r = Vec::with_capacity(row.len());
        for &d in row {
            let range = range_over_box(store, d, &map, bits)?;
            match from_range(&range) {
                Some(iv) => r.push(iv),
                None => return Ok(KrawczykResult::Unknown(x.to_vec())),
            }
        }
        jm.push(r);
    }
    let mut mid = Vec::with_capacity(n);
    for row in &jm {
        let mut r = Vec::with_capacity(row.len());
        for c in row {
            r.push(to_double(&iv_mid(&mut store.ctx, c)?));
        }
        mid.push(r);
    }
    let Some(inv) = approximate_inverse(&mid) else {
        return Ok(KrawczykResult::Unknown(x.to_vec()));
    };
    let mut y = Vec::with_capacity(n);
    for row in &inv {
        let mut r = Vec::with_capacity(row.len());
        for &v in row {
            r.push(from_double(&mut store.ctx, v)?);
        }
        y.push(r);
    }
    let ctx = &mut store.ctx;
    let newton = mat_vec(ctx, &y, &fm, bits)?;
    let im = identity_minus(ctx, &y, &jm, bits)?;
    let mut dx = Vec::with_capacity(n);
    for (i, b) in x.iter().enumerate() {
        dx.push(iv_sub(ctx, b, &point(&m[i]), bits)?);
    }
    let spread = iv_mat_vec(ctx, &im, &dx, bits)?;
    let mut k = Vec::with_capacity(n);
    for i in 0..n {
        let s = iv_sub(ctx, &point(&m[i]), &newton[i], bits)?;
        k.push(iv_add(ctx, &s, &spread[i], bits)?);
    }
    let mut cut = Vec::with_capacity(n);
    for i in 0..n {
        match iv_intersect(ctx, &k[i], &x[i])? {
            Some(c) => cut.push(c),
            None => return Ok(KrawczykResult::None),
        }
    }
    for i in 0..n {
        if !strictly_inside(ctx, &k[i], &x[i])? {
            return Ok(KrawczykResult::Unknown(cut));
        }
    }
    Ok(KrawczykResult::Unique(k))
}

fn to_iv(b: &PointBound) -> Iv {
    Iv {
        lo: b.lo.clone(),
        hi: b.hi.clone(),
    }
}

/// Checks a point's certificate: the Krawczyk test proves exactly one solution of the system in the box
/// (`certifyPoint`).
pub fn certify_point(
    store: &mut ExpressionStore,
    system: &[ExprId],
    vars: &[String],
    bx: &[PointBound],
) -> Res<SquareSystem> {
    let Some(sys) = square_system(store, system, vars)? else {
        return fail("an expression of the system has no derivative here");
    };
    let b: Vec<Iv> = bx.iter().map(to_iv).collect();
    let bits = bits_for(&b);
    if !matches!(krawczyk(store, &sys, &b, bits)?, KrawczykResult::Unique(_)) {
        return fail("the Krawczyk test does not prove exactly one solution in the box");
    }
    Ok(sys)
}

/// A certified point's system and its current best box, shared by its coordinates.
#[derive(Clone, Debug)]
pub struct PointEntry {
    sys: SquareSystem,
    bx: Vec<Iv>,
}

/// The key TypeScript's cache uses: the system and the box.
pub fn point_key(system: &[ExprId], bx: &[PointBound]) -> String {
    let s: Vec<String> = system.iter().map(|e| e.0.to_string()).collect();
    let b: Vec<String> = bx
        .iter()
        .map(|p| format!("{}/{}:{}/{}", p.lo.num, p.lo.den, p.hi.num, p.hi.den))
        .collect();
    format!("{}|{}", s.join(","), b.join(","))
}

/// The point's current best box, refined until coordinate `index` is narrower than 2^−bits (`refinePointBox`).
pub fn refine_point_box(store: &mut ExpressionStore, id: ExprId, bits: u64) -> Res<Vec<Iv>> {
    let Node::IsolatedPoint { system, bounds, index } = store.node(id).clone() else {
        return fail("not an isolated point");
    };
    let key = point_key(&system, &bounds);
    let mut entry = match store.memo.points.get(&key) {
        Some(e) => e.clone(),
        None => {
            // The certificate first: refinement converges only on a box that provably holds exactly one solution.
            let vars: Vec<String> = (0..system.len()).map(point_variable).collect();
            let sys = certify_point(store, &system, &vars, &bounds)?;
            let e = PointEntry {
                sys,
                bx: bounds.iter().map(to_iv).collect(),
            };
            store.memo.points.insert(key.clone(), e.clone());
            e
        }
    };
    let target = rational(&mut store.ctx, BigInt::ONE, BigInt::ONE.shl(bits))?;
    let mut extra = 0u64;
    loop {
        let w = r_subtract(&mut store.ctx, &entry.bx[index].hi, &entry.bx[index].lo)?;
        if r_compare(&mut store.ctx, &w, &target)? != Ordering::Greater {
            break;
        }
        store.ctx.tick(1)?;
        let before = entry.bx.clone();
        let step = bits_for(&before).max(bits + 16) + extra;
        let after = match krawczyk(store, &entry.sys, &before, step)? {
            KrawczykResult::None => return fail("an isolated point lost its solution while refining"),
            KrawczykResult::Unique(k) => {
                let mut out = Vec::with_capacity(k.len());
                for (i, b) in k.iter().enumerate() {
                    out.push(iv_intersect(&mut store.ctx, b, &before[i])?.expect("K(X) meets X"));
                }
                out
            }
            KrawczykResult::Unknown(b) => b,
        };
        // Without progress, the rounding is too coarse for the box: work at higher precision.
        let mut progress = false;
        for (i, b) in after.iter().enumerate() {
            let wa = r_subtract(&mut store.ctx, &b.hi, &b.lo)?;
            let wb = r_subtract(&mut store.ctx, &before[i].hi, &before[i].lo)?;
            if r_compare(&mut store.ctx, &wa, &wb)? == Ordering::Less {
                progress = true;
                break;
            }
        }
        if !progress {
            extra += 32;
        }
        entry.bx = after;
        store.memo.points.insert(key.clone(), entry.clone());
    }
    Ok(entry.bx)
}

/// The refined enclosure of an isolated point's coordinate (TypeScript's installed `PointRefiner`).
pub fn refine_point(store: &mut ExpressionStore, id: ExprId, bits: u64) -> Res<(Rational, Rational)> {
    let Node::IsolatedPoint { index, .. } = store.node(id).clone() else {
        return fail("not an isolated point");
    };
    let b = refine_point_box(store, id, bits)?;
    Ok((b[index].lo.clone(), b[index].hi.clone()))
}
