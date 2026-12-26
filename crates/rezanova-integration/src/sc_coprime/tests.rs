// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

extern crate std;

use rezanova_bigint::BigInt;

use super::*;
use crate::alg_factor::{TragerBase, check_level};
use crate::algebraic::AlgebraicTower;
use crate::execution::Limits;
use crate::field::Field;
use crate::proof::alg_wire as w;
use crate::proof::tree::{self, TREE_BOUNDS};

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn replay() -> Ctx {
    let mut c = ctx();
    c.forbid_producers();
    c
}

type T = AlgebraicTower<SymbolicConstants>;
type V = Alg<Element>;
/// A level's name and its relation's coefficients, built over the tower so far.
type Relation<'a> = (&'a str, &'a dyn Fn(&mut Ctx, &T) -> Vec<V>);

/// Q(c₁, …, c_k) with levels given lowest coefficient first over the field below, each admitted (Trager's
/// factorization above height one), and the levels replayed without producers.
fn tower(c: &mut Ctx, k: usize, relations: &[Relation<'_>]) -> T {
    let mut t = AlgebraicTower::new(SymbolicConstants::new(k).unwrap());
    for (name, coefficients) in relations {
        let h = t.height();
        let cs = coefficients(c, &t);
        let relation = t.ring(h, name).unwrap().make(c, cs).unwrap();
        crate::alg_factor::extend(c, &mut t, name, relation).unwrap();
    }
    t.verify_with(&mut replay(), &mut check_level).unwrap();
    t
}

/// The constant c_{i+1} at height h.
fn sym(c: &mut Ctx, t: &T, h: usize, i: usize) -> V {
    let v = t.base().symbol(c, i).unwrap();
    t.field(h).unwrap().base(c, v).unwrap()
}

/// The generator of level g at height h ≥ g.
fn gen_at(c: &mut Ctx, t: &T, h: usize, g: usize) -> V {
    let mut v = t.field(g).unwrap().generator(c).unwrap();
    for j in g + 1..=h {
        v = t.field(j).unwrap().embed(c, v).unwrap();
    }
    v
}

fn int(c: &mut Ctx, t: &T, h: usize, n: i64) -> V {
    t.field(h).unwrap().of_integer(c, &BigInt::from(n)).unwrap()
}

/// Σ terms, each a product of factors, at height h.
fn sum(c: &mut Ctx, t: &T, h: usize, terms: &[Vec<V>]) -> V {
    let k = t.field(h).unwrap();
    let mut out = k.zero();
    for factors in terms {
        let mut p = k.one();
        for f in factors {
            p = k.mul(c, &p, f).unwrap();
        }
        out = k.add(c, &out, &p).unwrap();
    }
    out
}

fn poly(c: &mut Ctx, t: &T, cs: Vec<V>) -> P {
    t.ring(t.height(), "x").unwrap().make(c, cs).unwrap()
}

fn mul_all(c: &mut Ctx, t: &T, ps: &[P]) -> P {
    let r = t.ring(t.height(), "x").unwrap();
    let mut out = r.one();
    for p in ps {
        out = r.mul(c, &out, p).unwrap();
    }
    out
}

/// The GCD through the base's trait (the sparse modular route with its certificate), checked with producers refused;
/// returns it with its witness and the two times in milliseconds.
fn traced(t: &T, a: &P, b: &P) -> (P, GcdWitness<V>, f64, f64) {
    let r = t.ring(t.height(), "x").unwrap();
    let started = std::time::Instant::now();
    let (g, witness) = SymbolicConstants::gcd(&mut ctx(), &r, a, b).unwrap();
    let produced = started.elapsed().as_secs_f64() * 1000.0;
    let started = std::time::Instant::now();
    SymbolicConstants::check_gcd(&mut replay(), &r, a, b, &g, &witness).unwrap();
    let replayed = started.elapsed().as_secs_f64() * 1000.0;
    assert!(matches!(witness, GcdWitness::Coprime { .. }), "the modular route");
    (g, witness, produced, replayed)
}

fn alpha_squared(c: &mut Ctx, t: &T, value: &dyn Fn(&mut Ctx, &T) -> V) -> Vec<V> {
    let v = value(c, t);
    let k = t.field(0).unwrap();
    vec![k.neg(c, &v).unwrap(), k.zero(), k.one()]
}

#[test]
fn the_reviews_fixture_nine_has_gcd_x_plus_alpha_with_a_certificate_that_replays() {
    let c = &mut ctx();
    // α² = c + 1.
    let t = tower(
        c,
        1,
        &[("a", &|c, t| {
            alpha_squared(c, t, &|c, t| {
                let s = sym(c, t, 0, 0);
                let one = int(c, t, 0, 1);
                sum(c, t, 0, &[vec![s], vec![one]])
            })
        })],
    );
    let (alpha, s) = (gen_at(c, &t, 1, 1), sym(c, &t, 1, 0));
    let one = int(c, &t, 1, 1);
    let seventeen = int(c, &t, 1, 17);
    let shift = sum(c, &t, 1, &[vec![s.clone()], vec![seventeen, alpha.clone()]]);
    let common = poly(c, &t, vec![alpha.clone(), one.clone()]);
    let first = poly(c, &t, vec![shift, one.clone()]);
    let second = poly(c, &t, vec![s, one]);
    let f1 = mul_all(c, &t, &[common.clone(), first.clone()]);
    let f2 = mul_all(c, &t, &[common.clone(), second.clone()]);
    let (g, witness, ..) = traced(&t, &f1, &f2);
    assert_eq!(g, common);
    let GcdWitness::Coprime {
        quotient_a,
        quotient_b,
        witnesses,
    } = &witness
    else {
        panic!("coprime witness");
    };
    assert_eq!((quotient_a, quotient_b), (&first, &second));
    let [wit] = witnesses.as_slice() else {
        panic!("one witness");
    };
    assert_ne!(wit.prime, 17, "17 makes the cofactors coincide");
    let r = t.ring(1, "x").unwrap();
    let rc = &mut replay();
    // Tampered: a changed cofactor, a wrong root, the unlucky prime 17 (the images share x + c: GCD not one), a point
    // where α² = c + 1 has no root, a witness with the wrong number of constants.
    let mut changed = witness.clone();
    if let GcdWitness::Coprime { quotient_a, .. } = &mut changed {
        *quotient_a = second.clone();
    }
    assert!(SymbolicConstants::check_gcd(rc, &r, &f1, &f2, &g, &changed).is_err());
    let with = |w: CoprimeWitness| GcdWitness::Coprime {
        quotient_a: first.clone(),
        quotient_b: second.clone(),
        witnesses: vec![w],
    };
    let wrong_root = CoprimeWitness {
        roots: vec![(wit.roots[0] + 1) % wit.prime],
        ..wit.clone()
    };
    assert!(SymbolicConstants::check_gcd(rc, &r, &f1, &f2, &g, &with(wrong_root)).is_err());
    // At p = 17, c = 3: α² = 4, α = 2; the cofactors x + 3 + 34 and x + 3 coincide.
    let unlucky = CoprimeWitness {
        prime: 17,
        constants: vec![3],
        roots: vec![2],
        others: Vec::new(),
    };
    let err = SymbolicConstants::check_gcd(rc, &r, &f1, &f2, &g, &with(unlucky)).unwrap_err();
    assert_eq!(err.reason, "coprimality witness images");
    let good_small = CoprimeWitness {
        prime: 19,
        constants: vec![3],
        roots: vec![2],
        others: Vec::new(),
    };
    SymbolicConstants::check_gcd(rc, &r, &f1, &f2, &g, &with(good_small.clone())).unwrap();
    // A cofactor still coprime to the other at the witness (x + c + 17α + 1 against x + c at p = 19, c = 3, α = 2)
    // but no longer a cofactor: only the products refuse it.
    let shifted = r.add(c, &first, &r.one()).unwrap();
    let off = GcdWitness::Coprime {
        quotient_a: shifted,
        quotient_b: second.clone(),
        witnesses: vec![good_small.clone()],
    };
    let err = SymbolicConstants::check_gcd(rc, &r, &f1, &f2, &g, &off).unwrap_err();
    assert_eq!(err.reason, "GCD cofactor products");
    let composite = CoprimeWitness {
        prime: 21,
        ..good_small.clone()
    };
    assert!(SymbolicConstants::check_gcd(rc, &r, &f1, &f2, &g, &with(composite)).is_err());
    let short = CoprimeWitness {
        constants: Vec::new(),
        ..good_small
    };
    assert!(SymbolicConstants::check_gcd(rc, &r, &f1, &f2, &g, &with(short)).is_err());
    let none = GcdWitness::Coprime {
        quotient_a: first.clone(),
        quotient_b: second.clone(),
        witnesses: Vec::new(),
    };
    assert!(SymbolicConstants::check_gcd(rc, &r, &f1, &f2, &g, &none).is_err());
    // A wrong GCD: 1 with the inputs as cofactors, which share x + α (no witness can exist; a forged one fails).
    let forged = GcdWitness::Coprime {
        quotient_a: f1.clone(),
        quotient_b: f2.clone(),
        witnesses: vec![CoprimeWitness {
            prime: 19,
            constants: vec![3],
            roots: vec![2],
            others: Vec::new(),
        }],
    };
    assert!(SymbolicConstants::check_gcd(rc, &r, &f1, &f2, &r.one(), &forged).is_err());
}

/// A witness at a place where a cofactor's leading coefficient vanishes is refused: over Q(c)(√c),
/// q_a = (c − 3)x + 1 and q_b = x + α, at c = 3 (α = ±√3 must exist modulo p).
#[test]
fn a_witness_where_a_leading_coefficient_vanishes_is_refused() {
    let c = &mut ctx();
    let t = tower(c, 1, &[("a", &|c, t| alpha_squared(c, t, &|c, t| sym(c, t, 0, 0)))]);
    let (alpha, s) = (gen_at(c, &t, 1, 1), sym(c, &t, 1, 0));
    let (one, minus_three) = (int(c, &t, 1, 1), int(c, &t, 1, -3));
    let lead = sum(c, &t, 1, &[vec![s], vec![minus_three]]);
    let qa = poly(c, &t, vec![one.clone(), lead]);
    let qb = poly(c, &t, vec![alpha, one]);
    let field = t.field(1).unwrap();
    // 3 is a square modulo 11 (5² = 25 = 3).
    let at_three = CoprimeWitness {
        prime: 11,
        constants: vec![3],
        roots: vec![5],
        others: Vec::new(),
    };
    let err = check_coprime(&mut replay(), &field, &qa, &qb, &at_three).unwrap_err();
    assert_eq!(err.reason, "coprimality witness images");
    let elsewhere = CoprimeWitness {
        prime: 11,
        constants: vec![4],
        roots: vec![2],
        others: Vec::new(),
    };
    check_coprime(&mut replay(), &field, &qa, &qb, &elsewhere).unwrap();
    let found = find_witness(&mut ctx(), &field, &qa, &qb, 1).unwrap().unwrap();
    check_coprime(&mut replay(), &field, &qa, &qb, &found).unwrap();
}

/// The review's fixture F11: over α² = c, f = (x − α)²(x − 1)(x − c). Yun's decomposition is (x − 1)(x − c) once and
/// x − α twice; one witness proves (x − 1)(x − c)(x − α) square-free, and a witness at c = 1 (where (x − 1)(x − c)
/// loses square-freeness) is refused.
#[test]
fn the_reviews_fixture_eleven_decomposes_by_yun_with_one_witness() {
    let c = &mut ctx();
    let t = tower(c, 1, &[("a", &|c, t| alpha_squared(c, t, &|c, t| sym(c, t, 0, 0)))]);
    let (alpha, s) = (gen_at(c, &t, 1, 1), sym(c, &t, 1, 0));
    let k = t.field(1).unwrap();
    let (one, minus_one) = (int(c, &t, 1, 1), int(c, &t, 1, -1));
    let minus_alpha = k.neg(c, &alpha).unwrap();
    let minus_s = k.neg(c, &s).unwrap();
    let root = poly(c, &t, vec![minus_alpha, one.clone()]);
    let p1 = poly(c, &t, vec![minus_one, one.clone()]);
    let pc = poly(c, &t, vec![minus_s, one]);
    let f = mul_all(c, &t, &[root.clone(), root.clone(), p1.clone(), pc.clone()]);
    let r = t.ring(1, "x").unwrap();
    let d = square_free_decomposition(&mut ctx(), &r, &f).unwrap();
    let once = mul_all(c, &t, &[p1.clone(), pc.clone()]);
    assert_eq!(
        d.factors,
        [
            SquareFreeFactor {
                factor: once,
                multiplicity: 1
            },
            SquareFreeFactor {
                factor: root.clone(),
                multiplicity: 2
            }
        ]
    );
    verify_square_free_decomposition(&mut replay(), &r, &f, &d).unwrap();
    // The generic Musser decomposition agrees (the decomposition is unique).
    let musser = crate::square_free::square_free(c, &r, &f).unwrap();
    assert_eq!(musser.factors, d.factors);
    // Tampered: the witness moved to c = 1 (α = 1), merged parts, a dropped witness.
    let mut moved = d.clone();
    moved.witness = Some(CoprimeWitness {
        prime: 2_147_483_647,
        constants: vec![1],
        roots: vec![1],
        others: Vec::new(),
    });
    assert!(verify_square_free_decomposition(&mut replay(), &r, &f, &moved).is_err());
    let mut merged = d.clone();
    merged.factors[1].multiplicity = 1;
    assert!(verify_square_free_decomposition(&mut replay(), &r, &f, &merged).is_err());
    let mut dropped = d.clone();
    dropped.witness = None;
    assert!(verify_square_free_decomposition(&mut replay(), &r, &f, &dropped).is_err());
    // Parts that are still square-free together but no longer multiply back to f (x − c dropped): only the product
    // refuses them.
    let mut short = d.clone();
    short.factors[0].factor = p1.clone();
    let err = verify_square_free_decomposition(&mut replay(), &r, &f, &short).unwrap_err();
    assert_eq!(err.reason, "square-free product");
    // A square-free input is its own decomposition; (x − α)²·(x + c) has no square-free witness for itself.
    let sf = square_free_decomposition(&mut ctx(), &r, &pc).unwrap();
    assert_eq!(sf.factors.len(), 1);
    assert!(sf.witness.is_none());
    verify_square_free_decomposition(&mut replay(), &r, &pc, &sf).unwrap();
    let squared = mul_all(c, &t, &[root.clone(), root.clone(), pc.clone()]);
    let derivative = r.derivative(c, &squared).unwrap();
    assert!(
        find_witness(&mut ctx(), &k, &squared, &derivative, 3)
            .unwrap()
            .is_none()
    );
}

/// The reading's Yun fixture Y1: over z² = t, F = (x − z)²(x + t)³(x² + zx + 1) decomposes as x² + zx + 1 once,
/// x − z twice and x + t three times, with one witness for the product of the parts.
#[test]
fn the_readings_yun_fixture_decomposes_with_one_witness() {
    let c = &mut ctx();
    let t = tower(c, 1, &[("z", &|c, t| alpha_squared(c, t, &|c, t| sym(c, t, 0, 0)))]);
    let (z, u) = (gen_at(c, &t, 1, 1), sym(c, &t, 1, 0));
    let k = t.field(1).unwrap();
    let one = int(c, &t, 1, 1);
    let minus_z = k.neg(c, &z).unwrap();
    let a1 = poly(c, &t, vec![one.clone(), z, one.clone()]);
    let a2 = poly(c, &t, vec![minus_z, one.clone()]);
    let a3 = poly(c, &t, vec![u, one]);
    let f = mul_all(
        c,
        &t,
        &[a1.clone(), a2.clone(), a2.clone(), a3.clone(), a3.clone(), a3.clone()],
    );
    let r = t.ring(1, "x").unwrap();
    let d = square_free_decomposition(&mut ctx(), &r, &f).unwrap();
    let parts: Vec<(P, u64)> = d.factors.iter().map(|x| (x.factor.clone(), x.multiplicity)).collect();
    assert_eq!(parts, [(a1, 1), (a2, 2), (a3, 3)]);
    assert!(d.witness.is_some());
    verify_square_free_decomposition(&mut replay(), &r, &f, &d).unwrap();
}

/// van Hoeij and Monagan 2002 (p. 6), over Q(c) with a constant-free cubic m = z³ + 3z² − 46z + 1: the GCD
/// x − (α² + 23α + 50)/91 has the denominator 91 = 7·13, rebuilt by rational reconstruction across primes.
#[test]
fn a_gcd_with_a_rational_denominator_over_a_cubic() {
    let c = &mut ctx();
    let t = tower(
        c,
        1,
        &[("z", &|c, t| {
            let n = |c: &mut Ctx, v: i64| int(c, t, 0, v);
            vec![n(c, 1), n(c, -46), n(c, 3), n(c, 1)]
        })],
    );
    let alpha = gen_at(c, &t, 1, 1);
    let n = |c: &mut Ctx, v: i64| int(c, &t, 1, v);
    let a2 = sum(c, &t, 1, &[vec![alpha.clone(), alpha.clone()]]);
    let (one, two, eight, eleven) = (n(c, 1), n(c, 2), n(c, 8), n(c, 11));
    let (minus_one, minus_two) = (n(c, -1), n(c, -2));
    let c1 = sum(
        c,
        &t,
        1,
        &[
            vec![minus_two.clone(), a2.clone()],
            vec![eight, alpha.clone()],
            vec![two],
        ],
    );
    let c0 = sum(
        c,
        &t,
        1,
        &[
            vec![minus_one.clone(), a2.clone()],
            vec![eleven, alpha.clone()],
            vec![minus_one.clone()],
        ],
    );
    let f1 = poly(c, &t, vec![c0, c1, minus_two.clone(), one.clone()]);
    let f2 = poly(c, &t, vec![one.clone(), minus_one, minus_two, one.clone()]);
    let k = t.field(1).unwrap();
    let minus_91 = n(c, -91);
    let inverse = k.inverse(c, &minus_91).unwrap();
    let (twenty_three, fifty) = (n(c, 23), n(c, 50));
    let g0 = sum(
        c,
        &t,
        1,
        &[
            vec![inverse.clone(), a2],
            vec![inverse.clone(), twenty_three, alpha],
            vec![inverse, fifty],
        ],
    );
    assert_eq!(traced(&t, &f1, &f2).0, poly(c, &t, vec![g0, one]));
}

/// Fixtures from the papers over one extension: Javadi and Monagan's Example 2 (two constants, the worked run), 8
/// (normalization), 10 (equal inputs: constant cofactors, no witness), and van Hoeij and Monagan's ISSAC 2004 run.
#[test]
fn fixtures_from_the_papers_over_one_extension() {
    let c = &mut ctx();
    // J Example 2: z² + st − 1 over Q(s, t) (s = c₁, t = c₂); g = x² + (1/(2t))zx + st + 5,
    // a = 3zx − 3x + 5t + 10s − 1, b = 3zx − 3x + 10s + 4.
    let t = tower(
        c,
        2,
        &[("z", &|c, t| {
            let (s, u) = (sym(c, t, 0, 0), sym(c, t, 0, 1));
            let minus_one = int(c, t, 0, -1);
            let k = t.field(0).unwrap();
            vec![sum(c, t, 0, &[vec![s, u], vec![minus_one]]), k.zero(), k.one()]
        })],
    );
    let (z, s, u) = (gen_at(c, &t, 1, 1), sym(c, &t, 1, 0), sym(c, &t, 1, 1));
    let k = t.field(1).unwrap();
    let n = |c: &mut Ctx, v: i64| int(c, &t, 1, v);
    let two = n(c, 2);
    let two_u = k.mul(c, &two, &u).unwrap();
    let half_over_u = k.inverse(c, &two_u).unwrap();
    let g = {
        let (one, five) = (n(c, 1), n(c, 5));
        let c0 = sum(c, &t, 1, &[vec![s.clone(), u.clone()], vec![five]]);
        let c1 = k.mul(c, &half_over_u, &z).unwrap();
        poly(c, &t, vec![c0, c1, one])
    };
    let lin = |c: &mut Ctx, constant: V| {
        let (three, minus_three) = (n(c, 3), n(c, -3));
        let c1 = sum(c, &t, 1, &[vec![three, z.clone()], vec![minus_three]]);
        poly(c, &t, vec![constant, c1])
    };
    let ca = {
        let (five, ten, minus_one) = (n(c, 5), n(c, 10), n(c, -1));
        sum(
            c,
            &t,
            1,
            &[vec![five, u.clone()], vec![ten, s.clone()], vec![minus_one]],
        )
    };
    let cb = {
        let (ten, four) = (n(c, 10), n(c, 4));
        sum(c, &t, 1, &[vec![ten, s.clone()], vec![four]])
    };
    let (a, b) = (lin(c, ca), lin(c, cb));
    let (f1, f2) = (mul_all(c, &t, &[g.clone(), a]), mul_all(c, &t, &[g.clone(), b]));
    let (found, ..) = traced(&t, &f1, &f2);
    assert_eq!(found, g);

    // J Example 8: z² − s − t, f̌₁ = (x − s + 1)ǧ, f̌₂ = (x + t + s)ǧ, ǧ = (15s + t)x² + 12s²xz + 40st.
    let t = tower(
        c,
        2,
        &[("z", &|c, t| {
            alpha_squared(c, t, &|c, t| {
                let (s, u) = (sym(c, t, 0, 0), sym(c, t, 0, 1));
                sum(c, t, 0, &[vec![s], vec![u]])
            })
        })],
    );
    let (z, s, u) = (gen_at(c, &t, 1, 1), sym(c, &t, 1, 0), sym(c, &t, 1, 1));
    let n = |c: &mut Ctx, v: i64| int(c, &t, 1, v);
    let gc = {
        let (fifteen, twelve, forty) = (n(c, 15), n(c, 12), n(c, 40));
        let c2 = sum(c, &t, 1, &[vec![fifteen, s.clone()], vec![u.clone()]]);
        let c1 = sum(c, &t, 1, &[vec![twelve, s.clone(), s.clone(), z.clone()]]);
        let c0 = sum(c, &t, 1, &[vec![forty, s.clone(), u.clone()]]);
        poly(c, &t, vec![c0, c1, c2])
    };
    let (one, minus_one) = (n(c, 1), n(c, -1));
    let a0 = sum(c, &t, 1, &[vec![minus_one, s.clone()], vec![one.clone()]]);
    let b0 = sum(c, &t, 1, &[vec![u.clone()], vec![s.clone()]]);
    let (pa, pb) = (poly(c, &t, vec![a0, one.clone()]), poly(c, &t, vec![b0, one]));
    let (f1, f2) = (mul_all(c, &t, &[pa, gc.clone()]), mul_all(c, &t, &[pb, gc.clone()]));
    let (found, ..) = traced(&t, &f1, &f2);
    let r = t.ring(1, "x").unwrap();
    assert_eq!(found, monic(c, &r, &gc).unwrap());

    // J Example 10 (thesis Example 3.5): f₁ = f₂ = zx + t + 1 over z² − t − 14 (t = c₁): constant cofactors.
    let t = tower(
        c,
        1,
        &[("z", &|c, t| {
            alpha_squared(c, t, &|c, t| {
                let (u, fourteen) = (sym(c, t, 0, 0), int(c, t, 0, 14));
                sum(c, t, 0, &[vec![u], vec![fourteen]])
            })
        })],
    );
    let (z, u, one) = (gen_at(c, &t, 1, 1), sym(c, &t, 1, 0), int(c, &t, 1, 1));
    let c0 = sum(c, &t, 1, &[vec![u], vec![one]]);
    let f = poly(c, &t, vec![c0, z]);
    let (found, witness, ..) = traced(&t, &f, &f);
    let r = t.ring(1, "x").unwrap();
    assert_eq!(found, monic(c, &r, &f).unwrap());
    assert!(matches!(witness, GcdWitness::Coprime { witnesses, .. } if witnesses.is_empty()));

    // vH–M ISSAC 2004: z² − t, f₁ = (x + z)(x − 2tz/3 + 5/t), f₂ = (zx + 1)(x − 2tz/3 + 5/t).
    let t = tower(c, 1, &[("z", &|c, t| alpha_squared(c, t, &|c, t| sym(c, t, 0, 0)))]);
    let (z, u) = (gen_at(c, &t, 1, 1), sym(c, &t, 1, 0));
    let k = t.field(1).unwrap();
    let n = |c: &mut Ctx, v: i64| int(c, &t, 1, v);
    let minus_three = n(c, -3);
    let third = k.inverse(c, &minus_three).unwrap();
    let over_u = k.inverse(c, &u).unwrap();
    let c0 = {
        let (two, five) = (n(c, 2), n(c, 5));
        sum(c, &t, 1, &[vec![two, third, u.clone(), z.clone()], vec![five, over_u]])
    };
    let one = n(c, 1);
    let g = poly(c, &t, vec![c0, one.clone()]);
    let pa = poly(c, &t, vec![z.clone(), one.clone()]);
    let pb = poly(c, &t, vec![one, z]);
    let (f1, f2) = (mul_all(c, &t, &[pa, g.clone()]), mul_all(c, &t, &[pb, g.clone()]));
    assert_eq!(traced(&t, &f1, &f2).0, g);
}

/// Two extensions: van Hoeij and Monagan's Q(a, b), a² = 2, b² = 3 (over Q(c), whose constant is unused), with GCD
/// x + ab; and Javadi and Monagan's SPARSE-2 family over Q(s, t, u)(z₁)(z₂) for n = 1, 2, 3, whose GCD is x·g (the
/// i = 0 terms vanish: found while checking the fixture).
#[test]
fn fixtures_from_the_papers_over_two_extensions() {
    let c = &mut ctx();
    let constant = |v: i64| {
        move |c: &mut Ctx, t: &T| -> Vec<V> {
            let h = t.height();
            let k = t.field(h).unwrap();
            vec![int(c, t, h, -v), k.zero(), k.one()]
        }
    };
    let t = tower(c, 1, &[("a", &constant(2)), ("b", &constant(3))]);
    let (a, b) = (gen_at(c, &t, 2, 1), gen_at(c, &t, 2, 2));
    let n = |c: &mut Ctx, v: i64| int(c, &t, 2, v);
    let (one, minus_one, minus_two, minus_four, minus_eight) = (n(c, 1), n(c, -1), n(c, -2), n(c, -4), n(c, -8));
    let f1 = {
        let c1 = sum(
            c,
            &t,
            2,
            &[
                vec![a.clone(), b.clone()],
                vec![minus_one.clone(), a.clone()],
                vec![minus_one.clone()],
            ],
        );
        let c0 = sum(
            c,
            &t,
            2,
            &[
                vec![minus_one.clone(), a.clone(), b.clone()],
                vec![minus_two, b.clone()],
            ],
        );
        poly(c, &t, vec![c0, c1, one.clone()])
    };
    let f2 = {
        let c1 = sum(
            c,
            &t,
            2,
            &[
                vec![a.clone(), b.clone()],
                vec![minus_four, a.clone()],
                vec![one.clone()],
            ],
        );
        let c0 = sum(c, &t, 2, &[vec![a.clone(), b.clone()], vec![minus_eight, b.clone()]]);
        poly(c, &t, vec![c0, c1, one.clone()])
    };
    let ab = sum(c, &t, 2, &[vec![a, b]]);
    assert_eq!(traced(&t, &f1, &f2).0, poly(c, &t, vec![ab, one]));

    // SPARSE-2: m₁ = z₁² − (t² + s)z₁ − 5 − 3u, m₂ = z₂² + (s − z₁)z₂ + 3t − u (s, t, u = c₁, c₂, c₃).
    let t = tower(
        c,
        3,
        &[
            ("z", &|c, t| {
                let (s, u, v) = (sym(c, t, 0, 0), sym(c, t, 0, 1), sym(c, t, 0, 2));
                let (m1, m5, m3) = (int(c, t, 0, -1), int(c, t, 0, -5), int(c, t, 0, -3));
                let c1 = sum(c, t, 0, &[vec![m1.clone(), u.clone(), u], vec![m1, s]]);
                let c0 = sum(c, t, 0, &[vec![m5], vec![m3, v]]);
                vec![c0, c1, t.field(0).unwrap().one()]
            }),
            ("y", &|c, t| {
                let (s, u, v, z) = (sym(c, t, 1, 0), sym(c, t, 1, 1), sym(c, t, 1, 2), gen_at(c, t, 1, 1));
                let (three, minus_one) = (int(c, t, 1, 3), int(c, t, 1, -1));
                let c1 = sum(c, t, 1, &[vec![s], vec![minus_one.clone(), z]]);
                let c0 = sum(c, t, 1, &[vec![three, u], vec![minus_one, v]]);
                vec![c0, c1, t.field(1).unwrap().one()]
            }),
        ],
    );
    let ts = [sym(c, &t, 2, 0), sym(c, &t, 2, 1), sym(c, &t, 2, 2)];
    let zs = [gen_at(c, &t, 2, 1), gen_at(c, &t, 2, 2)];
    let k = t.field(2).unwrap();
    let r = t.ring(2, "x").unwrap();
    for n in 1..=3usize {
        // (lead index, offset): g uses T_{i+1}Z_{i+1}, a T_{i+2}Z_{i+2}, b T_{i+3}Z_{i+3} (1-based).
        let family = |c: &mut Ctx, lead: &V, offset: usize| -> P {
            let mut cs = Vec::with_capacity(n + 1);
            for i in 0..n {
                let j = i + offset - 1;
                let coefficient = int(c, &t, 2, i as i64);
                let term = sum(c, &t, 2, &[vec![coefficient, ts[j % 3].clone(), zs[j % 2].clone()]]);
                cs.push(term);
            }
            cs.push(lead.clone());
            poly(c, &t, cs)
        };
        let g = family(c, &ts[0], 1);
        let (a, b) = (family(c, &ts[1], 2), family(c, &ts[2], 3));
        let (f1, f2) = (mul_all(c, &t, &[g.clone(), a]), mul_all(c, &t, &[g.clone(), b]));
        let (found, _, produced, replayed) = traced(&t, &f1, &f2);
        let x = r.x(c).unwrap();
        let xg = r.mul(c, &x, &g).unwrap();
        let expected = monic(c, &r, &xg).unwrap();
        assert_eq!(found, expected, "SPARSE-2 n = {n}");
        let _ = &k;
        std::println!("{produced:9.1} ms gcd, {replayed:9.1} ms check  SPARSE-2 n = {n}");
    }
}

/// g·(cofactors) with g of degree 2 and products of linear cofactors, over α² = c₁ + c₂ and α³ = c₁c₂ + 1 (the study's
/// families), at input degrees 5 to 8: the Euclidean GCD exhausted 2³⁵ units at degree 5 (and at degree 4 over the
/// cube root). Also a cofactor target (a GCD of degree 6 with linear cofactors) and coprime inputs of degree 8.
#[test]
fn gcds_of_degree_five_to_eight_over_one_and_two_constants() {
    let c = &mut ctx();
    let sq = tower(
        c,
        2,
        &[("a", &|c, t| {
            alpha_squared(c, t, &|c, t| {
                let (s, u) = (sym(c, t, 0, 0), sym(c, t, 0, 1));
                sum(c, t, 0, &[vec![s], vec![u]])
            })
        })],
    );
    let cube = tower(
        c,
        2,
        &[("a", &|c, t| {
            let (s, u, one) = (sym(c, t, 0, 0), sym(c, t, 0, 1), int(c, t, 0, -1));
            let k = t.field(0).unwrap();
            let v = sum(c, t, 0, &[vec![s, u], vec![one]]);
            vec![k.neg(c, &v).unwrap(), k.zero(), k.zero(), k.one()]
        })],
    );
    let one_constant = tower(
        c,
        1,
        &[("a", &|c, t| {
            alpha_squared(c, t, &|c, t| {
                let (s, one) = (sym(c, t, 0, 0), int(c, t, 0, 1));
                sum(c, t, 0, &[vec![s], vec![one]])
            })
        })],
    );
    for (name, t) in [
        ("alpha^2 = c + 1", &one_constant),
        ("alpha^2 = c1 + c2", &sq),
        ("alpha^3 = c1 c2 + 1", &cube),
    ] {
        let k = t.field(1).unwrap();
        let symbols = t.base().symbols();
        let alpha = gen_at(c, t, 1, 1);
        let s: Vec<V> = (0..symbols).map(|i| sym(c, t, 1, i)).collect();
        let last = s[symbols - 1].clone();
        let n = |c: &mut Ctx, v: i64| int(c, t, 1, v);
        // g = x² + (α + c₁)x + (c_k·α − 2).
        let g = {
            let (one, minus_two) = (n(c, 1), n(c, -2));
            let c1 = sum(c, t, 1, &[vec![alpha.clone()], vec![s[0].clone()]]);
            let c0 = sum(c, t, 1, &[vec![last.clone(), alpha.clone()], vec![minus_two]]);
            poly(c, t, vec![c0, c1, one])
        };
        // Linear cofactors x + (i·α + j·c₁ + l·c_k + m), distinct for each index.
        let linear = |c: &mut Ctx, i: i64| -> P {
            let (a1, a2, a3, a4) = (n(c, i % 3 + 1), n(c, i - 2), n(c, 2 * i + 1), n(c, 3 * i - 7));
            let v = sum(
                c,
                t,
                1,
                &[
                    vec![a1, alpha.clone()],
                    vec![a2, s[0].clone()],
                    vec![a3, last.clone()],
                    vec![a4],
                ],
            );
            let one = n(c, 1);
            poly(c, t, vec![v, one])
        };
        for degree in 5..=8usize {
            let cofactor = degree - 2;
            let fa: Vec<P> = (0..cofactor as i64).map(|i| linear(c, i)).collect();
            let fb: Vec<P> = (0..cofactor as i64).map(|i| linear(c, i + 20)).collect();
            let a = mul_all(c, t, &[vec![g.clone()], fa].concat());
            let b = mul_all(c, t, &[vec![g.clone()], fb].concat());
            let (found, _, produced, replayed) = traced(t, &a, &b);
            assert_eq!(found, g, "{name}, degree {degree}");
            std::println!("{produced:9.1} ms gcd, {replayed:9.1} ms check  degree {degree}, {name}");
        }
        // A GCD of degree 6 with linear cofactors: the first cofactor is the target.
        let big: Vec<P> = (0..4).map(|i| linear(c, i + 40)).collect();
        let big = mul_all(c, t, &[vec![g.clone()], big].concat());
        let (l1, l2) = (linear(c, 1), linear(c, 2));
        let (a, b) = (mul_all(c, t, &[big.clone(), l1]), mul_all(c, t, &[big.clone(), l2]));
        let (found, _, produced, replayed) = traced(t, &a, &b);
        assert_eq!(found, big);
        std::println!("{produced:9.1} ms gcd, {replayed:9.1} ms check  degree 7, GCD of degree 6, {name}");
        // Coprime inputs of degree 8.
        let a: Vec<P> = (0..8).map(|i| linear(c, i + 60)).collect();
        let b: Vec<P> = (0..8).map(|i| linear(c, i + 80)).collect();
        let (a, b) = (mul_all(c, t, &a), mul_all(c, t, &b));
        let (found, _, produced, replayed) = traced(t, &a, &b);
        assert_eq!(found, t.ring(1, "x").unwrap().one());
        std::println!("{produced:9.1} ms gcd, {replayed:9.1} ms check  coprime, degree 8, {name}");
        let _ = &k;
    }
}

/// The new witness kind through the proof format of G1's field: a Trager factorization over Q(c)(√c) whose GCD
/// witnesses are coprime ones, encoded, decoded and checked without producers; a relabeled kind is refused.
#[test]
fn coprime_witnesses_round_trip_through_the_wire() {
    let c = &mut ctx();
    let t = tower(c, 1, &[("a", &|c, t| alpha_squared(c, t, &|c, t| sym(c, t, 0, 0)))]);
    let s = sym(c, &t, 1, 0);
    let k = t.field(1).unwrap();
    let minus = k.neg(c, &s).unwrap();
    let p = poly(c, &t, vec![minus, k.zero(), k.one()]);
    let f = crate::alg_factor::factor(c, &t, 1, &p).unwrap().unwrap();
    assert!(
        f.components
            .iter()
            .flat_map(|x| &x.gcds)
            .all(|(_, w)| matches!(w, GcdWitness::Coprime { .. }))
    );
    const KIND: u64 = 0x9A2A;
    let rc = &mut replay();
    let bytes = tree::encode(rc, KIND, &w::factorization::<SymbolicConstants>(&f)).unwrap();
    let node = tree::decode(rc, KIND, &bytes, TREE_BOUNDS).unwrap();
    let back = w::read_factorization(rc, &t, 1, &node).unwrap();
    assert_eq!(back, f);
    crate::alg_factor::verify_factorization(rc, &t, 1, &p, &back).unwrap();
    // The tag spelled differently is not a witness kind.
    let at = bytes.windows(7).position(|x| x == b"coprime").unwrap();
    let mut relabeled = bytes.clone();
    relabeled[at + 6] = b'f';
    let decoded = tree::decode(rc, KIND, &relabeled, TREE_BOUNDS).unwrap();
    assert!(w::read_factorization(rc, &t, 1, &decoded).is_err());
}
