// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Numbers that stay in Montgomery form (BIGINT11 part A) against the plain calculation: the operation on `BigInt`, then
//! a Euclidean remainder.

mod common;

use common::{Mix, with_bits};
use rezanova_bigint::{BigInt, MontScratch, MontgomeryCtx, Residue};

/// The two smallest, both sides of every border of a digit and a word, a top digit that is full or 1, all ones, and
/// random ones.
fn moduli(random_bits: &[u64]) -> Vec<BigInt> {
    let two = |k: u64| BigInt::ONE.shl(k);
    let mut all = vec![BigInt::from(3), BigInt::from(5)];
    for k in [31, 32, 33, 63, 64, 65, 95, 96, 97, 127, 128, 129, 160, 192, 256] {
        all.push(&two(k) - &BigInt::ONE);
        all.push(&two(k) + &BigInt::ONE);
        // The lowest digits 1, the highest full.
        all.push(&(&two(k) - &two(k - 20)) + &BigInt::ONE);
    }
    let r = &mut Mix::new(91);
    for &bits in random_bits {
        all.push(&with_bits(r, bits).shl(1) + &BigInt::ONE);
    }
    all.sort();
    all.dedup();
    all
}

fn values(m: &BigInt, r: &mut Mix, random: usize) -> Vec<BigInt> {
    let one = BigInt::ONE;
    let half = m.shr_floor(1);
    let mut all = vec![
        BigInt::ZERO,
        one.clone(),
        BigInt::from(2),
        m - &one,
        m - &BigInt::from(2),
        half.clone(),
        &half + &one,
    ];
    for _ in 0..random {
        all.push(with_bits(r, m.bit_len() + 9).checked_rem_euclid(m).unwrap());
    }
    all.retain(|v| v < m);
    all
}

/// Everything that one or two values can do, at every modulus.
#[test]
fn every_operation_equals_the_plain_one() {
    let r = &mut Mix::new(4);
    // One working memory for all moduli, one after the other.
    let scratch = &mut MontScratch::default();
    for m in &moduli(&[40, 70, 100, 150, 300, 700]) {
        let ctx = MontgomeryCtx::new(m).unwrap();
        let plain = |v: BigInt| v.checked_rem_euclid(m).unwrap();
        let all = values(m, r, 3);
        assert_eq!(ctx.leave(&ctx.zero()), BigInt::ZERO);
        assert_eq!(ctx.leave(&ctx.one()), BigInt::ONE);
        assert_eq!(ctx.leave(&ctx.minus_one()), m - &BigInt::ONE);
        for a in &all {
            let x = ctx.enter(a);
            assert_eq!(ctx.leave(&x), *a, "in and out, modulo {m}");
            assert_eq!(ctx.is_zero(&x), a.is_zero());
            assert_eq!(ctx.is_one(&x), a.is_one());
            assert_eq!(ctx.is_minus_one(&x), *a == m - &BigInt::ONE);
            macro_rules! one {
                ($into:ident $assign:ident $want:expr) => {{
                    let want = plain($want);
                    let (mut out, mut y) = (ctx.minus_one(), x.clone());
                    ctx.$into(&mut out, &x);
                    ctx.$assign(&mut y);
                    assert_eq!(
                        (ctx.leave(&out), ctx.leave(&y)),
                        (want.clone(), want.clone()),
                        "{} of {a} modulo {m}",
                        stringify!($into)
                    );
                    // Fully reduced: the same digits as the residue of the right number.
                    assert!(
                        out == ctx.enter(&want) && y == out,
                        "{} of {a} modulo {m}",
                        stringify!($into)
                    );
                }};
            }
            one!(neg_into neg_assign -a);
            one!(double_into double_assign a + a);
            // Half of a, or of a + m: one of the two is even.
            one!(halve_into halve_assign if a.is_odd() { (a + m).shr_floor(1) } else { a.shr_floor(1) });
            let mut y = x.clone();
            ctx.square_assign(&mut y, scratch);
            let mut out = ctx.zero();
            ctx.square_into(&mut out, &x, scratch);
            assert_eq!(
                (ctx.leave(&out), ctx.leave(&y)),
                (plain(a * a), plain(a * a)),
                "{a} squared modulo {m}"
            );
            assert!(out == ctx.enter(&plain(a * a)) && y == out, "{a} squared modulo {m}");
            for k in [
                0,
                1,
                -1,
                2,
                -7,
                1000,
                i64::from(u32::MAX),
                -(1 << 32),
                1 << 40,
                i64::MAX,
                i64::MIN,
            ] {
                let want = plain(a * &BigInt::from(k));
                let (mut out, mut y) = (ctx.one(), x.clone());
                ctx.mul_small_into(&mut out, &x, k, scratch);
                ctx.mul_small_assign(&mut y, k, scratch);
                assert_eq!(
                    (ctx.leave(&out), ctx.leave(&y)),
                    (want.clone(), want.clone()),
                    "{a} times {k} modulo {m}"
                );
                assert!(out == ctx.enter(&want) && y == out, "{a} times {k} modulo {m}");
            }
            for b in &all {
                let z = ctx.enter(b);
                assert_eq!(x == z, a == b);
                macro_rules! two {
                    ($into:ident $assign:ident $op:tt $($scratch:ident)?) => {{
                        let want = plain(a $op b);
                        let (mut out, mut y) = (ctx.minus_one(), x.clone());
                        ctx.$into(&mut out, &x, &z $(, $scratch)?);
                        ctx.$assign(&mut y, &z $(, $scratch)?);
                        assert_eq!((ctx.leave(&out), ctx.leave(&y)), (want.clone(), want.clone()), "{a} {} {b} modulo {m}", stringify!($op));
                        assert!(out == ctx.enter(&want) && y == out, "{a} {} {b} modulo {m}", stringify!($op));
                    }};
                }
                two!(mul_into mul_assign * scratch);
                two!(add_into add_assign +);
                two!(sub_into sub_assign -);
            }
        }
    }
}

