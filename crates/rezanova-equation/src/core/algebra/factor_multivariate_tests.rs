// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2c: factoring in several variables. Factorizations known by construction, irreducible polynomials whose images
//! split, the shortcuts, each method on its own, and every combination of `Factoring.mv2` and `Factoring.mvn`
//! agreeing.

use rezanova_bigint::BigInt;

use super::*;
use crate::core::algebra::factor::Factoring;
use crate::core::algebra::multivariate::{product, reorder as permute};
use crate::core::algebra::multivariate_text::parse;
use crate::core::algebra::recursive::{add, constant, multiply};
use crate::core::execution::Ctx;

/// The four method settings.
fn settings() -> Vec<Factoring> {
    let mut out = Vec::new();
    for mv2 in [Bivariate::Lecerf, Bivariate::Eez] {
        for mvn in [Several::Hybrid, Several::Eez] {
            out.push(Factoring {
                mv2,
                mvn,
                ..Factoring::default()
            });
        }
    }
    out
}

/// Factors the product of `pieces` (each irreducible, repeated for multiplicity) under every setting and checks
/// the factors against the pieces, the integer content against `unit`.
fn check(n: usize, pieces: &[&str], unit: i64) {
    for s in settings() {
        let mut c = Ctx::unbounded();
        c.set_factoring(s);
        let mut fs = Vec::new();
        for p in pieces {
            fs.push(parse(&mut c, n, p));
        }
        let mut f = product(&mut c, &fs, n).unwrap();
        f = multiply(&mut c, &f, &constant(BigInt::from(unit), n), n).unwrap();
        let got = factor_zx(&mut c, &f, n).unwrap();
        // The expected multiset of canonical pieces.
        let mut want: Vec<(RPoly, u64)> = Vec::new();
        let mut sign = BigInt::from(unit);
        for p in &fs {
            let q = canonical(&mut c, p, n).unwrap();
            let r = divide(&mut c, p, &q, n).unwrap();
            sign = &sign * &crate::core::algebra::multivariate::constant_value(&r, n);
            match want.iter_mut().find(|(x, _)| *x == q) {
                Some(e) => e.1 += 1,
                None => want.push((q, 1)),
            }
        }
        assert_eq!(got.unit, sign, "unit under {s:?} for {pieces:?}");
        assert_eq!(
            got.factors.len(),
            want.len(),
            "factor count under {s:?} for {pieces:?}: {:?}",
            got.factors
        );
        for (q, m) in &want {
            assert!(
                got.factors.iter().any(|(x, k)| x == q && k == m),
                "missing factor under {s:?} for {pieces:?}"
            );
        }
    }
}

/// `f` is irreducible under every setting.
fn irreducible(n: usize, src: &str) {
    check(n, &[src], 1);
}

#[test]
fn shortcuts_contents_and_squares() {
    // Contents in each variable, an integer content, squares and cubes.
    check(3, &["x + y", "x + y", "x - y", "x - y", "x - y", "z", "z + 1"], 6);
    // Linear in a variable.
    irreducible(3, "x*y + z^2 + 1");
    // Quadratic in a variable: x² − y²z² splits, x² + y² does not.
    check(3, &["x - y*z", "x + y*z"], 1);
    irreducible(2, "x^2 + y^2");
    // Deflation: x⁴ − y⁴.
    check(2, &["x - y", "x + y", "x^2 + y^2"], 1);
    // One variable left after the contents.
    check(3, &["x^2 - 2", "y^3 + y + 1"], -1);
}

#[test]
fn two_variables() {
    check(2, &["x^3*y + 2*x*y^2 - 3*y + x + 7", "x^2*y^3 - y + 5*x - 1"], 1);
    check(
        2,
        &["x^2 + x*y + y^3 + 1", "x^2 - x*y^2 + 3", "x*y^2 + y + 2*x^3 - 1"],
        1,
    );
    // Lee's example: irreducible, f(x, 0) = 1 − x² splits.
    irreducible(2, "2*x^2*y - x^2 + 6*x*y - 44*y + 1");
    // Gao's: irreducible over ℚ, splits over ℚ(√2).
    irreducible(2, "(y^2 - x)^2 - 2*(x + 1)^2");
    // (x + y)⁴ + 1: every image x⁴ + … splits modulo every prime.
    irreducible(2, "(x + y)^4 + 1");
    // Swinnerton-Dyer S₃(x + y): irreducible, split modulo every prime.
    irreducible(2, "(x + y)^8 - 40*(x + y)^6 + 352*(x + y)^4 - 960*(x + y)^2 + 576");
    // Many factors at the evaluation point.
    check(2, &["x^2 - y - 1", "x^2 - 4*y - 4", "x^2 - 9*y - 9 + y^2"], 1);
}

