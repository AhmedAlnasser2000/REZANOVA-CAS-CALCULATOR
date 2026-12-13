// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Exact identity tests and normal forms over kernels (port of `representation/kernel-identity.ts`).
//!
//! Every exponential e^q of a rational q becomes a power of ε = e^{1/M}, exponentials of other constants share a base
//! η when their arguments have a rational ratio, and every other atom (a function value, a constant, a fractional
//! power) is its own variable κᵢ. Both sides are then rational functions; numerators are reduced modulo the radical
//! relations κ^q = u^p of the principal roots κ = u^{p/q}, latest atom first. A zero remainder is an identity between
//! the actual values, so "true" is exact; anything else is None, never "false".

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{igcd, imul, iquot};
use crate::core::algebra::rational::{Rational, r_inverse, rational};
use crate::core::cad::recursive::{self, RPoly};
use crate::core::execution::{Ctx, Res};
use crate::core::insertion::InsertionMap;
use crate::core::parameters::mpoly::{self, MPoly};
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};

/// Whether a = b holds exactly (Some(true)), or None when the test cannot tell.
pub fn kernel_identity_holds(store: &mut ExpressionStore, a: ExprId, b: ExprId) -> Res<Option<bool>> {
    let k = kernelize(store, &[a, b])?;
    let f = mpoly::fraction_of(store, k.ids[0], &k.vars)?;
    let g = mpoly::fraction_of(store, k.ids[1], &k.vars)?;
    let (Some(f), Some(g)) = (f, g) else { return Ok(None) };
    let ctx = &mut store.ctx;
    let x = mpoly::multiply(ctx, &f.num, &g.den)?;
    let y = mpoly::multiply(ctx, &g.num, &f.den)?;
    let m = rational(ctx, BigInt::from(-1), BigInt::ONE)?;
    let y = mpoly::scale(ctx, &y, &m)?;
    let sum = mpoly::add(ctx, &x, &y)?;
    let d = k.reduce(ctx, &sum)?;
    Ok(if d.terms.is_empty() { Some(true) } else { None })
}

/// A certifier of a property of a number-only expression (nonzero, positive).
pub type Oracle<'a> = dyn FnMut(&mut ExpressionStore, ExprId) -> Res<bool> + 'a;

/// The same value as a reduced rational function of its kernels, rebuilt with the kernels put back (None when the
/// value is not a rational function of kernels). With a `nonzero` oracle, denominators are first rationalized over the
/// square-root kernels.
pub fn kernel_normal_form(
    store: &mut ExpressionStore,
    e: ExprId,
    mut nonzero: Option<&mut Oracle<'_>>,
) -> Res<Option<ExprId>> {
    let k = kernelize(store, &[e])?;
    let Some(f) = mpoly::fraction_of(store, k.ids[0], &k.vars)? else {
        return Ok(None);
    };
    let mut num = k.reduce(&mut store.ctx, &f.num)?;
    let mut den = k.reduce(&mut store.ctx, &f.den)?;
    if let Some(oracle) = nonzero.as_mut() {
        for rel in &k.relations {
            let parts = mpoly::coefficients_in(&den, rel.at);
            if rel.q != 2 || parts.len() != 2 {
                continue;
            }
            let ctx = &mut store.ctx;
            let mono = monomial(ctx, &k.vars, rel.at, 1)?;
            let p = mpoly::multiply(ctx, &parts[1], &mono)?;
            let m = rational(ctx, BigInt::from(-1), BigInt::ONE)?;
            let p = mpoly::scale(ctx, &p, &m)?;
            let cofactor = mpoly::add(ctx, &parts[0], &p)?;
            let x = mpoly::to_expression(store, &cofactor)?;
            let x = store.substitute(x, &k.back)?;
            if !oracle(store, x)? {
                continue;
            }
            let ctx = &mut store.ctx;
            let nm = mpoly::multiply(ctx, &num, &cofactor)?;
            num = k.reduce(ctx, &nm)?;
            let dm = mpoly::multiply(ctx, &den, &cofactor)?;
            den = k.reduce(ctx, &dm)?;
        }
    }
    if den.terms.is_empty() {
        return Ok(None);
    }
    if num.terms.is_empty() {
        return store.integer(0).map(Some);
    }
    let n = k.vars.len();
    let levels: Vec<usize> = (1..=n).collect();
    fn scale_of(ctx: &mut Ctx, p: &MPoly) -> Res<BigInt> {
        let mut s = BigInt::ONE;
        for c in p.terms.values() {
            let m = imul(ctx, &s, &c.den)?;
            let g = igcd(ctx, &s, &c.den)?;
            s = iquot(ctx, &m, &g)?;
        }
        Ok(s)
    }
    let ctx = &mut store.ctx;
    let big_n = recursive::from_mpoly(ctx, &num, &levels, n)?;
    let big_d = recursive::from_mpoly(ctx, &den, &levels, n)?;
    let big_g = recursive::gcd(ctx, &big_n, &big_d, n)?;
    let sd = scale_of(ctx, &den)?;
    let sn = scale_of(ctx, &num)?;
    let fr = rational(ctx, sd, sn)?;
    let factor = store.number(fr)?;
    let back = |store: &mut ExpressionStore, p: &RPoly| -> Res<ExprId> {
        let x = recursive::to_expression(store, p, n, &k.vars)?;
        store.substitute(x, &k.back)
    };
    let qn = recursive::divide(&mut store.ctx, &big_n, &big_g, n)?;
    let top = back(store, &qn)?;
    let qd = recursive::divide(&mut store.ctx, &big_d, &big_g, n)?;
    let bottom = back(store, &qd)?;
    let minus = store.integer(-1)?;
    let inv = store.pow(bottom, minus)?;
    store.mul(&[factor, top, inv]).map(Some)
}

