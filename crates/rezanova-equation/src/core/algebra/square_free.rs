// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Square-free decomposition over ℚ (port of `algebra/square-free.ts`): Yun's algorithm, checked before return.

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::{Domain, QQ};
use crate::core::algebra::polynomial::{self as poly};
use crate::core::algebra::polynomial_division::{exact_quotient, monic};
use crate::core::algebra::polynomial_gcd::gcd_q;
use crate::core::algebra::rational::{Rational, r_equal};
use crate::core::execution::{Code, Ctx, Res, demand};

/// `a = unit · ∏ factorᵢ^mᵢ` with monic, square-free, pairwise coprime factors, increasing multiplicities.
pub struct SquareFree {
    /// The leading coefficient.
    pub unit: Rational,
    /// `(factor, multiplicity)`.
    pub factors: Vec<(Vec<Rational>, u64)>,
}

/// Yun's square-free decomposition over ℚ, checked.
pub fn square_free(ctx: &mut Ctx, a: &[Rational]) -> Res<SquareFree> {
    demand(!a.is_empty(), Code::InvalidInput, "square-free decomposition of zero")?;
    let unit = poly::leading(a)?;
    let mut factors = Vec::new();
    if poly::degree(a) > 0 {
        let f = monic::<QQ>(ctx, a)?;
        let df = poly::derivative::<QQ>(ctx, &f)?;
        let g = gcd_q(ctx, &f, &df)?;
        let mut b = exact_quotient::<QQ>(ctx, &f, &g)?;
        let mut c = exact_quotient::<QQ>(ctx, &df, &g)?;
        let db = poly::derivative::<QQ>(ctx, &b)?;
        let mut d = poly::sub::<QQ>(ctx, &c, &db)?;
        let mut i = 1;
        while poly::degree(&b) > 0 {
            ctx.tick(1)?;
            let h = gcd_q(ctx, &b, &d)?;
            b = exact_quotient::<QQ>(ctx, &b, &h)?;
            c = exact_quotient::<QQ>(ctx, &d, &h)?;
            let db = poly::derivative::<QQ>(ctx, &b)?;
            d = poly::sub::<QQ>(ctx, &c, &db)?;
            if poly::degree(&h) > 0 {
                factors.push((h, i));
            }
            i += 1;
        }
    }
    let result = SquareFree { unit, factors };
    verify_square_free(ctx, a, &result)?;
    Ok(result)
}

/// Checks a square-free decomposition: increasing multiplicities, monic square-free factors, pairwise coprime,
/// and the product equal to `a`.
pub fn verify_square_free(ctx: &mut Ctx, a: &[Rational], r: &SquareFree) -> Res<()> {
    let mut product = poly::make::<QQ>(ctx, vec![r.unit.clone()])?;
    let mut last = 0;
    let one = QQ::from_int(ctx, &BigInt::ONE)?;
    for (factor, m) in &r.factors {
        demand(*m > last, Code::VerificationFailed, "multiplicities not increasing")?;
        last = *m;
        let lead = poly::leading(factor)?;
        demand(
            poly::degree(factor) > 0 && r_equal(ctx, &lead, &one)?,
            Code::VerificationFailed,
            "factor not monic",
        )?;
        let d = poly::derivative::<QQ>(ctx, factor)?;
        let g = gcd_q(ctx, factor, &d)?;
        demand(
            poly::degree(&g) == 0,
            Code::VerificationFailed,
            "factor not square-free",
        )?;
        let pw = poly::power::<QQ>(ctx, factor, *m)?;
        product = poly::mul::<QQ>(ctx, &product, &pw)?;
    }
    for i in 0..r.factors.len() {
        for j in i + 1..r.factors.len() {
            let g = gcd_q(ctx, &r.factors[i].0, &r.factors[j].0)?;
            demand(poly::degree(&g) == 0, Code::VerificationFailed, "factors not coprime")?;
        }
    }
    demand(
        poly::equal::<QQ>(ctx, &product, a)?,
        Code::VerificationFailed,
        "square-free reconstruction",
    )
}