#[test]
fn several_variables() {
    check(
        3,
        &["x^2*y + z^2*x + y*z + 1", "x*z^2 - y^2 + 3*x + z", "x + y + z + 2"],
        1,
    );
    check(4, &["x*y + z*w + 1", "x^2 - y*z + w^2 - 2", "x*w^2 + y^2*z - x + 3"], 1);
    check(5, &["x*y*z + w*v + 1", "x^2 + y^2 - z*w + v - 3"], 1);
    // Leading coefficients depending on the other variables (Wang 1978's shape 4yz²(y + z)²(y − z)).
    check(
        3,
        &[
            "2*y*z*x^2 + (y + z)*x + 3",
            "2*z*(y + z)^2*(y - z)*x^3 + z*x^2 + y - 1",
            "x + y*z - 2",
        ],
        1,
    );
    // Irreducible, with images that split.
    irreducible(3, "(x + y + z)^4 + 1");
    irreducible(3, "x^2*y^2 + z^2*x - y^3 + z - 1");
}

#[test]
fn each_method_alone() {
    let mut c = Ctx::unbounded();
    let a = parse(&mut c, 3, "x^2*y + z^2*x + y*z + 1");
    let b = parse(&mut c, 3, "x*z^2 - y^2 + 3*x + z");
    let d = parse(&mut c, 3, "x^2 - y - z - 1");
    let f = product(&mut c, &[a.clone(), b.clone(), d.clone()], 3).unwrap();
    let f = canonical(&mut c, &f, 3).unwrap();
    let mut want = Vec::new();
    for x in [&a, &b, &d] {
        want.push(canonical(&mut c, x, 3).unwrap());
    }
    want.sort_by_key(key);
    let pres = vec![1, 2, 3];
    for (name, got) in [
        (
            "eez",
            crate::core::algebra::wang_eez::factor(&mut c, &f, 3, &pres).unwrap(),
        ),
        (
            "hybrid",
            crate::core::algebra::hybrid::factor(&mut c, &f, 3, &pres).unwrap(),
        ),
        (
            "lecerf2007",
            crate::core::algebra::lecerf2007::factor(&mut c, &f, 3).unwrap(),
        ),
    ] {
        let mut got = got;
        got.sort_by_key(key);
        assert_eq!(got, want, "{name}");
    }
    // Irreducible by each method alone.
    for (name, got) in [
        (
            "eez",
            crate::core::algebra::wang_eez::factor(&mut c, &a, 3, &pres).unwrap(),
        ),
        (
            "hybrid",
            crate::core::algebra::hybrid::factor(&mut c, &a, 3, &pres).unwrap(),
        ),
        (
            "lecerf2007",
            crate::core::algebra::lecerf2007::factor(&mut c, &a, 3).unwrap(),
        ),
    ] {
        assert_eq!(got, vec![canonical(&mut c, &a, 3).unwrap()], "{name}");
    }
}

