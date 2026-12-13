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

fn prime(c: &mut Ctx, p: u64) -> Fq {
    Fq::prime(c, &BigInt::from(p)).unwrap()
}

fn ext2(c: &mut Ctx, p: u64, m: &[u64]) -> Fq {
    let f = prime(c, p);
    let ring = PolyRing::new(f.clone(), "rho").unwrap();
    let modulus = ring.make(c, m.iter().map(|v| FqE::W(*v)).collect()).unwrap();
    Fq::extension_proven(c, &f, "rho", &modulus).unwrap()
}

/// The polynomial whose coefficients are the field elements of the given indices, low first.
fn poly(c: &mut Ctx, r: &PolyRing<Fq>, indices: &[u64]) -> Poly<FqE> {
    let coefficients = indices
        .iter()
        .map(|i| r.base.element(c, &BigInt::from(*i)).unwrap())
        .collect();
    r.make(c, coefficients).unwrap()
}

/// TypeScript's splitting loop, literally: every s in index order, every component split by gcd(component, b − s).
fn typescript_square_free(c: &mut Ctx, r: &PolyRing<Fq>, input: &Poly<FqE>) -> Vec<Poly<FqE>> {
    let f = &r.base;
    let n = input.degree() as usize;
    let x = r.x(c).unwrap();
    let xq = pow_mod(c, r, &x, f.size(), input).unwrap();
    let mut columns = Vec::new();
    let mut power = r.one();
    for j in 0..n {
        let mut column = Vec::new();
        for i in 0..n {
            let v = power.coefficient(i).cloned().unwrap_or_else(|| f.zero());
            column.push(if i == j { f.sub(c, &v, &f.one()).unwrap() } else { v });
        }
        columns.push(column);
        let t = r.mul(c, &power, &xq).unwrap();
        power = divide(c, r, &t, input).unwrap().remainder;
    }
    let matrix = (0..n)
        .map(|i| columns.iter().map(|col| col[i].clone()).collect())
        .collect();
    let system = LinearSystem {
        columns: n,
        matrix,
        rhs: vec![f.zero(); n],
    };
    let Outcome::Consistent { nullspace, .. } = solve_linear_system(c, f, &system).unwrap().outcome else {
        panic!()
    };
    let mut factors = vec![input.clone()];
    let size = f.size().to_u64().unwrap();
    for vector in &nullspace {
        let b = r.make(c, vector.clone()).unwrap();
        let mut next = Vec::new();
        for factor in &factors {
            let mut components = vec![factor.clone()];
            let mut index = 0;
            while index < size && components.iter().any(|g| g.degree() > 1) {
                let s = f.element(c, &BigInt::from(index)).unwrap();
                let sc = r.constant(c, s).unwrap();
                let shifted = r.sub(c, &b, &sc).unwrap();
                let mut split = Vec::new();
                for component in &components {
                    let g = positive_bezout(c, r, component, &shifted).unwrap().gcd;
                    if g.degree() > 0 && g.degree() < component.degree() {
                        let rest = exact_divide(c, r, component, &g).unwrap();
                        split.push(g);
                        split.push(rest);
                    } else {
                        split.push(component.clone());
                    }
                }
                components = split;
                index += 1;
            }
            next.extend(components);
        }
        factors = next;
    }
    factors
}

fn factors_of(proof: &FqFactorization) -> Vec<(Poly<FqE>, u64)> {
    match proof {
        FqFactorization::Zero => Vec::new(),
        FqFactorization::Factors { factors, .. } => {
            factors.iter().map(|f| (f.polynomial.clone(), f.multiplicity)).collect()
        }
    }
}

