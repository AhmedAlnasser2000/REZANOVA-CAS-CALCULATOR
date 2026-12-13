// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Canonical identity of algebraic numbers (port of `representation/root-identity.ts`): a minimal polynomial plus
//! the number's index among the roots the deterministic isolation of that polynomial produces. Two roots are the same
//! number exactly when they share the polynomial and the index, whatever isolating regions they carry.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::ZZ;
use crate::core::algebra::factor::factor_z;
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::rational::{Rational, r_add, r_multiply, r_subtract};
use crate::core::algebraic::real_roots::compare_rational;
use crate::core::algebraic::root_of::{
    ComplexRoot, RealRoot, RootOf, compare_real, complete_roots, real_roots_of_irreducible, refine_complex,
    roots_of_irreducible,
};
use crate::core::execution::{Code, Ctx, EqError, Res, demand};

/// A root's canonical identity.
#[derive(Clone, Debug)]
pub struct CanonicalRoot {
    /// The minimal polynomial.
    pub poly: Vec<BigInt>,
    /// The index among the catalog's roots.
    pub index: usize,
    /// The catalog's representative (the deterministic isolation region).
    pub root: RootOf,
    /// `coefficients#index`.
    pub key: String,
}

/// Checks untrusted coefficients (ascending) as a minimal polynomial: degree ≥ 1, primitive, positive leading
/// coefficient and irreducible over ℚ.
pub fn minimal_polynomial(ctx: &mut Ctx, coefficients: &[BigInt]) -> Res<Vec<BigInt>> {
    let p = poly::make::<ZZ>(ctx, coefficients.to_vec())?;
    demand(
        p.len() == coefficients.len() && coefficients.len() >= 2,
        Code::InvalidInput,
        "minimal polynomial degree or trailing zeros",
    )?;
    let f = factor_z(ctx, &p)?;
    let ok = f.factors.len() == 1
        && f.factors[0].1 == 1
        && f.unit.num.is_one()
        && f.unit.den.is_one()
        && f.factors[0].0 == p;
    demand(
        ok,
        Code::InvalidInput,
        "not a minimal polynomial (primitive, positive leading coefficient, irreducible)",
    )?;
    Ok(p)
}

/// The catalog key of a polynomial: its coefficients joined by commas.
pub fn polynomial_key(p: &[BigInt]) -> String {
    p.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(",")
}

fn disks_meet(ctx: &mut Ctx, a: &ComplexRoot, b: &ComplexRoot) -> Res<bool> {
    let dr = r_subtract(ctx, &a.re, &b.re)?;
    let di = r_subtract(ctx, &a.im, &b.im)?;
    let s: Rational = r_add(ctx, &a.radius, &b.radius)?;
    let dr2 = r_multiply(ctx, &dr, &dr)?;
    let di2 = r_multiply(ctx, &di, &di)?;
    let d = r_add(ctx, &dr2, &di2)?;
    let s2 = r_multiply(ctx, &s, &s)?;
    Ok(compare_rational(ctx, &d, &s2)? != Ordering::Greater)
}

/// Per-owner cache of each minimal polynomial's deterministic root list.
#[derive(Clone, Debug, Default)]
pub struct RootCatalog {
    roots: BTreeMap<String, Vec<RootOf>>,
    /// W2e step 5: real roots isolated alone, for polynomials whose non-real roots nothing has asked for yet.
    reals: BTreeMap<String, Vec<RootOf>>,
    /// A real root's catalog index, by its identity: sorting asks for it again and again.
    real_index: BTreeMap<u64, usize>,
}

impl RootCatalog {
    /// The catalog's roots of an irreducible primitive polynomial.
    pub fn roots(&mut self, ctx: &mut Ctx, p: &[BigInt]) -> Res<Vec<RootOf>> {
        let key = polynomial_key(p);
        if let Some(list) = self.roots.get(&key) {
            return Ok(list.clone());
        }
        let list = match self.reals.remove(&key) {
            Some(reals) => complete_roots(ctx, p, reals)?,
            None => roots_of_irreducible(ctx, p)?,
        };
        demand(
            list.len() as isize == poly::degree(p),
            Code::VerificationFailed,
            "root catalog is incomplete",
        )?;
        self.roots.insert(key, list.clone());
        Ok(list)
    }