#[test]
fn subsets_recombine_extraneous_image_factors() {
    // A = x² − (y + z + 1) has the image x² − 1 = (x − 1)(x + 1); B = x + y − z + 2. Three images, two factors.
    let mut c = Ctx::unbounded();
    let a = parse(&mut c, 3, "x^2 - y - z - 1");
    let b = parse(&mut c, 3, "x + y - z + 2");
    let g = multiply(&mut c, &a, &b, 3).unwrap();
    let images = vec![
        parse(&mut c, 3, "x - 1"),
        parse(&mut c, 3, "x + 1"),
        parse(&mut c, 3, "x + 2"),
    ];
    // The main variable is x₃ in the lifting: move x there.
    let order = crate::core::algebra::multivariate::swap_order(3, 1);
    let gs = permute(&mut c, &g, 3, &order, 3).unwrap();
    let mut imgs = Vec::new();
    for x in &images {
        imgs.push(permute(&mut c, x, 3, &order, 3).unwrap());
    }
    let u0 = crate::core::algebra::mv_recombine::univariate_image(&mut c, &gs, 3, &[1, 2]).unwrap();
    let p = crate::core::algebra::mv_recombine::choose_prime(&mut c, &u0).unwrap();
    let got = crate::core::algebra::mv_recombine::subsets(&mut c, &gs, 3, &imgs, &[], &[2, 1], p, 100)
        .unwrap()
        .unwrap();
    let mut got: Vec<RPoly> = got.iter().map(|f| permute(&mut c, f, 3, &order, 3).unwrap()).collect();
    for f in got.iter_mut() {
        *f = canonical(&mut c, f, 3).unwrap();
    }
    got.sort_by_key(key);
    let mut want = vec![canonical(&mut c, &a, 3).unwrap(), canonical(&mut c, &b, 3).unwrap()];
    want.sort_by_key(key);
    assert_eq!(got, want);
}

#[test]
fn the_cap_returns_none_and_clears_its_stop() {
    let mut c = Ctx::unbounded();
    let f = parse(&mut c, 3, "(x^2*y + z^2*x + y*z + 1)*(x*z^2 - y^2 + 3*x + z)");
    let got = c.capped(10, |ctx| factor_zx(ctx, &f, 3)).unwrap();
    assert!(got.is_none());
    assert!(c.stopped().is_none());
    let full = c.capped(u64::MAX, |ctx| factor_zx(ctx, &f, 3)).unwrap().unwrap();
    assert_eq!(full.factors.len(), 2);
    // A stop of the context's own budget is kept.
    let mut small = Ctx::new(10, u64::MAX);
    let err = small.capped(1_000_000, |ctx| factor_zx(ctx, &f, 3)).unwrap_err();
    assert_eq!(
        err.code,
        crate::core::execution::Code::Resource(crate::core::execution::Stop::Work)
    );
    assert!(small.stopped().is_some());
}

/// Swinnerton-Dyer's S_k(t) = ∏(t ± √2 ± √3 ± …) over the first k primes, by S_k(t) = Res_u(S_{k−1}(t − u), u² − p).
fn swinnerton_dyer(c: &mut Ctx, k: usize) -> Vec<BigInt> {
    let primes = [2i64, 3, 5, 7, 11];
    let mut s: Vec<BigInt> = vec![BigInt::from(-primes[0]), BigInt::ZERO, BigInt::ONE];
    for &p in &primes[1..k] {
        // S(t − u) at level 2 (t = x₁, u = x₂), then the resultant in u with u² − p.
        let t_minus_u = parse(c, 2, "x - y");
        let mut acc = constant(BigInt::ZERO, 2);
        for coef in s.iter().rev() {
            acc = multiply(c, &acc, &t_minus_u, 2).unwrap();
            acc = add(c, &acc, &constant(coef.clone(), 2), 2).unwrap();
        }
        let q = parse(c, 2, &format!("y^2 - {p}"));
        let r = crate::core::algebra::recursive::resultant(c, &acc, &q, 2).unwrap();
        s = crate::core::algebra::multivariate::to_uni(&crate::core::algebra::recursive::raise(&r, 1, 2), 2, 1);
    }
    s
}

#[test]
fn swinnerton_dyer_of_a_sum_is_irreducible() {
    let mut c = Ctx::unbounded();
    let s4 = swinnerton_dyer(&mut c, 4);
    assert_eq!(s4.len(), 17);
    assert_eq!(s4[0], BigInt::from(46225));
    // S₄(x + y) at level 2.
    let sum = parse(&mut c, 2, "x + y");
    let mut f = constant(BigInt::ZERO, 2);
    for coef in s4.iter().rev() {
        f = multiply(&mut c, &f, &sum, 2).unwrap();
        f = add(&mut c, &f, &constant(coef.clone(), 2), 2).unwrap();
    }
    for s in settings() {
        c.set_factoring(s);
        let got = factor_zx(&mut c, &f, 2).unwrap();
        assert_eq!(got.factors.len(), 1, "{s:?}");
    }
}