/// Any integer goes in: negative ones, ones above the modulus, and its multiples.
#[test]
fn any_integer_may_enter() {
    let r = &mut Mix::new(5);
    let scratch = &mut MontScratch::default();
    for m in &moduli(&[90, 500]) {
        let ctx = MontgomeryCtx::new(m).unwrap();
        let mut out = ctx.one();
        let far = with_bits(r, 3 * m.bit_len() + 5);
        for v in [
            m.clone(),
            m.shl(1),
            m.shl(200),
            -m,
            -&BigInt::ONE,
            BigInt::from(i64::MIN),
            far.clone(),
            -&far,
        ] {
            let want = v.checked_rem_euclid(m).unwrap();
            ctx.enter_into(&mut out, &v, scratch);
            assert_eq!(
                (ctx.leave(&ctx.enter(&v)), ctx.leave(&out)),
                (want.clone(), want),
                "{v} modulo {m}"
            );
        }
    }
}

#[test]
fn powers() {
    let r = &mut Mix::new(6);
    let scratch = &mut MontScratch::default();
    // 2,300 bits: exponents of that length use the widest window of the power.
    for m in &moduli(&[70, 150, 400, 2_300]) {
        let ctx = MontgomeryCtx::new(m).unwrap();
        for a in &values(m, r, 1) {
            let x = ctx.enter(a);
            let long = with_bits(r, m.bit_len());
            for e in [0, 1, 2, 3, 255, 256, 65_537]
                .map(BigInt::from)
                .iter()
                .chain([&long, &(m - &BigInt::ONE)])
            {
                // Square and multiply on plain numbers.
                let mut want = BigInt::ONE;
                for k in (0..e.bit_len()).rev() {
                    want = (&want * &want).checked_rem_euclid(m).unwrap();
                    if e.bit(k) {
                        want = (&want * a).checked_rem_euclid(m).unwrap();
                    }
                }
                let mut out = ctx.zero();
                assert_eq!(ctx.pow_into(&mut out, &x, e, scratch), Some(()));
                assert_eq!(ctx.leave(&out), want, "{a}^{e} modulo {m}");
                assert_eq!(ctx.mod_pow(a, e), Some(want.clone()));
                if let Some(e) = e.to_u64() {
                    let mut out = ctx.zero();
                    ctx.pow_u64_into(&mut out, &x, e, scratch);
                    assert_eq!(ctx.leave(&out), want, "{a}^{e} modulo {m}");
                }
                if *a == BigInt::from(2) {
                    assert_eq!(ctx.leave(&ctx.pow2(e).unwrap()), want, "2^{e} modulo {m}");
                }
            }
            // A negative exponent is refused, and the result stays as it was.
            let mut out = ctx.enter(&BigInt::from(2));
            assert_eq!(ctx.pow_into(&mut out, &x, &BigInt::from(-1), scratch), None);
            assert_eq!(ctx.leave(&out), BigInt::from(2).checked_rem_euclid(m).unwrap());
            assert!(ctx.pow2(&BigInt::from(-1)).is_none());
        }
        // Exponents around the length of the modulus, where the first step of 2^e ends.
        for e in m.bit_len().saturating_sub(3)..m.bit_len() + 3 {
            let want = BigInt::ONE.shl(e).checked_rem_euclid(m).unwrap();
            assert_eq!(
                ctx.leave(&ctx.pow2(&BigInt::from(e)).unwrap()),
                want,
                "2^{e} modulo {m}"
            );
        }
    }
}