/// A radical relation κ^q = U.
struct Relation {
    at: usize,
    q: u64,
    u: MPoly,
}

struct Kernels {
    ids: Vec<ExprId>,
    vars: Vec<String>,
    back: BTreeMap<String, ExprId>,
    relations: Vec<Relation>,
}

impl Kernels {
    /// `input` reduced modulo the radical relations: Σ cⱼ·κʲ becomes Σ cⱼ·κ^{j mod q}·U^{⌊j/q⌋}.
    fn reduce(&self, ctx: &mut Ctx, input: &MPoly) -> Res<MPoly> {
        let mut d = input.clone();
        for rel in &self.relations {
            ctx.tick(1)?;
            let coefficients = mpoly::coefficients_in(&d, rel.at);
            if coefficients.len() as u64 <= rel.q {
                continue;
            }
            let one = rational(ctx, BigInt::ONE, BigInt::ONE)?;
            let mut powers = vec![mpoly::constant(&self.vars, one)];
            let zero = rational(ctx, BigInt::ZERO, BigInt::ONE)?;
            let mut out = mpoly::constant(&self.vars, zero);
            for (j, c) in coefficients.iter().enumerate() {
                if c.terms.is_empty() {
                    continue;
                }
                let m = (j as u64 / rel.q) as usize;
                while powers.len() <= m {
                    let next = mpoly::multiply(ctx, &powers[powers.len() - 1], &rel.u)?;
                    powers.push(next);
                }
                let mono = monomial(ctx, &self.vars, rel.at, (j as u64 % rel.q) as i64)?;
                let x = mpoly::multiply(ctx, c, &mono)?;
                let x = mpoly::multiply(ctx, &x, &powers[m])?;
                out = mpoly::add(ctx, &out, &x)?;
            }
            d = out;
        }
        Ok(d)
    }
}

fn monomial(ctx: &mut Ctx, vars: &[String], at: usize, e: i64) -> Res<MPoly> {
    let mut terms = InsertionMap::new();
    let ex: Vec<i64> = (0..vars.len()).map(|i| if i == at { e } else { 0 }).collect();
    terms.insert(mpoly::key(&ex), rational(ctx, BigInt::ONE, BigInt::ONE)?);
    Ok(MPoly {
        vars: vars.to_vec(),
        terms,
    })
}

struct Group {
    base: ExprId,
    name: String,
    members: InsertionMap<ExprId, Rational>,
    m: BigInt,
}

