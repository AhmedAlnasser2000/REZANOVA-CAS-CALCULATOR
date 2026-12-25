// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::algebraic::AlgebraicTower;
use crate::execution::Limits;
use crate::nf_prime::{dimension, from_coordinates};
use crate::rel_place::{Place, local_factorization};
use rezanova_bigint::BigInt;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 44,
        allocation: 1 << 44,
    })
}

fn rational(n: i64) -> Rational {
    Rational::integer(BigInt::from(n))
}

/// Q(γ) with γ's relation, lowest coefficient first.
fn field(c: &mut Ctx, relation: &[i64]) -> AlgebraicTower<RationalField> {
    let mut t = AlgebraicTower::new(RationalField);
    let cs = relation.iter().map(|&v| Alg::Base(rational(v))).collect();
    let relation = t.ring(0, "a").unwrap().make(c, cs).unwrap();
    t.extend(c, "a", relation).unwrap();
    t
}

/// A polynomial over the field: coefficient i of X has the γ-coordinates cs[i] (shorter rows padded with zeros).
fn poly(c: &mut Ctx, k: &AlgebraicField<'_, RationalField>, cs: &[&[i64]]) -> Poly<Alg<Rational>> {
    let d = dimension(k).unwrap();
    let mut out = Vec::new();
    for row in cs {
        let mut q: Vec<Rational> = row.iter().map(|&v| rational(v)).collect();
        q.resize(d, Rational::zero());
        out.push(from_coordinates(c, k, &q).unwrap());
    }
    k.tower.ring(1, "x").unwrap().make(c, out).unwrap()
}

/// p(X − γ) for a polynomial p over Q given by integer coefficients, lowest first.
fn shifted(c: &mut Ctx, k: &AlgebraicField<'_, RationalField>, p: &[i64]) -> Poly<Alg<Rational>> {
    let ring = k.tower.ring(1, "x").unwrap();
    let g = k.generator(c).unwrap();
    let minus_g = k.neg(c, &g).unwrap();
    let s = ring.make(c, vec![minus_g, k.one()]).unwrap();
    let mut acc = ring.zero();
    for &coefficient in p.iter().rev() {
        acc = ring.mul(c, &acc, &s).unwrap();
        let mut q = vec![rational(coefficient)];
        q.resize(dimension(k).unwrap(), Rational::zero());
        let value = from_coordinates(c, k, &q).unwrap();
        let constant = ring.make(c, vec![value]).unwrap();
        acc = ring.add(c, &acc, &constant).unwrap();
    }
    acc
}

fn run(c: &mut Ctx, k: &AlgebraicField<'_, RationalField>, f: &Poly<Alg<Rational>>) -> NumberFieldFactorization {
    let result = factor_over_number_field(c, k, f).unwrap();
    verify_over_number_field(c, k, f, &result).unwrap();
    result
}

fn degrees(result: &NumberFieldFactorization) -> Vec<isize> {
    let mut out: Vec<isize> = result.factors.iter().map(Poly::degree).collect();
    out.sort_unstable();
    out
}

/// The same factors as Trager's norms find (as a set).
fn agrees_with_trager(
    c: &mut Ctx,
    k: &AlgebraicField<'_, RationalField>,
    f: &Poly<Alg<Rational>>,
    ours: &NumberFieldFactorization,
) {
    let found = crate::alg_factor::factor(c, k.tower, 1, f).unwrap().unwrap();
    assert_eq!(found.factors.len(), ours.factors.len());
    for (g, m) in &found.factors {
        assert_eq!(*m, 1);
        assert!(ours.factors.contains(g), "Trager's factor {g:?} missing");
    }
}

fn is_lattice(result: &NumberFieldFactorization) -> bool {
    matches!(result.route, Route::Lattice(_))
}