/// The inverse, or the common factor that stands in its way.
#[test]
fn inverses() {
    let r = &mut Mix::new(7);
    let scratch = &mut MontScratch::default();
    let primes = [
        BigInt::from(1_000_003),
        &BigInt::ONE.shl(89) - &BigInt::ONE,
        &BigInt::ONE.shl(127) - &BigInt::ONE,
    ];
    let mut all = moduli(&[120, 330]);
    all.push(&primes[0] * &primes[1]);
    all.push(&primes[1] * &primes[2]);
    for m in &all {
        let ctx = MontgomeryCtx::new(m).unwrap();
        let mut some = values(m, r, 4);
        some.extend(primes.iter().map(|p| p * &BigInt::from(6)).filter(|v| v < m));
        for a in &some {
            let x = ctx.enter(a);
            match ctx.invert(&x) {
                Ok(mut y) => {
                    assert!(a.gcd(m).is_one(), "{a} modulo {m}");
                    ctx.mul_assign(&mut y, &x, scratch);
                    assert!(ctx.is_one(&y), "{a} modulo {m}");
                }
                Err(g) => {
                    assert!(!g.is_one(), "{a} modulo {m}");
                    assert_eq!(g, a.gcd(m), "{a} modulo {m}");
                }
            }
        }
    }
    let m = &primes[1] * &primes[2];
    let ctx = MontgomeryCtx::new(&m).unwrap();
    assert_eq!(
        ctx.invert(&ctx.enter(&(&primes[1] * &BigInt::from(6)))),
        Err(primes[1].clone()),
        "a factor is found"
    );
    assert_eq!(ctx.invert(&ctx.zero()), Err(m), "gcd(0, m) = m");
}

