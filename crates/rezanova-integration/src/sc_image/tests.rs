// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

/// A ring from moduli given as plain coefficient lists (level 1: scalars; level 2: elements of level 1).
fn ring(p: u64, moduli: Vec<Vec<El>>) -> TowerImage {
    TowerImage::new(Zp::new(p).unwrap(), moduli)
}

/// F_5[z]/(z² − 1): α² = c + 1 at c = 0, split by the prime 5 although Q(c)(α) is a field.
fn split_quadratic() -> TowerImage {
    ring(5, vec![vec![vec![4], vec![0], vec![1]]])
}

/// Seeded elements (xorshift), so every run sees the same.
fn elements(r: &TowerImage, count: usize) -> Vec<El> {
    let mut x = 0x9A2A_u64;
    let p = r.zp.prime();
    (0..count)
        .map(|_| {
            (0..r.dimension())
                .map(|_| {
                    x ^= x << 13;
                    x ^= x >> 7;
                    x ^= x << 17;
                    x % p
                })
                .collect()
        })
        .collect()
}

#[test]
fn a_two_level_image_is_a_commutative_ring_and_units_invert() {
    // F_101[z₁, z₂]/(z₁² − 3, z₂² − z₁): 3 is not a square modulo 101, so this is the field of order 101⁴.
    let r = ring(
        101,
        vec![
            vec![vec![98], vec![0], vec![1]],
            vec![vec![0, 100], vec![0, 0], vec![1, 0]],
        ],
    );
    assert_eq!(r.dimension(), 4);
    let xs = elements(&r, 6);
    for w in xs.windows(3) {
        let (a, b, c) = (&w[0], &w[1], &w[2]);
        assert_eq!(r.mul(a, b), r.mul(b, a));
        assert_eq!(r.mul(&r.mul(a, b), c), r.mul(a, &r.mul(b, c)));
        let sum: El = b.iter().zip(c).map(|(&x, &y)| (x + y) % 101).collect();
        let distributed: El = r
            .mul(a, b)
            .iter()
            .zip(&r.mul(a, c))
            .map(|(&x, &y)| (x + y) % 101)
            .collect();
        assert_eq!(r.mul(a, &sum), distributed);
        if !r.is_zero(a) {
            let inverse = r.inv(a).unwrap();
            assert_eq!(r.mul(a, &inverse), r.one());
        }
    }
    // z₂⁴ = z₁² = 3.
    let z2 = vec![0, 0, 1, 0];
    let square = r.mul(&z2, &z2);
    assert_eq!(r.mul(&square, &square), vec![3, 0, 0, 0]);
}

#[test]
fn a_zero_divisor_comes_with_its_level_and_a_factor_and_splits_the_ring() {
    let r = split_quadratic();
    // α − 1 is a zero divisor of F_5[α]/(α² − 1).
    let z = r.inv(&[4, 1]).unwrap_err();
    assert_eq!(
        z,
        ZeroDivisor {
            level: 1,
            factor: vec![vec![4], vec![1]]
        }
    );
    let split = r.split(&z).unwrap().unwrap();
    assert_eq!(split.first.dimension(), 1);
    assert_eq!(split.second.dimension(), 1);
    // Projecting to both components and lifting back is the identity (the Chinese remainder theorem).
    let p: RPoly = vec![vec![2, 3], vec![0, 4], vec![1, 0]];
    let back = split.lift(&split.project(0, &p), &split.project(1, &p));
    assert_eq!(back, p);
    // α ≡ 1 in the first component, −1 in the second.
    assert_eq!(split.project(0, &vec![vec![0, 1]]), vec![vec![1]]);
    assert_eq!(split.project(1, &vec![vec![0, 1]]), vec![vec![4]]);
}

#[test]
fn a_ring_not_reduced_where_the_zero_divisor_is_met_makes_the_point_bad() {
    // F_7[z]/(z²): α² = c at c = 0; z is nilpotent, so gcd(z, z) ≠ 1 and the ring cannot split.
    let r = ring(7, vec![vec![vec![0], vec![0], vec![1]]]);
    let z = r.inv(&[0, 1]).unwrap_err();
    assert_eq!(z.level, 1);
    assert!(r.split(&z).unwrap().is_none());
    // (z·x + 1) and (x + 1): the first's leading coefficient is the nilpotent z.
    let a: RPoly = vec![vec![1, 0], vec![0, 1]];
    let b: RPoly = vec![vec![1, 0], vec![1, 0]];
    assert_eq!(image(&mut ctx(), &r, &a, &b, Target::Gcd).unwrap(), Outcome::Bad);
}