#[test]
fn x4_plus_1_needs_the_lattice_over_q_sqrt3_and_splits_over_q_sqrt2() {
    let c = &mut ctx();
    let t = field(c, &[-3, 0, 1]);
    let k = t.top();
    let f = poly(c, &k, &[&[1], &[0], &[0], &[0], &[1]]);
    let result = run(c, &k, &f);
    assert_eq!(degrees(&result), vec![4]);
    assert!(is_lattice(&result), "degree patterns cannot prove X⁴ + 1 irreducible");
    let t = field(c, &[-2, 0, 1]);
    let k = t.top();
    let f = poly(c, &k, &[&[1], &[0], &[0], &[0], &[1]]);
    let result = run(c, &k, &f);
    assert_eq!(degrees(&result), vec![2, 2]);
    agrees_with_trager(c, &k, &f, &result);
}

#[test]
fn swinnerton_dyer_splits_over_q_sqrt2_and_q_sqrt6_but_not_q_sqrt5() {
    let c = &mut ctx();
    for (relation, expected) in [(-2, vec![2, 2]), (-6, vec![2, 2]), (-5, vec![4])] {
        let t = field(c, &[relation, 0, 1]);
        let k = t.top();
        let f = poly(c, &k, &[&[1], &[0], &[-10], &[0], &[1]]);
        let result = run(c, &k, &f);
        assert_eq!(degrees(&result), expected, "over Q(√{})", -relation);
        agrees_with_trager(c, &k, &f, &result);
    }
}

#[test]
fn index_denominators_and_non_monic_inputs() {
    let c = &mut ctx();
    // X² − X − 1 over Q(√5) with γ = √5 (index 2), over Q(2√5) (index 4), and over Q(1000√5) (index 2,000, scaled).
    for relation in [-5, -20, -5_000_000] {
        let t = field(c, &[relation, 0, 1]);
        let k = t.top();
        let f = poly(c, &k, &[&[-1], &[-1], &[1]]);
        let result = run(c, &k, &f);
        assert_eq!(degrees(&result), vec![1, 1], "Y² − {}", -relation);
    }
    let t = field(c, &[-5_000_000, 0, 1]);
    let k = t.top();
    let presentation = present(c, &k).unwrap();
    assert_eq!(presentation.relation, vec![BigInt::from(-5), BigInt::ZERO, BigInt::ONE]);
    // 2X² − 2X − 1 over Q(√3), and 2X² + 2X + 3 over Q(√−5) (class number two: no factorization over O_K).
    for (relation, f) in [(-3, [-1i64, -2, 2]), (5, [3, 2, 2])] {
        let t = field(c, &[relation, 0, 1]);
        let k = t.top();
        let f = poly(c, &k, &[&[f[0]], &[f[1]], &[f[2]]]);
        let result = run(c, &k, &f);
        assert_eq!(degrees(&result), vec![1, 1]);
        agrees_with_trager(c, &k, &f, &result);
    }
}

#[test]
fn dedekinds_cubic_with_its_common_index_divisor() {
    let c = &mut ctx();
    let t = field(c, &[-8, -2, -1, 1]);
    let k = t.top();
    let f = poly(c, &k, &[&[-8], &[-10], &[-3], &[1]]);
    let result = run(c, &k, &f);
    assert_eq!(degrees(&result), vec![1, 2]);
    agrees_with_trager(c, &k, &f, &result);
}

#[test]
fn a_place_above_a_discriminant_prime_proves_irreducibility() {
    let c = &mut ctx();
    // X³ + X + γ + 1 over Y³ − 3Y − 4: the place (2, 0) is simple although 2 divides disc(H) = −2²·3⁴.
    let t = field(c, &[-4, -3, 0, 1]);
    let k = t.top();
    let f = poly(c, &k, &[&[1, 1], &[1], &[0], &[1]]);
    let result = run(c, &k, &f);
    assert_eq!(degrees(&result), vec![3]);
    let h = vec![BigInt::from(-4), BigInt::from(-3), BigInt::ZERO, BigInt::ONE];
    let big = integral_polynomial(c, &k, &result.lambda, &f).unwrap();
    let patterns = Patterns {
        places: vec![Place { prime: 2, root: 0 }],
    };
    check_patterns(c, &h, &big, &patterns).unwrap();
}