fn lcm<'a>(ctx: &mut Ctx, qs: impl Iterator<Item = &'a Rational>) -> Res<BigInt> {
    let mut m = BigInt::ONE;
    for q in qs {
        let p = imul(ctx, &m, &q.den)?;
        let g = igcd(ctx, &m, &q.den)?;
        m = iquot(ctx, &p, &g)?;
    }
    Ok(m)
}

const EPS: &str = "ε";

struct Atoms {
    names: InsertionMap<ExprId, String>,
    radicals: Vec<(String, u64, ExprId)>,
}

fn kernelized(
    store: &mut ExpressionStore,
    e: ExprId,
    big_m: &BigInt,
    groups: &[Group],
    atoms: &mut Atoms,
) -> Res<ExprId> {
    let mut done: BTreeMap<ExprId, ExprId> = BTreeMap::new();
    for n in store.postorder(&[e])? {
        store.ctx.tick(1)?;
        let node = store.node(n).clone();
        let out = match &node {
            Node::Number(_) => n,
            Node::Add(args) => {
                let xs: Vec<ExprId> = args.iter().map(|c| done[c]).collect();
                store.add(&xs)?
            }
            Node::Mul(args) => {
                let xs: Vec<ExprId> = args.iter().map(|c| done[c]).collect();
                store.mul(&xs)?
            }
            Node::Pow { base, exponent } if store.number_value(*exponent).is_some_and(|v| v.den.is_one()) => {
                store.pow(done[base], *exponent)?
            }
            Node::Apply { func: Func::Exp, arg } if store.number_value(*arg).is_some() => {
                let q = store.number_value(*arg).cloned().expect("a number");
                let s = store.symbol(EPS)?;
                let p = imul(&mut store.ctx, &q.num, big_m)?;
                let k = iquot(&mut store.ctx, &p, &q.den)?;
                let ki = store.integer(k)?;
                store.pow(s, ki)?
            }
            _ => {
                if let Some(g) = groups.iter().find(|g| g.members.contains_key(&n)) {
                    let q = g.members.get(&n).cloned().expect("a member");
                    let s = store.symbol(&g.name)?;
                    let p = imul(&mut store.ctx, &q.num, &g.m)?;
                    let k = iquot(&mut store.ctx, &p, &q.den)?;
                    let ki = store.integer(k)?;
                    store.pow(s, ki)?
                } else {
                    if !atoms.names.contains_key(&n) {
                        let ex = match &node {
                            Node::Pow { exponent, .. } => store.number_value(*exponent).cloned(),
                            _ => None,
                        };
                        let base = match (&node, &ex) {
                            (Node::Pow { base, .. }, Some(x)) if x.den > BigInt::ONE && x.num.is_positive() => {
                                Some(kernelized(store, *base, big_m, groups, atoms)?)
                            }
                            _ => None,
                        };
                        let name = format!("κ{}", atoms.names.len() + 1);
                        atoms.names.insert(n, name.clone());
                        if matches!(
                            node,
                            Node::Constant(crate::core::representation::expression::Constant::I)
                        ) {
                            let m1 = store.integer(-1)?;
                            atoms.radicals.push((name.clone(), 2, m1));
                        }
                        if let (Some(b), Some(x)) = (base, &ex) {
                            let q = x.den.to_i64().unwrap_or(i64::MAX) as u64;
                            let p = store.integer(x.num.clone())?;
                            let power = store.pow(b, p)?;
                            atoms.radicals.push((name, q, power));
                        }
                    }
                    let name = atoms.names.get(&n).cloned().expect("an atom");
                    store.symbol(&name)?
                }
            }
        };
        done.insert(n, out);
    }
    Ok(done[&e])
}