#[test]
fn lecerf2007_shears_when_the_main_degree_is_below_the_total() {
    // Main variable x₃ = z: deg_z = 3 but the total degree is 5, so Hypothesis (H) needs zᵢ ↦ zᵢ + βᵢ·z.
    let mut c = Ctx::unbounded();
    let a = parse(&mut c, 3, "x*z + y");
    let b = parse(&mut c, 3, "y*z^2 + x + 1");
    let d = parse(&mut c, 3, "x^2 - y + 3");
    for pieces in [vec![a.clone(), b.clone()], vec![a.clone(), b.clone(), d.clone()]] {
        let f = product(&mut c, &pieces, 3).unwrap();
        let f = canonical(&mut c, &f, 3).unwrap();
        let mut got = crate::core::algebra::lecerf2007::factor(&mut c, &f, 3).unwrap();
        got.sort_by_key(key);
        let mut want: Vec<RPoly> = pieces.iter().map(|p| canonical(&mut c, p, 3).unwrap()).collect();
        want.sort_by_key(key);
        assert_eq!(got, want);
    }
    // Two variables, through the same path.
    let a2 = parse(&mut c, 2, "x*y + 1");
    let b2 = parse(&mut c, 2, "y^2 + x^3 - 2");
    let f2 = multiply(&mut c, &a2, &b2, 2).unwrap();
    let f2 = canonical(&mut c, &f2, 2).unwrap();
    let mut got = crate::core::algebra::lecerf2007::factor(&mut c, &f2, 2).unwrap();
    got.sort_by_key(key);
    let mut want = vec![canonical(&mut c, &a2, 2).unwrap(), canonical(&mut c, &b2, 2).unwrap()];
    want.sort_by_key(key);
    assert_eq!(got, want);
}

#[test]
fn hybrid_without_kaltofen() {
    // lc_x = (y + z)(y − z)·2: at z = 0 its square-free part is y², not square-free, so every factor gets the whole
    // leading coefficient as its multiplier.
    check(3, &["(y + z)*x^2 + y*x + z - 1", "2*(y - z)*x + y^2 + 3"], 1);
    check(
        4,
        &["(y + w)*x^2 + z*x + w - 1", "(y - w)*x^2 + y*z + 3", "x + y + z + w"],
        1,
    );
}

#[test]
#[ignore = "heavy unoptimised: runs optimised in the vectors lane (tools/run-rust-core.mjs)"]
fn fateman() {
    let mut c = Ctx::unbounded();
    let f = parse(&mut c, 3, "((1 + x + y + z)^20 + 1)*((1 + x + y + z)^20 + 2)");
    for s in settings() {
        c.set_factoring(s);
        let t0 = std::time::Instant::now();
        let w0 = c.usage().0;
        let got = factor_zx(&mut c, &f, 3).unwrap();
        eprintln!("fateman {s:?}: {:?}, work {}", t0.elapsed(), c.usage().0 - w0);
        let degrees: Vec<usize> = got
            .factors
            .iter()
            .map(|(g, _)| crate::core::algebra::multivariate::total_degree(g, 3))
            .collect();
        assert_eq!(degrees, vec![4, 16, 20], "{s:?}");
    }
}

#[test]
fn cad_projection_keeps_irreducible_factors() {
    // x₂² − x₁² at level 2: today's basis kept it whole; with W2c its factors x₂ − x₁ and x₂ + x₁ (each linear in x₂,
    // so each gets a closed-form section) are the level-2 basis.
    let mut c = Ctx::unbounded();
    let f = parse(&mut c, 2, "y^2 - x^2");
    let p = crate::core::cad::projection::project(&mut c, &[(f, 2)], 2, None).unwrap();
    let mut got = p.basis[1].clone();
    got.sort_by_key(key);
    let mut want = vec![parse(&mut c, 2, "y - x"), parse(&mut c, 2, "y + x")];
    for w in want.iter_mut() {
        *w = canonical(&mut c, w, 2).unwrap();
    }
    want.sort_by_key(key);
    assert_eq!(got, want);
    // Past the cap, the primitive part as before.
    c.set_factoring(Factoring {
        mv_cap: 1,
        ..Factoring::default()
    });
    let f = parse(&mut c, 2, "y^2 - x^2");
    let p = crate::core::cad::projection::project(&mut c, &[(f.clone(), 2)], 2, None).unwrap();
    assert_eq!(p.basis[1], vec![canonical(&mut c, &f, 2).unwrap()]);
}