#[test]
fn phi24_of_x_minus_cube_root_two_is_proved_irreducible_by_the_lattice() {
    let c = &mut ctx();
    let t = field(c, &[-2, 0, 0, 1]);
    let k = t.top();
    let f = shifted(c, &k, &[1, 0, 0, 0, -1, 0, 0, 0, 1]);
    let result = run(c, &k, &f);
    assert_eq!(degrees(&result), vec![8]);
    assert!(is_lattice(&result), "the Galois group C₂³ defeats degree patterns");
}

#[test]
fn an_asymmetric_split_keeps_the_large_factor() {
    let c = &mut ctx();
    let t = field(c, &[-2, 0, 1]);
    let k = t.top();
    let ring = k.tower.ring(1, "x").unwrap();
    let quadratic = poly(c, &k, &[&[-1], &[0, -1], &[1]]);
    let sextic = shifted(c, &k, &[-3, 0, 0, 0, 0, 0, 1]);
    let f = ring.mul(c, &quadratic, &sextic).unwrap();
    let result = run(c, &k, &f);
    assert_eq!(degrees(&result), vec![2, 6]);
    agrees_with_trager(c, &k, &f, &result);
}

#[test]
fn x32_plus_1_over_the_32nd_cyclotomic_field() {
    let c = &mut ctx();
    let mut relation = vec![0i64; 17];
    relation[0] = 1;
    relation[16] = 1;
    let t = field(c, &relation);
    let k = t.top();
    let mut cs = vec![vec![0i64]; 33];
    cs[0] = vec![1];
    cs[32] = vec![1];
    let rows: Vec<&[i64]> = cs.iter().map(Vec::as_slice).collect();
    let f = poly(c, &k, &rows);
    let result = run(c, &k, &f);
    assert_eq!(degrees(&result), vec![2; 16]);
}

#[test]
fn a_degree_pattern_at_a_non_simple_root_is_refused() {
    let c = &mut ctx();
    // Over Y² − 20, X² − X − 1 splits, yet modulo the place (2, 0), where H′(0) ≡ 0, it is the irreducible X² + X + 1.
    let t = field(c, &[-20, 0, 1]);
    let k = t.top();
    let f = poly(c, &k, &[&[-1], &[-1], &[1]]);
    let h = vec![BigInt::from(-20), BigInt::ZERO, BigInt::ONE];
    let big = integral_polynomial(c, &k, &Rational::one(), &f).unwrap();
    let forged = Patterns {
        places: vec![Place { prime: 2, root: 0 }],
    };
    let error = check_patterns(c, &h, &big, &forged).unwrap_err();
    assert_eq!(error.reason, "place root simple");
}

#[test]
fn tampered_lattice_certificates_are_refused() {
    let c = &mut ctx();
    let t = field(c, &[-2, 0, 1]);
    let k = t.top();
    let f = poly(c, &k, &[&[1], &[0], &[0], &[0], &[1]]);
    let good = run(c, &k, &f);
    let Route::Lattice(z) = &good.route else {
        panic!("expected the lattice route");
    };
    // Claim irreducibility: one factor, one class.
    let mut merged = good.clone();
    merged.factors = vec![monic(c, &k.tower.ring(1, "x").unwrap(), &f).unwrap()];
    if let Route::Lattice(m) = &mut merged.route {
        m.subsets = vec![(0..z.local.factors.len()).collect()];
    }
    assert!(verify_over_number_field(c, &k, &f, &merged).is_err());
    // Change one entry of a stage's matrix U.
    if !z.steps.is_empty() {
        let mut forged = good.clone();
        if let Route::Lattice(m) = &mut forged.route {
            let u = &mut m.steps[0].backward;
            u[0][0] = &u[0][0] + &BigInt::ONE;
        }
        let error = verify_over_number_field(c, &k, &f, &forged).unwrap_err();
        assert_eq!(error.reason, "stage lattice inside the reduced one");
    }
    // Swap the two classes, so each factor meets the other's local factors.
    if good.factors.len() == 2 {
        let mut swapped = good.clone();
        if let Route::Lattice(m) = &mut swapped.route {
            m.subsets.swap(0, 1);
        }
        let error = verify_over_number_field(c, &k, &f, &swapped).unwrap_err();
        assert_eq!(error.reason, "factor's class at the place");
    }
}