    /// W2e step 5 (decision 97): the catalog's real roots alone, the list `roots` begins with, isolated without the
    /// non-real ones. Their count rests on the isolation's checked certificate (decision 101).
    pub fn real_roots(&mut self, ctx: &mut Ctx, p: &[BigInt]) -> Res<Vec<RootOf>> {
        let key = polynomial_key(p);
        if let Some(list) = self.roots.get(&key) {
            return Ok(list.iter().filter(|r| matches!(r, RootOf::Real(_))).cloned().collect());
        }
        if let Some(list) = self.reals.get(&key) {
            return Ok(list.clone());
        }
        let list = real_roots_of_irreducible(ctx, p)?;
        self.reals.insert(key, list.clone());
        Ok(list)
    }

    /// A root's canonical identity. A real root's index is among the real roots, which come first in the complete
    /// list, so the non-real roots are not needed for it (W2e step 5).
    pub fn canonical(&mut self, ctx: &mut Ctx, root: &RootOf) -> Res<CanonicalRoot> {
        let (list, index) = match root {
            RootOf::Real(r) => {
                let list = self.real_roots(ctx, root.poly())?;
                let index = match self.real_index.get(&r.id) {
                    Some(&i) => i,
                    None => {
                        let i = real_index(ctx, r, &list)?;
                        self.real_index.insert(r.id, i);
                        i
                    }
                };
                (list, index)
            }
            RootOf::Complex(c) => {
                let list = self.roots(ctx, root.poly())?;
                let index = complex_index(ctx, c, &list)?;
                (list, index)
            }
        };
        Ok(CanonicalRoot {
            poly: list[index].poly().to_vec(),
            index,
            root: list[index].clone(),
            key: format!("{}#{index}", polynomial_key(root.poly())),
        })
    }

    /// Whether two roots are the same number.
    pub fn same(&mut self, ctx: &mut Ctx, a: &RootOf, b: &RootOf) -> Res<bool> {
        // Minimal polynomials are unique (primitive, positive leading coefficient).
        if a.poly() != b.poly() {
            return Ok(false);
        }
        Ok(self.canonical(ctx, a)?.index == self.canonical(ctx, b)?.index)
    }
}

fn real_index(ctx: &mut Ctx, root: &RealRoot, list: &[RootOf]) -> Res<usize> {
    for (i, c) in list.iter().enumerate() {
        if let RootOf::Real(c) = c
            && compare_real(ctx, root, c)? == Ordering::Equal
        {
            return Ok(i);
        }
    }
    Err(EqError {
        code: Code::VerificationFailed,
        reason: "real root not among its polynomial roots",
    })
}

/// Closed catalog disks are pairwise disjoint, so refining the given disk eventually meets exactly one.
fn complex_index(ctx: &mut Ctx, root: &ComplexRoot, list: &[RootOf]) -> Res<usize> {
    let mut cur = root.clone();
    loop {
        ctx.tick(1)?;
        let mut hits = Vec::new();
        for (i, c) in list.iter().enumerate() {
            if let RootOf::Complex(c) = c
                && disks_meet(ctx, &cur, c)?
            {
                hits.push(i);
            }
        }
        demand(
            !hits.is_empty(),
            Code::VerificationFailed,
            "complex root not among its polynomial roots",
        )?;
        if hits.len() == 1 {
            return Ok(hits[0]);
        }
        demand(
            !cur.radius.num.is_zero(),
            Code::VerificationFailed,
            "catalog disks overlap",
        )?;
        let width = cur.radius.clone();
        cur = refine_complex(ctx, &cur, &width)?;
    }
}
