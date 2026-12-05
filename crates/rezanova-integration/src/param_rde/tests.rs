use super::*;
use crate::execution::Limits;
use rezanova_bigint::BigInt;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn k() -> Qx {
    Qx::new(crate::poly::PolyRing::new(RationalField, "x").unwrap())
}

fn int(n: i64) -> Rational {
    Rational::integer(BigInt::from(n))
}

/// The element num/den of Q(x) from integer coefficients, low to high.
fn qx(c: &mut Ctx, k: &Qx, num: &[i64], den: &[i64]) -> QxElement {
    let n = k.ring.make(c, num.iter().map(|&v| int(v)).collect()).unwrap();
    let d = k.ring.make(c, den.iter().map(|&v| int(v)).collect()).unwrap();
    k.make(c, &n, &d).unwrap()
}

#[test]
fn parametric_families() {
    let (c, k) = (&mut ctx(), k());
    // y′ + y = 0 + c·x: y = c·(x − 1), a one-dimensional family through the particular solution y = 0, c = 0.
    let a = qx(c, &k, &[1], &[1]);
    let zero = qx(c, &k, &[], &[1]);
    let f = qx(c, &k, &[0, 1], &[1]);
    let p = solve_parametric_rde(c, &k, &a, &zero, core::slice::from_ref(&f)).unwrap();
    let (particular, directions) = p.family.as_ref().unwrap();
    assert_eq!(
        (particular.value.clone(), particular.coefficients.clone()),
        (zero.clone(), alloc::vec![int(0)])
    );
    assert_eq!(directions.len(), 1);
    check_parametric_rde(c, &k, &a, &zero, core::slice::from_ref(&f), &p).unwrap();
    // y′ + (3/x)·y = 3/x + c·(1/x): resonance at x = 0 gives y = 1 + c/3 + k·x⁻³.
    let a = qx(c, &k, &[3], &[0, 1]);
    let b = qx(c, &k, &[3], &[0, 1]);
    let g = qx(c, &k, &[1], &[0, 1]);
    let p = solve_parametric_rde(c, &k, &a, &b, core::slice::from_ref(&g)).unwrap();
    assert_eq!(p.denominator.degree(), 3);
    assert_eq!(p.family.as_ref().unwrap().1.len(), 2);
    check_parametric_rde(c, &k, &a, &b, core::slice::from_ref(&g), &p).unwrap();
    // y′ = 1/x has no rational solution and no forcing to absorb it.
    let none = solve_parametric_rde(c, &k, &zero, &g, &[]).unwrap();
    assert!(none.family.is_none());
}