#[test]
#[ignore = "a profiling target: Fateman's product at degree 2·REZANOVA_FATEMAN_EXP (default 6), EEZ only"]
fn fateman_small() {
    let e: u32 = std::env::var("REZANOVA_FATEMAN_EXP")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(6);
    let mut c = Ctx::unbounded();
    c.set_factoring(Factoring {
        mv2: Bivariate::Eez,
        mvn: Several::Eez,
        ..Factoring::default()
    });
    let f = parse(
        &mut c,
        3,
        &format!("((1 + x + y + z)^{e} + 1)*((1 + x + y + z)^{e} + 2)"),
    );
    let got = factor_zx(&mut c, &f, 3).unwrap();
    eprintln!(
        "fateman_small e={e}: {} factors, work {}",
        got.factors.len(),
        c.usage().0
    );
}

/// A case for the work budget: name, level, factors, the methods, the measured work.
type BudgetCase<'a> = (&'a str, usize, &'a [&'a str], Bivariate, Several, u64);

/// Each method within twice its measured work (`measurement.md`, commit 13/n), so that a step whose loss a proven
/// fallback would hide (Wang's leading coefficients, Kaltofen's, the hybrid's point conditions, the square-free
/// certificate) is still caught: without it the fallback answers correctly, but past this budget.
#[test]
fn methods_stay_within_twice_their_measured_work() {
    let wang = [
        "2*y*z*x^2 + (y + z)*x + 3",
        "2*z*(y + z)^2*(y - z)*x^3 + z*x^2 + y - 1",
        "x + y*z - 2",
    ];
    let four = ["x*y + z*w + 1", "x^2 - y*z + w^2 - 2", "x*w^2 + y^2*z - x + 3"];
    let bivariate = ["x^2 + x*y + y^3 + 1", "x^2 - x*y^2 + 3", "x*y^2 + y + 2*x^3 - 1"];
    let cases: [BudgetCase; 6] = [
        ("Wang's shape, EEZ", 3, &wang, Bivariate::Eez, Several::Eez, 1_331_409),
        (
            "Wang's shape, hybrid",
            3,
            &wang,
            Bivariate::Eez,
            Several::Hybrid,
            1_195_952,
        ),
        ("four variables, EEZ", 4, &four, Bivariate::Eez, Several::Eez, 931_421),
        (
            "four variables, hybrid",
            4,
            &four,
            Bivariate::Eez,
            Several::Hybrid,
            444_793,
        ),
        (
            "two variables, EEZ",
            2,
            &bivariate,
            Bivariate::Eez,
            Several::Hybrid,
            184_978,
        ),
        (
            "two variables, Lecerf",
            2,
            &bivariate,
            Bivariate::Lecerf,
            Several::Hybrid,
            814_706,
        ),
    ];
    for (name, n, pieces, mv2, mvn, measured) in cases {
        let mut c = Ctx::unbounded();
        let fs: Vec<RPoly> = pieces.iter().map(|p| parse(&mut c, n, p)).collect();
        let f = product(&mut c, &fs, n).unwrap();
        let mut budget = Ctx::new(2 * measured, u64::MAX);
        budget.set_factoring(Factoring {
            mv2,
            mvn,
            ..Factoring::default()
        });
        let got = factor_zx(&mut budget, &f, n).unwrap_or_else(|e| panic!("{name}: {e:?} within {}", 2 * measured));
        assert_eq!(got.factors.len(), pieces.len(), "{name}");
    }
}