#[test]
fn small_factorizations() {
    let mut c = ctx();
    let r = PolyRing::new(prime(&mut c, 3), "x").unwrap();
    // 2(x + 1)²(x + 2) over F_3, and x³ − 1 = (x + 2)³ (inseparable).
    let x1 = poly(&mut c, &r, &[1, 1]);
    let x2 = poly(&mut c, &r, &[2, 1]);
    let two = poly(&mut c, &r, &[2]);
    let sq = r.mul(&mut c, &x1, &x1).unwrap();
    let t = r.mul(&mut c, &sq, &x2).unwrap();
    let f = r.mul(&mut c, &t, &two).unwrap();
    let FqFactorization::Factors { unit, factors } = factor_fq(&mut c, &r, &f).unwrap() else {
        panic!()
    };
    assert_eq!(unit, FqE::W(2));
    let found: Vec<_> = factors.iter().map(|f| (f.polynomial.clone(), f.multiplicity)).collect();
    // gcd(f, f′) = x + 1 is recursed first, then f / gcd = (x + 1)(x + 2), merging x + 1.
    assert_eq!(found, vec![(x1, 2), (x2, 1)]);
    let cube = poly(&mut c, &r, &[2, 0, 0, 1]);
    assert_eq!(
        factors_of(&factor_fq(&mut c, &r, &cube).unwrap()),
        vec![(poly(&mut c, &r, &[2, 1]), 3)]
    );
    assert_eq!(factor_fq(&mut c, &r, &r.zero()).unwrap(), FqFactorization::Zero);
    // x² + 1 is irreducible over F_3.
    let irreducible = poly(&mut c, &r, &[1, 0, 1]);
    assert_eq!(
        factors_of(&factor_fq(&mut c, &r, &irreducible).unwrap()),
        vec![(irreducible, 1)]
    );
}

#[test]
fn root_finding_reproduces_typescripts_order() {
    let mut c = ctx();
    let fields = [
        prime(&mut c, 2),
        prime(&mut c, 3),
        prime(&mut c, 5),
        prime(&mut c, 7),
        ext2(&mut c, 2, &[1, 1, 1]),
        ext2(&mut c, 3, &[1, 0, 1]),
    ];
    let mut compared = 0;
    for f in fields {
        let r = PolyRing::new(f.clone(), "x").unwrap();
        let q = f.size().to_u64().unwrap();
        // Deterministic pseudo-random monic polynomials of degrees 2 to 9.
        let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
        for degree in 2..=9u64 {
            for _ in 0..6 {
                let mut indices = Vec::new();
                for _ in 0..degree {
                    state = state
                        .wrapping_mul(6_364_136_223_846_793_005)
                        .wrapping_add(1_442_695_040_888_963_407);
                    indices.push((state >> 33) % q);
                }
                indices.push(1);
                let p = poly(&mut c, &r, &indices);
                let derivative = r.derivative(&mut c, &p).unwrap();
                if derivative.is_zero() || positive_bezout(&mut c, &r, &p, &derivative).unwrap().gcd.degree() > 0 {
                    continue;
                }
                let expected = typescript_square_free(&mut c, &r, &p);
                let actual = square_free_factors(&mut c, &r, &p).unwrap();
                assert_eq!(actual, expected, "q = {q}, input {p:?}");
                compared += 1;
            }
        }
    }
    assert!(compared > 100, "only {compared} square-free cases compared");
}

#[test]
fn products_of_many_linear_factors_split_completely() {
    let mut c = ctx();
    for f in [
        prime(&mut c, 7),
        ext2(&mut c, 2, &[1, 1, 1]),
        ext2(&mut c, 3, &[1, 0, 1]),
    ] {
        let r = PolyRing::new(f.clone(), "x").unwrap();
        // x^q − x: every element of F_q once.
        let q = f.size().to_u64().unwrap();
        let mut indices = vec![0u64; q as usize + 1];
        indices[q as usize] = 1;
        let m1 = r.base.of_integer(&mut c, &BigInt::from(-1)).unwrap();
        let minus_one = r.base.index(&mut c, &m1).unwrap();
        indices[1] = minus_one.to_u64().unwrap();
        let p = poly(&mut c, &r, &indices);
        let factors = factors_of(&factor_fq(&mut c, &r, &p).unwrap());
        assert_eq!(factors.len() as u64, q);
        assert!(factors.iter().all(|(g, m)| g.degree() == 1 && *m == 1));
        assert_eq!(
            square_free_factors(&mut c, &r, &p).unwrap(),
            typescript_square_free(&mut c, &r, &p)
        );
    }
}

#[test]
fn a_forged_factorization_is_refused() {
    let mut c = ctx();
    let r = PolyRing::new(prime(&mut c, 5), "x").unwrap();
    let p = poly(&mut c, &r, &[6 % 5, 5 % 5, 1]);
    let proof = factor_fq(&mut c, &r, &p).unwrap();
    let FqFactorization::Factors { unit, mut factors } = proof else {
        panic!()
    };
    factors[0].multiplicity += 1;
    let forged = FqFactorization::Factors { unit, factors };
    assert!(verify_factor_fq(&mut c, &r, &p, &forged).is_err());
}