/// A planted zero divisor met inside the Euclidean algorithm: over α² = c + 1 at (p, c) = (5, 0),
/// f₁ = (x + α)(x² + αx + 5), f₂ = (x + α)(x² + x + 7). The first remainder (x + α)((α − 1)x − 2) has the zero divisor
/// α − 1 as its leading coefficient. Both components (α = ±1) give a GCD of degree one, and the Chinese remainder
/// theorem recombines x + 1 and x − 1 into x + α. The cofactors are coprime over Q(c)(α) (their resultant is
/// 7α² − 12α + 9 ≠ 0), so x + α is the true GCD's image.
#[test]
fn a_planted_zero_divisor_is_split_and_recombined() {
    let r = split_quadratic();
    let c = &mut ctx();
    // f₁ = x³ + 2αx² + (α² + 5)x + 5α = x³ + 2αx² + x (α² = 1, 5 = 0 modulo 5).
    let f1: RPoly = vec![vec![0, 0], vec![1, 0], vec![0, 2], vec![1, 0]];
    // f₂ = x³ + (1 + α)x² + (7 + α)x + 7α = x³ + (1 + α)x² + (2 + α)x + 2α.
    let f2: RPoly = vec![vec![0, 2], vec![2, 1], vec![1, 1], vec![1, 0]];
    assert!(
        r.gcd(c, &f1, &f2).unwrap().is_err(),
        "the Euclidean algorithm meets α − 1"
    );
    let x_plus_alpha: RPoly = vec![vec![0, 1], vec![1, 0]];
    assert_eq!(
        image(c, &r, &f1, &f2, Target::Gcd).unwrap(),
        Outcome::Image(1, x_plus_alpha)
    );
    // The cofactors' images come through the split too: x² + αx + 5 = x² + αx.
    let Outcome::Image(1, first) = image(c, &r, &f1, &f2, Target::First).unwrap() else {
        panic!("a cofactor image");
    };
    assert_eq!(first, vec![vec![0, 0], vec![0, 1], vec![1, 0]]);
}

/// Javadi and Monagan's Example 5 (ISSAC 2007): m = z² − t, f₁ = (z + 2t)x² + tx + z, f₂ = zx³ + tx² + (z − 2)x + 8t at
/// p = 7, t = 2. z² − 2 = (z − 3)(z + 3) modulo 7 and lc(f₁) = z − 3 is a zero divisor; the ring splits, and in the
/// component z = 3 the leading coefficient vanishes, so the point is bad.
#[test]
fn javadi_and_monagans_zero_divisor_point_is_bad() {
    let r = ring(7, vec![vec![vec![5], vec![0], vec![1]]]);
    let c = &mut ctx();
    let f1: RPoly = vec![vec![0, 1], vec![2, 0], vec![4, 1]];
    let f2: RPoly = vec![vec![2, 0], vec![5, 1], vec![2, 0], vec![0, 1]];
    assert!(r.gcd(c, &f1, &f2).unwrap().is_err());
    assert_eq!(image(c, &r, &f1, &f2, Target::Gcd).unwrap(), Outcome::Bad);
}

/// A zero divisor of level one met while inverting at level two, in F_5[z₁, z₂]/(z₁² − 1, z₂² − 2): the split is at
/// level one and both components keep the irreducible z₂² − 2.
#[test]
fn a_lower_level_zero_divisor_splits_below_and_keeps_the_levels_above() {
    let r = ring(
        5,
        vec![
            vec![vec![4], vec![0], vec![1]],
            vec![vec![3, 0], vec![0, 0], vec![1, 0]],
        ],
    );
    // (z₁ − 1) as an element of level two.
    let z = r.inv(&[4, 1, 0, 0]).unwrap_err();
    assert_eq!(z.level, 1);
    let split = r.split(&z).unwrap().unwrap();
    assert_eq!((split.first.dimension(), split.second.dimension()), (2, 2));
    let xs = elements(&r, 4);
    let p: RPoly = xs.clone();
    assert_eq!(split.lift(&split.project(0, &p), &split.project(1, &p)), p);
    // Products commute with the projection.
    let (a, b) = (&xs[0], &xs[1]);
    let ab = r.mul(a, b);
    let pa = split.project(0, &vec![a.clone()]);
    let pb = split.project(0, &vec![b.clone()]);
    let pab = split.project(0, &vec![ab]);
    assert_eq!(vec![split.first.mul(&pa[0], &pb[0])], pab);
}