#[test]
fn the_proof_refuses_a_candidate_that_does_not_divide() {
    let mut c = Ctx::unbounded();
    let a = parse(&mut c, 3, "x^2*y + z + 1");
    let b = parse(&mut c, 3, "x + y*z - 2");
    let f = multiply(&mut c, &a, &b, 3).unwrap();
    let stranger = parse(&mut c, 3, "x + y + z");
    assert!(
        prove(&mut c, &f, &[stranger, a.clone(), b.clone()], 3)
            .unwrap()
            .is_none()
    );
    assert_eq!(prove(&mut c, &f, &[a, b], 3).unwrap().map(|v| v.len()), Some(2));
}

#[test]
fn the_product_split_refuses_a_factor_free_of_the_target() {
    use crate::core::parameters::product::product_factors;
    use crate::core::representation::relation::Domain;
    use crate::core::test_support::{problem_in, store};
    // a·x² − a = a(x − 1)(x + 1): the content a is refused, as for a written product.
    let mut s = store();
    let p = problem_in(
        &mut s,
        r#"["Equal", ["Subtract", ["Multiply", "a", ["Power", "x", 2]], "a"], 0]"#,
        Domain::Real,
        &["x"],
    );
    assert!(product_factors(&mut s, &p).unwrap().is_none());
    // x² − a² = (x − a)(x + a): split.
    let mut s = store();
    let p = problem_in(
        &mut s,
        r#"["Equal", ["Subtract", ["Power", "x", 2], ["Power", "a", 2]], 0]"#,
        Domain::Real,
        &["x"],
    );
    assert_eq!(product_factors(&mut s, &p).unwrap().map(|v| v.len()), Some(2));
}

#[test]
fn kaltofen_finds_each_factors_leading_coefficient() {
    // Main x₃ = z, partner x₂ = y, x₁ = x lifted: l = (y + x + 1)(y − x + 2)(y + 2x − 1)(2y + x + 3). At x = 0 the four
    // leading coefficients are distinct linear factors in y, so Kaltofen's step recovers each Lᵢ, and the multiplier
    // is a constant instead of the whole l.
    let mut c = Ctx::unbounded();
    let ls = ["y + x + 1", "y - x + 2", "y + 2*x - 1", "2*y + x + 3"];
    let rs = ["y - 2", "x + 3", "x*y + 1", "y + 1"];
    let mut fs = Vec::new();
    let mut lcs = Vec::new();
    for (l, r) in ls.iter().zip(&rs) {
        fs.push(parse(&mut c, 3, &format!("({l})*z + {r}")));
        lcs.push(parse(&mut c, 3, l));
    }
    let g = product(&mut c, &fs, 3).unwrap();
    let l = crate::core::algebra::mv_recombine::lc_n(&g);
    let mut images = Vec::new();
    for f in &fs {
        images.push(crate::core::algebra::multivariate::eval_var(&mut c, f, 3, 1, &BigInt::ZERO).unwrap());
    }
    let (m, ps) = crate::core::algebra::hybrid::kaltofen(&mut c, &l, 3, 2, &[1], &images).unwrap();
    assert!(
        crate::core::algebra::multivariate::is_constant(&m, 3),
        "the multiplier is a constant"
    );
    for (p, want) in ps.iter().zip(&lcs) {
        assert_eq!(canonical(&mut c, p, 3).unwrap(), canonical(&mut c, want, 3).unwrap());
    }
}

/// The first word prime p₀ divides the discriminant of every image of (x − y)(x − y − p₀)(x + y² + 1): each image
/// has the roots a and a + p₀, which meet modulo p₀. Every method passes p₀ by for the next prime (§6.2's bad
/// primes), in two variables and, with z added, in three.
#[test]
fn a_first_prime_dividing_every_images_discriminant_is_passed_by() {
    let mut c = Ctx::unbounded();
    let p0 = crate::core::algebra::modular::word_prime(&mut c, 0).unwrap().unwrap();
    let shifted = format!("x - y - {p0}");
    check(2, &["x - y", &shifted, "x + y^2 + 1"], 1);
    let shifted = format!("x - y - z - {p0}");
    check(3, &["x - y - z", &shifted, "x + y^2 + z^2 + 1"], 1);
}
