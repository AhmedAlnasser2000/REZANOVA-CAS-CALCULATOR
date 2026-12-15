// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;

#[test]
fn torsion_exponents_cover_every_element_order() {
    // Mazur 1977, Thm (7′): m ≤ 10 or m = 12 over Q.
    let q: alloc::vec::Vec<u64> = (1..=10).chain([12]).collect();
    assert!(q.iter().all(|m| 2520 % m == 0));
    // Derickx et al. 2021, Thm 1.3 (quadratic: N ≤ 18, N ≠ 17; Z/2 × Z/2N, N ≤ 6; Z/3 × Z/3N, N ≤ 2; Z/4 × Z/4)
    // and Thm A (cubic: N ≤ 16, 18, 20, 21; Z/2 × Z/2N, N ≤ 7).
    let quadratic: alloc::vec::Vec<u64> = (1..=16).chain([18, 12, 6, 4]).collect();
    let cubic: alloc::vec::Vec<u64> = (1..=16).chain([18, 20, 21, 14]).collect();
    assert!(quadratic.iter().chain(&cubic).all(|m| 720_720 % m == 0));
    assert_eq!(torsion_exponent(1), Some(2520));
    assert_eq!(torsion_exponent(2), Some(720_720));
    assert_eq!(torsion_exponent(3), Some(720_720));
    assert_eq!(torsion_exponent(4), None);
}