/// The knapsack's congruence for the vector of all local factors, whose logarithmic derivative is F′ exactly: at every
/// column, Σ_j t_{k,l,j} ≡ T = c_k·N (mod p^a) with c_k = H′(θ)·(k + 1)·F_{k+1}, and |T| ≤ X_{k,l}.
#[test]
fn the_full_vectors_congruence_holds_in_every_column() {
    use crate::integer::ipow;
    use crate::rel_ring::{derivative_element, evaluate, image, multiply};
    let c = &mut ctx();
    let t = field(c, &[-2, 0, 0, 1]);
    let k = t.top();
    let f = shifted(c, &k, &[1, 0, 0, 0, -1, 0, 0, 0, 1]);
    let pres = present(c, &k).unwrap();
    let h = pres.relation.clone();
    let big = integral_polynomial(c, &k, &pres.lambda, &f).unwrap();
    let places = find_places(c, &h, &big, 8, 64).unwrap();
    let chosen = places.iter().min_by_key(|s| s.degrees.len()).unwrap().place;
    let local = local_factorization(c, &big, chosen).unwrap();
    let b = bounds(c, &h, &big).unwrap();
    let lv = crate::rel_lift::level(c, &h, &big, &local, 43).unwrap();
    let m = ipow(c, &BigInt::from(local.place.prime), 43).unwrap();
    let target = image(c, &big, &lv.root, &m).unwrap();
    let phi = crate::knapsack::derivatives(c, &target, &lv.lifted, &m).unwrap();
    let dh = derivative_element(c, &h).unwrap();
    let slope = evaluate(c, &dh, &lv.root, &m).unwrap();
    let half = m.shr_floor(1);
    for kk in 0..big.len() - 1 {
        let fk: Vec<BigInt> = big[kk + 1].iter().map(|x| x * &BigInt::from((kk + 1) as u64)).collect();
        let ck = multiply(c, &dh, &fk, &h).unwrap();
        let mut sum = BigInt::ZERO;
        for row in &phi {
            sum = &sum + &row[kk];
        }
        let value = crate::factor::residue(c, &(&sum * &slope), &m).unwrap();
        for l in 0..h.len() - 1 {
            let mut tl = BigInt::ZERO;
            for (i, ci) in ck.iter().enumerate() {
                tl = &tl + &(ci * &lv.scaled_inverse[i][l]);
            }
            let lhs = crate::factor::residue(c, &(&value * &lv.scaled_inverse[0][l]), &m).unwrap();
            assert_eq!(lhs, crate::factor::residue(c, &tl, &m).unwrap(), "column ({kk}, {l})");
            let x = crate::rel_bounds::transformed(c, &lv.scaled_inverse, &b.derivatives[kk], l).unwrap();
            assert!(tl.abs() <= x && x < half, "column ({kk}, {l}) bound");
        }
    }
}

