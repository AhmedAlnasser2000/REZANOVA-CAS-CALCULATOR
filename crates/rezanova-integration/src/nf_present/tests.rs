use super::*;
use crate::alg_factor::extend;
use crate::execution::Limits;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn q(n: i64) -> Alg<Rational> {
    Alg::Base(Rational::integer(BigInt::from(n)))
}

/// Q(√2)(√3): a² − 2, then b² − 3 over Q(√2) (Trager's evidence).
fn sqrt2_sqrt3(c: &mut Ctx) -> AlgebraicTower<RationalField> {
    let mut t = AlgebraicTower::new(RationalField);
    let r = t.ring(0, "a").unwrap().make(c, vec![q(-2), q(0), q(1)]).unwrap();
    t.extend(c, "a", r).unwrap();
    let k = t.top();
    let three = k.base(c, Rational::integer(BigInt::from(-3))).unwrap();
    let r = t.ring(1, "b").unwrap().make(c, vec![three, k.zero(), k.one()]).unwrap();
    extend(c, &mut t, "b", r).unwrap();
    t
}

#[test]
fn the_first_primitive_seed_and_its_minimal_polynomial() {
    let c = &mut ctx();
    let t = sqrt2_sqrt3(c);
    let p = present(c, &t, 2).unwrap();
    // Seed 0 gives θ = √2 (χ = (T² − 2)², not square-free); seed 1 gives √2 + √3.
    assert_eq!(p.seeds, 2);
    assert_eq!(p.combination, vec![BigInt::from(1u64), BigInt::from(1u64)]);
    let m = &p.field.level(1).unwrap().modulus;
    assert_eq!(
        *m,
        p.field
            .ring(0, "constant")
            .unwrap()
            .make(c, vec![q(1), q(0), q(-10), q(0), q(1)])
            .unwrap()
    );
    p.field.verify_with(c, &mut check_level).unwrap();
    // A·A⁻¹ = I, and every basis element round-trips through the presentation's field.
    let k = t.top();
    let e = presentation_embedding(c, &k, &p).unwrap();
    let top = p.field.top();
    for b in [k.one(), k.generator(c).unwrap(), p.primitive.clone()] {
        let v = presented_value(c, &k, &p, &b).unwrap();
        assert_eq!(e.map(c, &top, &k, &v).unwrap(), b);
    }
}

#[test]
fn square_freeness_is_exact_on_rejection() {
    let c = &mut ctx();
    // (T − 1)² is never square-free; T² − 2 always is.
    let one = Rational::integer(BigInt::from(1));
    let two = Rational::integer(BigInt::from(2));
    let neg = |x: &Rational| Rational::integer(-x.numerator().clone());
    assert!(!square_free(c, &RationalField, &[one.clone(), neg(&two), one.clone()]).unwrap());
    assert!(square_free(c, &RationalField, &[neg(&two), Rational::integer(BigInt::from(0)), one]).unwrap());
}