fn kernelize(store: &mut ExpressionStore, exprs: &[ExprId]) -> Res<Kernels> {
    let mut exp_args: Vec<Rational> = Vec::new();
    for n in store.postorder(exprs)? {
        if let Node::Apply { func: Func::Exp, arg } = store.node(n)
            && let Some(v) = store.number_value(*arg)
        {
            exp_args.push(v.clone());
        }
    }
    let big_m = lcm(&mut store.ctx, exp_args.iter())?;
    let mut groups: Vec<Group> = Vec::new();
    for n in store.postorder(exprs)? {
        let Node::Apply { func: Func::Exp, arg } = store.node(n).clone() else {
            continue;
        };
        if store.number_value(arg).is_some() || !store.free_symbols(&[arg])?.is_empty() {
            continue;
        }
        let mut home = false;
        for g in groups.iter_mut() {
            let ratio = store.div(arg, g.base)?;
            let r = kernel_normal_form(store, ratio, None)?;
            let q = r.and_then(|r| store.number_value(r).cloned());
            if let Some(q) = q {
                g.members.insert(n, q);
                home = true;
                break;
            }
        }
        if !home {
            let mut members = InsertionMap::new();
            members.insert(n, rational(&mut store.ctx, BigInt::ONE, BigInt::ONE)?);
            groups.push(Group {
                base: arg,
                name: format!("η{}", groups.len() + 1),
                members,
                m: BigInt::ONE,
            });
        }
    }
    for g in groups.iter_mut() {
        g.m = lcm(&mut store.ctx, g.members.values())?;
    }
    let mut atoms = Atoms {
        names: InsertionMap::new(),
        radicals: Vec::new(),
    };
    let mut ids = Vec::with_capacity(exprs.len());
    for e in exprs {
        ids.push(kernelized(store, *e, &big_m, &groups, &mut atoms)?);
    }
    let mut vars = vec![EPS.to_string()];
    vars.extend(groups.iter().map(|g| g.name.clone()));
    vars.extend(atoms.names.values().cloned());
    let mut back = BTreeMap::new();
    let r = rational(&mut store.ctx, BigInt::ONE, big_m.clone())?;
    let rn = store.number(r)?;
    back.insert(EPS.to_string(), store.exp(rn)?);
    for g in &groups {
        let r = rational(&mut store.ctx, BigInt::ONE, g.m.clone())?;
        let rn = store.number(r)?;
        let x = store.mul(&[rn, g.base])?;
        back.insert(g.name.clone(), store.exp(x)?);
    }
    for (atom, name) in atoms.names.iter() {
        back.insert(name.clone(), *atom);
    }
    let mut relations = Vec::new();
    for (name, q, power) in atoms.radicals.iter().rev() {
        let Some(u) = mpoly::fraction_of(store, *power, &vars)? else {
            continue;
        };
        if u.den.terms.len() != 1
            || !u
                .den
                .terms
                .keys()
                .next()
                .is_some_and(|k| k.split(',').all(|x| x == "0"))
        {
            continue;
        }
        let c = u.den.terms.values().next().cloned().expect("one term");
        let inv = r_inverse(&mut store.ctx, &c)?;
        let scaled = mpoly::scale(&mut store.ctx, &u.num, &inv)?;
        let at = vars.iter().position(|v| v == name).expect("a kernel");
        relations.push(Relation { at, q: *q, u: scaled });
    }
    Ok(Kernels {
        ids,
        vars,
        back,
        relations,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::execution::Ctx;

    #[test]
    fn radicals_and_exponentials_reduce() {
        let mut s = ExpressionStore::new(Ctx::unbounded());
        // (√2)² = 2.
        let two = s.integer(2).unwrap();
        let r = s.sqrt(two).unwrap();
        let sq = s.pow(r, two).unwrap();
        assert_eq!(kernel_identity_holds(&mut s, sq, two).unwrap(), Some(true));
        // e^{1/2}·e^{1/2} = e.
        let half = s.fraction(1, 2).unwrap();
        let eh = s.exp(half).unwrap();
        let prod = s.mul(&[eh, eh]).unwrap();
        let one = s.integer(1).unwrap();
        let e = s.exp(one).unwrap();
        assert_eq!(kernel_identity_holds(&mut s, prod, e).unwrap(), Some(true));
        // √2 ≠ 1 is not decided as false.
        assert_eq!(kernel_identity_holds(&mut s, r, one).unwrap(), None);
        // 1/(√2) normal form has no denominator radical left when rationalized.
        let inv = s.div(one, r).unwrap();
        let mut always = |_: &mut ExpressionStore, _: ExprId| -> Res<bool> { Ok(true) };
        let nf = kernel_normal_form(&mut s, inv, Some(&mut always)).unwrap().unwrap();
        assert_eq!(kernel_identity_holds(&mut s, nf, inv).unwrap(), Some(true));
    }
}
