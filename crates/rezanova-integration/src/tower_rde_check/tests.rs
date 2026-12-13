// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::tower::Level;
use crate::tower_rde_solve::{
    bound_degree, solve_compact_limited, solve_compact_parametric, solve_homogeneous, solve_limited, solve_parametric,
    solve_polynomial,
};

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

/// Q(x)(t1)…: each level `log` of the previous generator (log x first), or `exp` of x.
fn tower(c: &mut Ctx, kinds: &[Kind]) -> Tower {
    let mut t = Tower { levels: Vec::new() };
    for (i, kind) in kinds.iter().enumerate() {
        let base = i + 1;
        let (argument, rule) = match kind {
            Kind::Logarithmic => {
                let g = t.generator(c, base).unwrap();
                let dg = t.derive(c, base, &g).unwrap();
                let rule = t.div(c, base, &dg, &g).unwrap();
                (g, rule)
            }
            Kind::Exponential => {
                let x = t.generator(c, 1).unwrap();
                let x = t.embed(c, 1, base, &x).unwrap();
                (x, t.one(base))
            }
        };
        t.levels.push(Level {
            kind: *kind,
            argument,
            rule,
            logarithm: *kind == Kind::Logarithmic,
        });
    }
    Tower::new(c, t.levels).unwrap()
}

/// (f = t2/(x·t1), g = 1/t2) over log x, log log x.
fn two_logs(c: &mut Ctx, t3: &Tower) -> (Element, Element) {
    let x = t3.generator(c, 1).unwrap();
    let x3 = t3.embed(c, 1, 3, &x).unwrap();
    let g1 = t3.generator(c, 2).unwrap();
    let g13 = t3.embed(c, 2, 3, &g1).unwrap();
    let g2 = t3.generator(c, 3).unwrap();
    let xg = t3.mul(c, 3, &x3, &g13).unwrap();
    (t3.div(c, 3, &g2, &xg).unwrap(), t3.inverse(c, 3, &g2).unwrap())
}

#[test]
fn recursive_answers_check_without_producers() {
    let mut c = ctx();
    let t = tower(&mut c, &[Kind::Logarithmic]);
    let t3 = tower(&mut c, &[Kind::Logarithmic, Kind::Logarithmic]);
    let te = tower(&mut c, &[Kind::Exponential]);
    let tm = tower(&mut c, &[Kind::Logarithmic, Kind::Exponential]);
    // Limited integration over log x (exact and compact), and over log x, log log x.
    let g = t.generator(&mut c, 2).unwrap();
    let x = t.generator(&mut c, 1).unwrap();
    let x2 = t.embed(&mut c, 1, 2, &x).unwrap();
    let f = t.div(&mut c, 2, &g, &x2).unwrap();
    let li = t.inverse(&mut c, 2, &g).unwrap();
    let mut limited = Vec::new();
    for (f, gens) in [(f.clone(), vec![]), (li.clone(), vec![]), (f.clone(), vec![f.clone()])] {
        let l = (*solve_limited(&mut c, &t, 2, &f, &gens).unwrap()).clone();
        limited.push((t.clone(), 2, f.clone(), gens.clone(), l));
        let l = solve_compact_limited(&mut c, &t, 2, &f, &gens).unwrap();
        limited.push((t.clone(), 2, f, gens, l));
    }
    let (f3, g3) = two_logs(&mut c, &t3);
    for f in [f3, g3] {
        let l = (*solve_limited(&mut c, &t3, 3, &f, &[]).unwrap()).clone();
        limited.push((t3.clone(), 3, f, vec![], l));
    }
    // Exponential RDEs: y′ + y = θ (exact and compact), the homogeneous y′ − y = 0, and over log x then e^x.
    let one = te.one(2);
    let theta = te.generator(&mut c, 2).unwrap();
    let p = solve_parametric(&mut c, &te, 2, &one, &theta, &[]).unwrap();
    let pc = solve_compact_parametric(&mut c, &te, 2, &one, &theta, &[]).unwrap();
    let minus = te.neg(&mut c, 2, &one).unwrap();
    let hm = solve_homogeneous(&mut c, &te, 2, &minus, &[]).unwrap();
    let th = tm.generator(&mut c, 3).unwrap();
    let l2 = tm.generator(&mut c, 2).unwrap();
    let lx = tm.embed(&mut c, 2, 3, &l2).unwrap();
    let mixed_b = tm.mul(&mut c, 3, &th, &lx).unwrap();
    let mixed_a = tm.one(3);
    let pm = solve_parametric(&mut c, &tm, 3, &mixed_a, &mixed_b, &[]).unwrap();
    // A degree bound and polynomial solutions over log x.
    let r = level_ring(&t, 2).unwrap();
    let (pone, pzero) = (r.one(), r.zero());
    let t2p = r.make(&mut c, vec![t.zero(1), t.zero(1), t.one(1)]).unwrap();
    let d = bound_degree(&mut c, &t, 2, &pone, &pzero, core::slice::from_ref(&t2p)).unwrap();
    let ps = solve_polynomial(
        &mut c,
        &t,
        2,
        &pone,
        &pzero,
        core::slice::from_ref(&t2p),
        d.bound as i64,
    )
    .unwrap();
    c.forbid_producers();
    for (tw, h, f, gens, l) in &limited {
        verify_limited(&mut c, tw, *h, f, gens, l).unwrap();
    }
    verify_parametric(&mut c, &te, 2, (&one, &theta, &[]), &p).unwrap();
    verify_parametric(&mut c, &te, 2, (&one, &theta, &[]), &pc).unwrap();
    verify_homogeneous(&mut c, &te, 2, &minus, &[], &hm).unwrap();
    verify_parametric(&mut c, &tm, 3, (&mixed_a, &mixed_b, &[]), &pm).unwrap();
    verify_degree(&mut c, &t, 2, (&pone, &pzero, core::slice::from_ref(&t2p)), &d).unwrap();
    let request = (&pone, &pzero, core::slice::from_ref(&t2p), d.bound as i64);
    verify_polynomial(&mut c, &t, 2, request, &ps).unwrap();
    assert!(solve_limited(&mut c, &t, 2, &f, &[]).is_err());
}