/// Q(√q₁)(√q₂)…, each level y² − q over the field below.
pub(super) fn quadratic_tower(c: &mut Ctx, qs: &[i64]) -> AlgebraicTower<RationalField> {
    let mut t = AlgebraicTower::new(RationalField);
    for (h, &q) in qs.iter().enumerate() {
        let below = t.field(h).unwrap();
        let constant = |c: &mut Ctx, v: i64| {
            if h == 0 {
                return Alg::Base(rational(v));
            }
            let mut cs = vec![rational(v)];
            cs.resize(dimension(&below).unwrap(), Rational::zero());
            from_coordinates(c, &below, &cs).unwrap()
        };
        let cs = vec![constant(c, -q), constant(c, 0), constant(c, 1)];
        let relation = t.ring(h, "a").unwrap().make(c, cs).unwrap();
        if h == 0 {
            t.extend(c, "a", relation).unwrap();
        } else {
            crate::alg_factor::extend(c, &mut t, "a", relation).unwrap();
        }
    }
    t
}

/// A polynomial over the top of a tower with rational integer coefficients, lowest first.
pub(super) fn rational_poly(c: &mut Ctx, k: &AlgebraicField<'_, RationalField>, cs: &[BigInt]) -> Poly<Alg<Rational>> {
    let d = dimension(k).unwrap();
    let mut out = Vec::new();
    for v in cs {
        let mut q = vec![Rational::integer(v.clone())];
        q.resize(d, Rational::zero());
        out.push(from_coordinates(c, k, &q).unwrap());
    }
    k.tower.ring(k.h, "x").unwrap().make(c, out).unwrap()
}

#[test]
fn a_tower_is_factored_through_its_primitive_presentation() {
    let c = &mut ctx();
    let t = quadratic_tower(c, &[2, 3]);
    let k = t.top();
    let f = rational_poly(c, &k, &[1, 0, -10, 0, 1].map(BigInt::from));
    let result = run(c, &k, &f);
    assert_eq!(degrees(&result), vec![1, 1, 1, 1]);
    assert!(matches!(result.route, Route::Presented(_)));
    // A bridge whose input is not the image of f is refused.
    let mut forged = result.clone();
    if let Route::Presented(b) = &mut forged.route {
        let ring = b.field.ring(1, "x").unwrap();
        let x = ring.x(c).unwrap();
        b.input = ring.mul(c, &b.input, &x).unwrap();
    }
    let error = verify_over_number_field(c, &k, &f, &forged).unwrap_err();
    assert_eq!(error.reason, "presented input");
}

#[test]
fn forged_patterns_windows_and_lifts_are_refused() {
    let c = &mut ctx();
    let t = field(c, &[-2, 0, 1]);
    let k = t.top();
    let f = poly(c, &k, &[&[1], &[0], &[0], &[0], &[1]]);
    let good = run(c, &k, &f);
    // Degree patterns claimed for the reducible X⁴ + 1 over Q(√2).
    let forged = NumberFieldFactorization {
        lambda: good.lambda.clone(),
        unit: good.unit.clone(),
        factors: vec![monic(c, &k.tower.ring(1, "x").unwrap(), &f).unwrap()],
        route: Route::Patterns(Patterns {
            places: vec![Place { prime: 7, root: 3 }, Place { prime: 7, root: 4 }],
        }),
    };
    let error = verify_over_number_field(c, &k, &f, &forged).unwrap_err();
    assert_eq!(error.reason, "degree patterns");
    let Route::Lattice(z) = &good.route else {
        panic!("expected the lattice route");
    };
    // A window moved below its bound.
    if !z.steps.is_empty() {
        let mut low = good.clone();
        if let Route::Lattice(m) = &mut low.route {
            m.steps[0].low = 0;
        }
        let error = verify_over_number_field(c, &k, &f, &low).unwrap_err();
        assert_eq!(error.reason, "window above the bound");
    }
    // A lifted factor changed by p (still a lift of its local factor).
    let mut lifted = good.clone();
    if let Route::Lattice(m) = &mut lifted.route {
        let p = BigInt::from(m.local.place.prime);
        let level = m.levels.last_mut().unwrap();
        let top = crate::integer::ipow(c, &p, level.precision).unwrap();
        let first = &mut level.lifted[0][0];
        *first = &(&*first + &p) % &top;
    }
    let error = verify_over_number_field(c, &k, &f, &lifted).unwrap_err();
    assert_eq!(error.reason, "lifted product");
}

