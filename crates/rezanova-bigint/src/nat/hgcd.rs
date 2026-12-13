// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Möller's half-GCD ("On Schönhage's algorithm and subquadratic integer gcd computation", Math. Comp. 77, 2008),
//! in GMP's recursive shape: the top halves of `u ≥ v` are reduced recursively, the matrix is applied to the full
//! numbers, one Euclid step follows, and a second recursive call on the new top parts finishes the reduction to about
//! half the digits. Each matrix is applied only if the full numbers come out non-negative and in order; otherwise the
//! reduction is skipped (a plain Euclid step then makes progress), so the result is exact whatever the top parts show.
//! Every matrix is unimodular, so the GCD is preserved and the extended GCD can rebuild Bézout coefficients from it.

use alloc::vec::Vec;

use super::div::div_rem;
use super::lehmer::{Matrix, reduce};
use super::thresholds::GCDEXT_HGCD;

/// `⌊x / Bᵖ⌋`.
fn top(x: &[super::Limb], p: usize) -> Vec<super::Limb> {
    if x.len() <= p { Vec::new() } else { x[p..].to_vec() }
}

/// The half-GCD of `u ≥ v > 0`: `(M, u', v')` with `(u, v)ᵀ = M·(u', v')ᵀ`, `u' ≥ v'`, and `v'` reduced to about
/// `⌊n/2⌋ + 1` digits for `n = u.len()` (the identity when no reduction applies).
pub fn hgcd(u: &[super::Limb], v: &[super::Limb]) -> (Matrix, Vec<super::Limb>, Vec<super::Limb>) {
    hgcd_at(u, v, false)
}

/// [`hgcd`], recursing at the top even below the crossover when `force` is set (tier timing); deeper levels follow
/// the crossover.
pub fn hgcd_at(u: &[super::Limb], v: &[super::Limb], force: bool) -> (Matrix, Vec<super::Limb>, Vec<super::Limb>) {
    let n = u.len();
    let s = n / 2 + 1;
    if v.len() <= s {
        return (Matrix::identity(), u.to_vec(), v.to_vec());
    }
    // The recursion's own crossover is the extended GCD's: both weigh Lehmer with a tracked matrix against a split.
    if n < 8 || (n < GCDEXT_HGCD && !force) {
        return reduce(u, v, s);
    }
    let p = n / 2;
    let (m1, _, _) = hgcd(&top(u, p), &top(v, p));
    let (mut m, mut a, mut b) = match m1.apply_inverse(u, v) {
        Some((a, b)) if !m1.is_identity() => (m1, a, b),
        _ => (Matrix::identity(), u.to_vec(), v.to_vec()),
    };
    if b.len() <= s {
        return (m, a, b);
    }
    let (q, r) = div_rem(&a, &b);
    m.push_quotient(&q);
    (a, b) = (b, r);
    if b.len() <= s {
        return (m, a, b);
    }
    let p2 = (2 * s).saturating_sub(a.len()).max(1);
    let (m2, _, _) = hgcd(&top(&a, p2), &top(&b, p2));
    if !m2.is_identity()
        && let Some((a2, b2)) = m2.apply_inverse(&a, &b)
    {
        m = m.times(&m2);
        (a, b) = (a2, b2);
    }
    (m, a, b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nat::add::add;
    use crate::nat::mul::mul;
    use crate::nat::testing::digits;
    use crate::nat::{cmp, trimmed};

    #[test]
    fn half_gcd_halves_and_rebuilds() {
        let mut s = 41;
        for n in [8usize, 20, 64, 129, 300, 700] {
            for style in 0..5 {
                let mut a = trimmed(&digits(&mut s, n, style)).to_vec();
                let mut b = trimmed(&digits(&mut s, n, style + 2)).to_vec();
                if cmp(&a, &b) == core::cmp::Ordering::Less {
                    core::mem::swap(&mut a, &mut b);
                }
                for force in [false, true] {
                    let (m, u, v) = hgcd_at(&a, &b, force);
                    let what = alloc::format!("{n} style {style} forced {force}");
                    assert_eq!(add(&mul(&m.m[0], &u), &mul(&m.m[1], &v)), a, "{what}");
                    assert_eq!(add(&mul(&m.m[2], &u), &mul(&m.m[3], &v)), b, "{what}");
                    assert!(cmp(&u, &v) != core::cmp::Ordering::Less, "{what}");
                    // Each recursion level can leave a digit or two of slack above ⌊n/2⌋ + 1.
                    assert!(v.len() <= n / 2 + 8, "{what}: {} digits left", v.len());
                }
            }
        }
    }
}
