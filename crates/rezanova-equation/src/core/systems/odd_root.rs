// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Whether solving an equation for one of its unknowns must end in a root without a closed form (EQUATION-CHECK1
//! part 1, `docs/architecture/equation/check1-spec.md` §6). The triangular route solves for the unknown it is given
//! and refuses such a root at the end; asked first, it refuses before the work.
//!
//! An irreducible factor f of odd degree n ≥ 3 in y has a real root wherever its leading coefficient is not zero, so
//! that root is part of the answer. The parameters slice writes it in closed form only for a pure power up to a shift,
//! f = aₙ·(y + s)ⁿ + r with s and r free of y (its cells and its shift test); every other f gives the k-th real root of
//! a polynomial. Even degrees are left alone: they may have no real root at all.

use rezanova_bigint::BigInt;

use crate::core::algebra::factor_multivariate::factor_capped;
use crate::core::algebra::multivariate::build;
use crate::core::algebra::recursive::{RPoly, coefficient, degree, equal, is_zero, multiply, power, scale};
use crate::core::execution::{Ctx, Res};
use crate::core::systems::groebner::Poly;

/// Whether `p` = 0, solved for its variable `d` of `n`, has a factor whose root has no closed form. `false` where the
/// factorization stops at its cap: the caller then takes its ordinary path.
pub fn has_open_odd_root(ctx: &mut Ctx, p: &Poly, d: usize, n: usize) -> Res<bool> {
    if p.iter().map(|t| t.e[d]).max().unwrap_or(0) < 3 {
        return Ok(false);
    }
    // Over ℤ, with y as the main (last) variable.
    let mut den = BigInt::ONE;
    for t in p {
        ctx.tick(1)?;
        den = &den * &t.c.den;
    }
    let mut list = Vec::with_capacity(p.len());
    for t in p {
        ctx.tick(1)?;
        let others = (0..n).filter(|&v| v != d);
        let e = others.chain([d]).map(|v| t.e[v] as usize).collect();
        list.push((e, &(&t.c.num * &den) / &t.c.den));
    }
    let f = build(ctx, list, n)?;
    let Some(factors) = factor_capped(ctx, &f, n)? else {
        return Ok(false);
    };
    for (g, _) in &factors.factors {
        let deg = degree(g);
        if deg >= 3 && deg % 2 == 1 && !is_shifted_power(ctx, g, deg as usize, n)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether f = aₙ·(y + s)ⁿ + r. Then s = aₙ₋₁/(n·aₙ), and for 0 < i < n the coefficient aᵢ is aₙ·C(n, i)·sⁿ⁻ⁱ, compared
/// here without the division: aᵢ·(n·aₙ)ⁿ⁻ⁱ = aₙ·C(n, i)·aₙ₋₁ⁿ⁻ⁱ.
fn is_shifted_power(ctx: &mut Ctx, f: &RPoly, n: usize, vars: usize) -> Res<bool> {
    let below = vars - 1;
    let (top, next) = (coefficient(f, n, vars), coefficient(f, n - 1, vars));
    let scaled = scale(ctx, &top, &BigInt::from(n as u64), below)?;
    let mut binomial = BigInt::from(n as u64);
    for i in (1..n - 1).rev() {
        // C(n, i) = C(n, i + 1)·(i + 1)/(n − i).
        ctx.tick(1)?;
        binomial = &(&binomial * &BigInt::from(i as u64 + 1)) / &BigInt::from((n - i) as u64);
        let a = coefficient(f, i, vars);
        if is_zero(&next) {
            if is_zero(&a) {
                continue;
            }
            return Ok(false);
        }
        let k = (n - i) as u64;
        let left = power(ctx, &scaled, k, below)?;
        let left = multiply(ctx, &a, &left, below)?;
        let right = power(ctx, &next, k, below)?;
        let right = multiply(ctx, &top, &right, below)?;
        let right = scale(ctx, &right, &binomial, below)?;
        if !equal(&left, &right) {
            return Ok(false);
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use rezanova_bigint::BigInt;

    use super::has_open_odd_root;
    use crate::core::algebra::rational::rational;
    use crate::core::execution::Ctx;
    use crate::core::systems::groebner::{Poly, Term};

    /// Σ c·yᵃ·uᵇ from (c, a, b), solved for y.
    fn open(terms: &[(i64, u64, u64)]) -> bool {
        let mut ctx = Ctx::unbounded();
        let p: Poly = terms
            .iter()
            .map(|&(c, a, b)| Term {
                e: vec![a, b],
                c: rational(&mut ctx, BigInt::from(c), BigInt::ONE).expect("a rational"),
            })
            .collect();
        has_open_odd_root(&mut ctx, &p, 0, 2).expect("no stop")
    }

    #[test]
    fn a_general_odd_irreducible_factor_has_no_closed_form() {
        // y³ + uy + 1; y⁵ + uy² + u; u·y³ + y² + 1; and a cubic beside a linear factor, (y³ + uy + 1)(y − u).
        assert!(open(&[(1, 3, 0), (1, 1, 1), (1, 0, 0)]));
        assert!(open(&[(1, 5, 0), (1, 2, 1), (1, 0, 1)]));
        assert!(open(&[(1, 3, 1), (1, 2, 0), (1, 0, 0)]));
        assert!(open(&[
            (1, 4, 0),
            (-1, 3, 1),
            (1, 2, 1),
            (-1, 1, 2),
            (1, 1, 0),
            (-1, 0, 1)
        ]));
    }

    #[test]
    fn powers_products_of_small_factors_and_even_degrees_are_left_alone() {
        // y³ − 2u; u·y³ − 1; (y + u)³ − 2; u(y + 1)³ + 5.
        assert!(!open(&[(1, 3, 0), (-2, 0, 1)]));
        assert!(!open(&[(1, 3, 1), (-1, 0, 0)]));
        assert!(!open(&[(1, 3, 0), (3, 2, 1), (3, 1, 2), (1, 0, 3), (-2, 0, 0)]));
        assert!(!open(&[(1, 3, 1), (3, 2, 1), (3, 1, 1), (1, 0, 1), (5, 0, 0)]));
        // (y − 1)(y − u)(y + u) = y³ − y² − u²y + u²; y⁴ + uy + 1; y² + u.
        assert!(!open(&[(1, 3, 0), (-1, 2, 0), (-1, 1, 2), (1, 0, 2)]));
        assert!(!open(&[(1, 4, 0), (1, 1, 1), (1, 0, 0)]));
        assert!(!open(&[(1, 2, 0), (1, 0, 1)]));
    }

    #[test]
    fn one_wrong_coefficient_of_a_shifted_power_is_seen() {
        // (y + u)⁵ − 2 with 10u³y² in place of 10u²·u·y²: right, then with 11.
        let right = [
            (1, 5, 0),
            (5, 4, 1),
            (10, 3, 2),
            (10, 2, 3),
            (5, 1, 4),
            (1, 0, 5),
            (-2, 0, 0),
        ];
        assert!(!open(&right));
        let mut wrong = right;
        wrong[3].0 = 11;
        assert!(open(&wrong));
    }
}