fn pmul(a: &[BigInt], b: &[BigInt]) -> Vec<BigInt> {
    let mut out = vec![BigInt::ZERO; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] = &out[i + j] + &(x * y);
        }
    }
    out
}

fn padd(a: &[BigInt], b: &[BigInt], sign: i64) -> Vec<BigInt> {
    let mut out = vec![BigInt::ZERO; a.len().max(b.len())];
    for (i, o) in out.iter_mut().enumerate() {
        let x = a.get(i).cloned().unwrap_or_default();
        let y = b.get(i).cloned().unwrap_or_default();
        *o = &x + &(&y * &BigInt::from(sign));
    }
    out
}

/// The Swinnerton-Dyer polynomial of the given primes, Π(x ± √p₁ ± …), over Z: S ↦ S(x − √p)·S(x + √p) = A² − p·B²
/// where S(x − √p) = A + √p·B.
pub(super) fn swinnerton_dyer(primes: &[i64]) -> Vec<BigInt> {
    let mut s = vec![BigInt::from(-primes[0]), BigInt::ZERO, BigInt::ONE];
    for &p in &primes[1..] {
        let (mut a, mut b) = (vec![BigInt::ZERO], vec![BigInt::ZERO]);
        let (mut pa, mut pb) = (vec![BigInt::ONE], vec![BigInt::ZERO]);
        for coefficient in &s {
            a = padd(&a, &pa.iter().map(|x| x * coefficient).collect::<Vec<_>>(), 1);
            b = padd(&b, &pb.iter().map(|x| x * coefficient).collect::<Vec<_>>(), 1);
            let xa = pmul(&pa, &[BigInt::ZERO, BigInt::ONE]);
            let xb = pmul(&pb, &[BigInt::ZERO, BigInt::ONE]);
            let na = padd(&xa, &pb.iter().map(|x| x * &BigInt::from(p)).collect::<Vec<_>>(), -1);
            let nb = padd(&xb, &pa, -1);
            (pa, pb) = (na, nb);
        }
        let a2 = pmul(&a, &a);
        let b2 = pmul(&b, &b);
        s = padd(&a2, &b2.iter().map(|x| x * &BigInt::from(p)).collect::<Vec<_>>(), -1);
        while s.last().is_some_and(BigInt::is_zero) {
            s.pop();
        }
    }
    s
}