/// The Lucas ladder of the strengthened prime test, compared at every step: two squares and a product per bit, and at each
/// odd bit two small products, two halvings and two additions.
#[test]
fn a_long_chain_stays_right() {
    let r = &mut Mix::new(8);
    for bits in [64, 127, 300, 1_100] {
        let m = &(&with_bits(r, bits).shl(1) + &BigInt::ONE);
        let ctx = MontgomeryCtx::new(m).unwrap();
        let half = |v: BigInt| {
            let v = v.checked_rem_euclid(m).unwrap();
            if v.is_odd() {
                (&v + m).shr_floor(1)
            } else {
                v.shr_floor(1)
            }
        };
        let (p, q, d) = (1_i64, -3_i64, 13_i64); // D = P² − 4Q
        let (mut u, mut v, mut qk) = (
            BigInt::ONE,
            BigInt::from(p),
            BigInt::from(q).checked_rem_euclid(m).unwrap(),
        );
        let scratch = &mut MontScratch::default();
        let (mut x, mut y, mut z) = (ctx.enter(&u), ctx.enter(&v), ctx.enter(&qk));
        let mut t = ctx.zero();
        let n = &(m + &BigInt::ONE);
        for k in (0..n.bit_len() - 1).rev() {
            (u, v) = (&u * &v, &(&v * &v) - &(&qk + &qk));
            qk = &qk * &qk;
            ctx.mul_assign(&mut x, &y, scratch);
            ctx.square_assign(&mut y, scratch);
            ctx.sub_assign(&mut y, &z);
            ctx.sub_assign(&mut y, &z);
            ctx.square_assign(&mut z, scratch);
            if n.bit(k) {
                let sum = &(&BigInt::from(p) * &u) + &v;
                v = half(&(&BigInt::from(d) * &u) + &(&BigInt::from(p) * &v));
                u = half(sum);
                qk = &qk * &BigInt::from(q);
                // t = (P·U + V) / 2 with P = 1, then V = (D·U + P·V) / 2.
                ctx.add_into(&mut t, &x, &y);
                ctx.halve_assign(&mut t);
                ctx.mul_small_assign(&mut x, d, scratch);
                ctx.add_assign(&mut y, &x);
                ctx.halve_assign(&mut y);
                core::mem::swap(&mut x, &mut t);
                ctx.mul_small_assign(&mut z, q, scratch);
            }
            (u, v, qk) = (
                u.checked_rem_euclid(m).unwrap(),
                v.checked_rem_euclid(m).unwrap(),
                qk.checked_rem_euclid(m).unwrap(),
            );
            assert_eq!(
                (ctx.leave(&x), ctx.leave(&y), ctx.leave(&z)),
                (u.clone(), v.clone(), qk.clone()),
                "bit {k}, {bits} bits"
            );
        }
    }
}

/// Buffers that held a longer or a shorter number, of another modulus, give the same results.
#[test]
fn used_buffers_change_nothing() {
    let (long, short) = (&BigInt::ONE.shl(900) + &BigInt::ONE, BigInt::from(101));
    let (big, small) = (MontgomeryCtx::new(&long).unwrap(), MontgomeryCtx::new(&short).unwrap());
    let scratch = &mut MontScratch::default();
    let mut out = big.minus_one();
    for _ in 0..3 {
        small.mul_into(
            &mut out,
            &small.enter(&BigInt::from(77)),
            &small.enter(&BigInt::from(88)),
            scratch,
        );
        assert_eq!(small.leave(&out), BigInt::from(77 * 88 % 101));
        big.add_into(&mut out, &big.one(), &big.one());
        assert_eq!(big.leave(&out), BigInt::from(2));
        small.halve_into(&mut out, &small.one());
        assert_eq!(small.leave(&out), BigInt::from(51));
        out.clone_from(&big.minus_one());
        assert_eq!(big.leave(&out), BigInt::ONE.shl(900));
        // Results that are written whole, into a buffer of the other modulus, belong to their own.
        small.enter_into(&mut out, &BigInt::from(5), scratch);
        assert_eq!(small.leave(&out), BigInt::from(5));
        big.pow_into(&mut out, &big.enter(&BigInt::from(3)), &BigInt::from(4), scratch);
        assert_eq!(big.leave(&out), BigInt::from(81));
        small.pow_u64_into(&mut out, &small.enter(&BigInt::from(3)), 5, scratch);
        assert_eq!(small.leave(&out), BigInt::from(243 % 101));
        big.square_into(&mut out, &big.enter(&BigInt::from(9)), scratch);
        assert_eq!(big.leave(&out), BigInt::from(81));
    }
}

fn refused(f: impl FnOnce()) -> bool {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).err();
    std::panic::set_hook(hook);
    caught.is_some_and(|e| {
        e.downcast_ref::<&str>()
            .is_some_and(|t| t.contains("a residue of another modulus"))
    })
}

