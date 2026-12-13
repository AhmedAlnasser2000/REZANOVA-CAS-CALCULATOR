// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_basis::Scope;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::certify_curve;
use crate::alg_curve::tests::tower;
use crate::alg_hermite::poly_native;
use crate::alg_order::tests::ctx;
use crate::alg_quotient::map_value;

fn constant(ctx: &mut Ctx, s: &CurveSetting<'_>, n: i64) -> CurveConstant {
    let q = Rational::integer(BigInt::from(n));
    s.c.rational(ctx, &q).unwrap()
}

fn poly(ctx: &mut Ctx, s: &CurveSetting<'_>, cs: &[i64]) -> Poly<CurveConstant> {
    let v: Vec<_> = cs.iter().map(|&n| constant(ctx, s, n)).collect();
    s.scalar.ring.make(ctx, v).unwrap()
}

#[test]
fn native_and_trace_log_primitives_on_an_elliptic_curve() {
    let c = &mut ctx();
    // y² = x³ + 1.
    let t = tower(c, &[&[-1, 0, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let y = s.owner.generator(c).unwrap();
    // Native: log(y − 1) differentiates to 3/(2x) + 3y/(2x(x³ + 1)).
    let one = s.owner.one();
    let ym1 = s.owner.sub(c, &y, &one).unwrap();
    let dym1 = derivative(c, &s, &ym1).unwrap();
    let target = s.owner.exact_divide(c, &dym1, &ym1).unwrap();
    let zero = s.owner.zero();
    let base = primitive(c, &s, &curve, &zero, &[]).unwrap();
    let native = native_primitive(c, &s, base, &[(s.c.one(), alloc::vec![(ym1.clone(), 1)])]).unwrap();
    let proof = check_native_elementary(c, &s, &curve, &target, native).unwrap();
    assert_eq!(proof.derivative, target);
    // Trace-log over Q(√2): √2·log((2√2y − 3x − 1)/(2√2y + 3x + 1)) = Tr(√2·log U)/2 differentiates to
    // 12(x² + 2x + 2)y/((x − 1)(8x + 7)(x³ + 1)).
    let z2m2 = poly(c, &s, &[-2, 0, 1]);
    let (ext, alpha) = root_extension(c, &s, &curve, &z2m2, "rationalRoot").unwrap();
    assert_eq!(ext.degree(), 2);
    let ext = Rc::new(ext);
    let x_poly = s.scalar.ring.x(c).unwrap();
    let x = s.scalar_native(c, &s.scalar.from_poly(x_poly)).unwrap();
    let a = ext.constant(c, &s, &alpha).unwrap();
    let (num, den) = ext
        .with(c, &s, &curve, &mut |c, parts, _| {
            let ty = map_value(c, parts, &y)?;
            let tx = map_value(c, parts, &x)?;
            let t = parts.target;
            let two_a = t.owner.add(c, &a, &a)?;
            let ay = t.owner.mul(c, &two_a, &ty)?;
            let three = t.owner.of_integer(c, &BigInt::from(3))?;
            let tx3 = t.owner.mul(c, &three, &tx)?;
            let rest = t.owner.add(c, &tx3, &t.owner.one())?;
            Ok((t.owner.sub(c, &ay, &rest)?, t.owner.add(c, &ay, &rest)?))
        })
        .unwrap();
    let input = TraceLogInput {
        extension: ext.clone(),
        weight: alpha.clone(),
        unit: ext.change.constants.top().one(),
        factors: alloc::vec![(num, 1), (den, -1)],
    };
    let p = primitive(c, &s, &curve, &zero, &[input]).unwrap();
    verify_primitive(c, &s, &curve, &p).unwrap();
    let numerator = poly(c, &s, &[24, 24, 12]);
    let denominator = poly(c, &s, &[-7, -1, 8]);
    let e = poly(c, &s, &[1, 0, 0, 1]);
    let denominator = s.scalar.ring.mul(c, &denominator, &e).unwrap();
    let nn = poly_native(c, &s, &numerator).unwrap();
    let dn = poly_native(c, &s, &denominator).unwrap();
    let f = s.owner.mul(c, &nn, &y).unwrap();
    let f = s.owner.exact_divide(c, &f, &dn).unwrap();
    let proof = check_elementary(c, &s, &curve, &f, p.clone()).unwrap();
    assert_eq!(proof.derivative, f);
    // A forged norm is refused.
    let mut forged = p;
    forged.terms[0].factors[0].norm = s.owner.one();
    assert!(verify_primitive(c, &s, &curve, &forged).is_err());
}