#[test]
fn tampered_steps_cuts_and_lattices_are_refused() {
    let c = &mut ctx();
    // X⁴ + 1 over Q(√3): irreducible, proved by lattice steps.
    let t = field(c, &[-3, 0, 1]);
    let k = t.top();
    let f = poly(c, &k, &[&[1], &[0], &[0], &[0], &[1]]);
    let good = run(c, &k, &f);
    let Route::Lattice(z) = &good.route else {
        panic!("expected the lattice route");
    };
    assert!(!z.steps.is_empty());
    let tamper = |change: &dyn Fn(&mut Lattice)| {
        let mut forged = good.clone();
        if let Route::Lattice(m) = &mut forged.route {
            change(m);
        }
        forged
    };
    let reason = |c: &mut Ctx, forged: &NumberFieldFactorization| {
        verify_over_number_field(c, &k, &f, forged).unwrap_err().reason
    };
    let u = tamper(&|m| m.steps[0].backward[0][0] = &m.steps[0].backward[0][0] + &BigInt::ONE);
    assert_eq!(reason(c, &u), "stage lattice inside the reduced one");
    let low = tamper(&|m| m.steps[0].low = 0);
    assert_eq!(reason(c, &low), "window above the bound");
    let kernel = tamper(&|m| m.levels[0].backward[0][0] = &m.levels[0].backward[0][0] + &BigInt::ONE);
    assert_eq!(reason(c, &kernel), "reconstruction lattice contains the kernel");
    // S₅ over Q(√2): a step that keeps two or more rows may not cut one more.
    let t = field(c, &[-2, 0, 1]);
    let k = t.top();
    let s = swinnerton_dyer(&[2, 3, 5, 7, 11]);
    let ring = k.tower.ring(1, "x").unwrap();
    let mut cs = Vec::new();
    for v in &s {
        cs.push(from_coordinates(c, &k, &[Rational::integer(v.clone()), Rational::zero()]).unwrap());
    }
    let f = ring.make(c, cs).unwrap();
    let good = run(c, &k, &f);
    let Route::Lattice(z) = &good.route else {
        panic!("expected the lattice route");
    };
    let i = z
        .steps
        .iter()
        .position(|s| s.kept >= 2)
        .expect("a step keeping two rows");
    let mut forged = good.clone();
    if let Route::Lattice(m) = &mut forged.route {
        m.steps[i].kept -= 1;
    }
    assert_eq!(
        verify_over_number_field(c, &k, &f, &forged).unwrap_err().reason,
        "Gram-Schmidt cut"
    );
}

/// G2b's certificate on the proof wire (9A G2c): read back, re-encoded the same, and replayed without producers.
fn round_trip(
    c: &mut Ctx,
    t: &AlgebraicTower<RationalField>,
    f: &Poly<Alg<Rational>>,
    result: &NumberFieldFactorization,
) {
    use crate::proof::ef_wire::{number_field_factorization, read_number_field_factorization};
    let node = number_field_factorization(result).unwrap();
    let back = read_number_field_factorization(c, t, t.height(), &node).unwrap();
    assert_eq!(number_field_factorization(&back).unwrap(), node);
    let mut replay = ctx();
    replay.forbid_producers();
    verify_over_number_field(&mut replay, &t.top(), f, &back).unwrap();
}

#[test]
fn every_route_survives_the_proof_wire() {
    let c = &mut ctx();
    // The lattice: X⁴ + 1 over Q(√3).
    let t = field(c, &[-3, 0, 1]);
    let f = poly(c, &t.top(), &[&[1], &[0], &[0], &[0], &[1]]);
    let result = run(c, &t.top(), &f);
    assert!(is_lattice(&result));
    round_trip(c, &t, &f, &result);
    // Degree patterns: X³ + X + γ + 1 over Y³ − 3Y − 4.
    let t = field(c, &[-4, -3, 0, 1]);
    let f = poly(c, &t.top(), &[&[1, 1], &[1], &[0], &[1]]);
    let result = run(c, &t.top(), &f);
    round_trip(c, &t, &f, &result);
    // Trager's norms (3n < d): X² − 2 over Q(2^{1/8}).
    let t = field(c, &[-2, 0, 0, 0, 0, 0, 0, 0, 1]);
    let f = poly(c, &t.top(), &[&[-2], &[0], &[1]]);
    let result = run(c, &t.top(), &f);
    assert!(matches!(result.route, Route::Trager(_)));
    round_trip(c, &t, &f, &result);
    // A tower through its presentation: X⁴ − 10X² + 1 over Q(√2)(√3).
    let t = quadratic_tower(c, &[2, 3]);
    let f = rational_poly(c, &t.top(), &[1, 0, -10, 0, 1].map(BigInt::from));
    let result = run(c, &t.top(), &f);
    assert!(matches!(result.route, Route::Presented(_)));
    round_trip(c, &t, &f, &result);
    // Linear: X + 1.
    let t = field(c, &[-2, 0, 1]);
    let f = poly(c, &t.top(), &[&[1], &[1]]);
    let result = run(c, &t.top(), &f);
    round_trip(c, &t, &f, &result);
}