#[test]
fn tampered_recursive_evidence_is_refused() {
    let mut c = ctx();
    let t3 = tower(&mut c, &[Kind::Logarithmic, Kind::Logarithmic]);
    let (f, none) = two_logs(&mut c, &t3);
    let l = (*solve_limited(&mut c, &t3, 3, &f, &[]).unwrap()).clone();
    let ln = (*solve_limited(&mut c, &t3, 3, &none, &[]).unwrap()).clone();
    assert!(l.family.is_some() && ln.family.is_none());
    c.forbid_producers();
    verify_limited(&mut c, &t3, 3, &f, &[], &l).unwrap();
    verify_limited(&mut c, &t3, 3, &none, &[], &ln).unwrap();
    // An antiderivative claimed for 1/t2, and a wrong one for f.
    let mut bad = ln.clone();
    bad.family = l.family.clone();
    assert!(verify_limited(&mut c, &t3, 3, &none, &[], &bad).is_err());
    let mut bad = l.clone();
    if let Some(family) = bad.family.as_mut() {
        family.particular.value = t3.one(3);
    }
    assert!(verify_limited(&mut c, &t3, 3, &f, &[], &bad).is_err());
    // Deep inside the homogeneous family: its degree bound, its basis, its coefficient steps.
    let tamper = |c: &mut Ctx, change: &dyn Fn(&mut Homogeneous)| {
        let mut bad = l.clone();
        let mut rde = (*bad.rde).clone();
        let mut hom = (*rde.homogeneous).clone();
        change(&mut hom);
        rde.homogeneous = alloc::rc::Rc::new(hom);
        bad.rde = alloc::rc::Rc::new(rde);
        verify_limited(c, &t3, 3, &f, &[], &bad).is_err()
    };
    assert!(tamper(&mut c, &|h| {
        if let Some(d) = h.degree.as_mut() {
            d.bound += 1;
        }
    }));
    assert!(tamper(&mut c, &|h| h.basis.clear()));
    assert!(tamper(&mut c, &|h| {
        if let HomogeneousRoute::Recursive(red) = &mut h.route {
            let mut p = (*red.polynomial).clone();
            p.coefficients.clear();
            red.polynomial = alloc::rc::Rc::new(p);
        }
    }));
}