/// Every operation refuses a residue of another modulus, in every place. Also when both moduli have the same length and
/// the same low words, or differ in one bit only.
#[test]
fn a_mix_up_is_always_refused() {
    let two = |k: u64| BigInt::ONE.shl(k);
    let a = &two(128) + &BigInt::ONE;
    let pairs = [
        (a.clone(), &a + &two(64)),
        (a.clone(), &a + &two(127)),
        (a.clone(), &two(64) + &BigInt::ONE),
        (BigInt::from(3), BigInt::from(5)),
        (&a.shl(200) + &BigInt::ONE, &a.shl(201) + &BigInt::ONE),
    ];
    for (m, n) in &pairs {
        for (m, n) in [(m, n), (n, m)] {
            let (ctx, other) = (MontgomeryCtx::new(m).unwrap(), MontgomeryCtx::new(n).unwrap());
            let (x, y) = (&ctx.one(), &other.one());
            assert_ne!(x, y, "residues of different moduli are never equal");
            macro_rules! refuses {
                ($(|$out:ident, $s:ident| $call:expr;)*) => { $( {
                    let run = || {
                        let ($out, $s) = (&mut ctx.zero(), &mut MontScratch::default());
                        let _ = &$s;
                        let _ = $call;
                        let _ = &$out;
                    };
                    assert!(refused(run), "{} modulo {m} with a residue modulo {n}", stringify!($call));
                } )* };
            }
            refuses! {
                |o, s| ctx.leave(y);
                |o, s| ctx.is_zero(y);
                |o, s| ctx.is_one(y);
                |o, s| ctx.is_minus_one(y);
                |o, s| ctx.mul_into(o, x, y, s);
                |o, s| ctx.mul_into(o, y, x, s);
                |o, s| ctx.mul_assign(o, y, s);
                |o, s| ctx.mul_assign(&mut y.clone(), x, s);
                |o, s| ctx.square_into(o, y, s);
                |o, s| ctx.square_assign(&mut y.clone(), s);
                |o, s| ctx.add_into(o, x, y);
                |o, s| ctx.add_into(o, y, x);
                |o, s| ctx.add_assign(o, y);
                |o, s| ctx.add_assign(&mut y.clone(), x);
                |o, s| ctx.sub_into(o, x, y);
                |o, s| ctx.sub_into(o, y, x);
                |o, s| ctx.sub_assign(o, y);
                |o, s| ctx.sub_assign(&mut y.clone(), x);
                |o, s| ctx.neg_into(o, y);
                |o, s| ctx.neg_assign(&mut y.clone());
                |o, s| ctx.double_into(o, y);
                |o, s| ctx.double_assign(&mut y.clone());
                |o, s| ctx.halve_into(o, y);
                |o, s| ctx.halve_assign(&mut y.clone());
                |o, s| ctx.mul_small_into(o, y, 5, s);
                |o, s| ctx.mul_small_assign(&mut y.clone(), 5, s);
                |o, s| ctx.pow_into(o, y, &BigInt::from(5), s);
                |o, s| ctx.pow_u64_into(o, y, 5, s);
                |o, s| ctx.invert(y);
            }
            // Two contexts of the same modulus belong together.
            let again = MontgomeryCtx::new(m).unwrap();
            assert_eq!(again.leave(x), BigInt::ONE);
            assert_eq!(again.one(), *x);
        }
    }
}

#[test]
fn a_residue_shows_no_digits_and_may_go_to_other_threads() {
    fn anywhere<T: Send + Sync + 'static>(_: &T) {}
    let ctx = MontgomeryCtx::new(&BigInt::from(1_000_003)).unwrap();
    let x: Residue = ctx.enter(&BigInt::from(777));
    assert_eq!(format!("{x:?}"), "Residue(..)");
    anywhere(&ctx);
    anywhere(&x);
    anywhere(&MontScratch::default());
}
