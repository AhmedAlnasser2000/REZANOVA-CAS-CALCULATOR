// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Exact numbers inside operations (K1 specification G8).
//!
//! What is checked, and against what:
//!
//! - **The operations on a form `p·x + q`** (the form itself, a step, a sign, an absolute value, a remainder, a
//!   quotient, a minimum, a maximum): the binary64 result is the operation's exact range over the form's exact
//!   range, rounded once outward, with exactly the claim that is true of it. The exact range and the claim come from
//!   the referee of the interval tests (`support::range`), which is written from the definitions and knows nothing
//!   of forms.
//! - **The remainder of an exact number by a form,** whose exact range the referee does not give: every value at
//!   sampled divisors (the ends, the jumps and points next to the jumps) lies in the result, and the result's ends
//!   are reached.
//! - **The operations on exact numbers alone:** against the same operation written here, and the length limit at
//!   its edge.
//! - **Powers and roots of fractions that are not kept exactly:** on every value of the small formats and on
//!   fractions that are not values, against a search over the format's values.
//! - **Named cases,** through whole tapes.

mod support;

use rezanova_bigint::BigInt;
use rezanova_graph::base::evaluate::{Value, evaluate};
use rezanova_graph::base::exact::{self, MAX_EXACT_BITS, Outcome};
use rezanova_graph::base::tape::{Binary, Instruction, Tape, Unary};
use rezanova_graph::base::{Decoration, Enclosure, Rational};
use rezanova_graph::kernel::interval::{Decorated, Interval};
use rezanova_graph::kernel::round;
use support::exact_interval::Exact;
use support::range::{self, Ext, Step, Truth};
use support::small::Small;
use support::{LARGE, Rng, SMALL, boxes, next_down, next_up, q};

type Double = Decorated<f64>;

fn decimal(text: &str) -> Rational {
    Rational::from_decimal(text).unwrap()
}

fn cell(lo: f64, hi: f64) -> Double {
    Decorated::new(Interval::new(lo, hi).unwrap())
}

/// An exact number: typed decimals (most are not doubles), small fractions, and the families of `Rng::rational`.
fn a_number(rng: &mut Rng) -> Rational {
    const TYPED: [&str; 14] = [
        "0", "1", "-1", "0.1", "-0.7", "0.3", "2", "0.5", "1e23", "1e-400", "3", "-2.5", "0.2", "-0.1",
    ];
    match rng.below(5) {
        0 => rng.rational(),
        1 | 2 => q(rng.range(-12, 12), rng.range(1, 12)),
        _ => decimal(TYPED[rng.below(14) as usize]),
    }
}

fn a_cell(rng: &mut Rng) -> Double {
    Decorated::new(if rng.below(3) == 0 {
        boxes::interval(rng)
    } else {
        boxes::cell(rng)
    })
}

/// The exact range of `p·x + q` over a range of `x`, from the definition: the images of the two ends, in order.
fn image(x: &(Ext, Ext), p: &Rational, q: &Rational) -> (Ext, Ext) {
    if p.is_zero() {
        return (Ext::Fin(q.clone()), Ext::Fin(q.clone()));
    }
    let at = |end: &Ext| match end {
        Ext::Fin(value) => Ext::Fin(&(p * value) + q),
        Ext::Neg if p.is_positive() => Ext::Neg,
        Ext::Pos if p.is_positive() => Ext::Pos,
        Ext::Neg => Ext::Pos,
        Ext::Pos => Ext::Neg,
    };
    let (u, v) = (at(&x.0), at(&x.1));
    if u <= v { (u, v) } else { (v, u) }
}

fn point(value: &Rational) -> (Ext, Ext) {
    (Ext::Fin(value.clone()), Ext::Fin(value.clone()))
}

fn same(a: &Double, b: &Double) -> bool {
    let bounds = a.interval().is_empty() == b.interval().is_empty()
        && (a.interval().is_empty()
            || (a.interval().lo() == b.interval().lo() && a.interval().hi() == b.interval().hi()));
    bounds && a.decoration() == b.decoration() && a.is_differentiable() == b.is_differentiable()
}

/// What the kernel must give for an operation on the operand `x` whose truth is `truth`: the range rounded once
/// outward, and the weaker of the operand's claim and the operation's.
fn expected(x: &Double, truth: &Truth) -> Double {
    Decorated::with(
        range::hull::<f64>(&truth.range),
        truth.local.min(x.decoration()),
        truth.differentiable && x.is_differentiable(),
    )
}

/// How often each kind of answer was met, so a test can say that it reached them all.
#[derive(Default, Debug)]
struct Seen {
    com: u64,
    dac: u64,
    def: u64,
    nowhere: u64,
    left_to_the_intervals: u64,
}

impl Seen {
    fn note(&mut self, got: &Option<Double>) {
        match got {
            None => self.left_to_the_intervals += 1,
            Some(value) => match value.decoration() {
                Decoration::Com => self.com += 1,
                Decoration::Dac => self.dac += 1,
                Decoration::Def => self.def += 1,
                _ => self.nowhere += 1,
            },
        }
    }

    fn all(&self) -> bool {
        self.com > 0 && self.dac > 0 && self.def > 0 && self.nowhere > 0
    }
}

fn forms_against_the_definitions(seed: u64, count: usize) {
    let mut rng = Rng::new(seed);
    let mut seen: [Seen; 6] = Default::default();
    for _ in 0..count {
        let (x, p, q, c) = (
            a_cell(&mut rng),
            a_number(&mut rng),
            a_number(&mut rng),
            a_number(&mut rng),
        );
        let what = |name: &str| format!("{name} of {p:?}·x + {q:?} on {x:?} with {c:?}");
        // The form's own value: the operations take their ends from x and their claim from it.
        let formed = exact::affine(&x, &p, &q);
        let agree = |name: &str, got: &Double, truth: &Truth| {
            let want = expected(&formed, truth);
            assert!(same(got, &want), "{}: got {got:?}, expected {want:?}", what(name));
        };
        let Some(input) = range::bounds(x.interval()) else {
            // No value: nothing has one.
            let nowhere = Double::nowhere();
            assert!(same(&exact::affine(&x, &p, &q), &nowhere));
            for operation in [Unary::Floor, Unary::Ceil, Unary::Round, Unary::Sign] {
                assert!(same(
                    &exact::step(operation, &x, &p, &q, &formed).unwrap().value,
                    &nowhere
                ));
            }
            assert!(same(&exact::absolute(&x, &p, &q, &formed).unwrap(), &nowhere));
            assert!(same(
                &exact::remainder_by(&x, &p, &q, &c, &Double::number(&c), &formed).value,
                &nowhere
            ));
            assert!(same(&exact::remainder_of(&c, &x, &p, &q, &formed).unwrap(), &nowhere));
            assert!(same(&exact::quotient_of(&c, &x, &p, &q, &formed).unwrap(), &nowhere));
            assert!(same(
                &exact::extreme(Binary::Min, &x, &p, &q, &c, &Double::number(&c), &formed),
                &nowhere
            ));
            seen[0].nowhere += 1;
            continue;
        };
        let form = image(&input, &p, &q);
        let bounded = matches!(form, (Ext::Fin(_), Ext::Fin(_)));
        let zero = Ext::Fin(Rational::zero());

        // The form itself: the exact range rounded once, with the claim of x.
        let itself = Truth {
            range: Some(form.clone()),
            local: Decoration::Com,
            differentiable: true,
        };
        let want = expected(&x, &itself);
        assert!(
            same(&formed, &want),
            "{}: got {formed:?}, expected {want:?}",
            what("the form")
        );
        seen[0].note(&Some(formed));

        // Steps and the sign: from the exact ends, and left to the interval operation only for an unbounded form.
        for (operation, step) in [
            (Unary::Floor, Some(Step::Floor)),
            (Unary::Ceil, Some(Step::Ceil)),
            (Unary::Round, Some(Step::Round)),
            (Unary::Sign, None),
        ] {
            let got = exact::step(operation, &x, &p, &q, &formed).map(|stepped| stepped.value);
            assert_eq!(got.is_some(), bounded, "{}", what("a step"));
            if let Some(got) = &got {
                let truth = match step {
                    Some(step) => range::step(&form, step),
                    None => range::sign_of(&form),
                };
                agree(&format!("{operation:?}"), got, &truth);
            }
            seen[1].note(&got);
        }

        // The absolute value where the form has one sign.
        let got = exact::absolute(&x, &p, &q, &formed);
        let one_sign = form.0 >= zero || form.1 <= zero;
        assert_eq!(got.is_some(), one_sign, "{}", what("the absolute value"));
        if let Some(got) = &got {
            agree("the absolute value", got, &range::abs(&form));
        }

        // The remainder by an exact number: the referee's range is exact for a divisor that is one number.
        let got = exact::remainder_by(&x, &p, &q, &c, &Double::number(&c), &formed).value;
        let truth = range::modulo(&form, &point(&c));
        assert!(truth.range_is_exact);
        agree("the remainder by c", &got, &truth.truth);
        seen[2].note(&Some(got));

        // The remainder of an exact number: taken where the divisor is bounded and has one sign.
        let got = exact::remainder_of(&c, &x, &p, &q, &formed);
        let divides = bounded && (form.0 > zero || form.1 < zero);
        assert_eq!(got.is_some(), divides, "{}", what("the remainder of c"));
        if let Some(got) = &got {
            let exact_x = Exact::input(Some(input.clone()));
            let referee = exact::remainder_of(&c, &exact_x, &p, &q, &exact::affine(&exact_x, &p, &q)).unwrap();
            let (Ext::Fin(below), Ext::Fin(above)) = referee.range.clone().unwrap() else {
                panic!("{}: an unbounded remainder", what("the remainder of c"));
            };
            let (Ext::Fin(lo), Ext::Fin(hi)) = &form else {
                unreachable!()
            };
            remainders_fill(&what("the remainder of c"), &c, lo, hi, &below, &above);
            // What is true of it: the referee's claim, except that the remainder of zero is zero everywhere,
            // which the referee calls a jump.
            let mut truth = range::modulo(&point(&c), &form).truth;
            if c.is_zero() {
                truth.local = Decoration::Com;
            }
            truth.range = referee.range;
            agree("the remainder of c", got, &truth);
        }
        seen[3].note(&got);

        // The quotient of an exact number: taken where the divisor has one sign.
        let got = exact::quotient_of(&c, &x, &p, &q, &formed);
        assert_eq!(
            got.is_some(),
            form.0 > zero || form.1 < zero,
            "{}",
            what("the quotient of c")
        );
        if let Some(got) = &got {
            agree("the quotient of c", got, &range::div(&point(&c), &form));
        }
        seen[4].note(&got);

        // The smaller and the larger of the form and an exact number.
        let got = exact::extreme(Binary::Min, &x, &p, &q, &c, &Double::number(&c), &formed);
        agree("the minimum", &got, &range::min(&form, &point(&c)));
        seen[5].note(&Some(got));
        let got = exact::extreme(Binary::Max, &x, &p, &q, &c, &Double::number(&c), &formed);
        agree("the maximum", &got, &range::max(&form, &point(&c)));
    }
    // Every kind of answer was reached: one value, a jump on the edge, across a jump.
    assert!(
        seen[0].com > 0 && seen[0].dac > 0 && seen[0].nowhere > 0,
        "forms: {:?}",
        seen[0]
    );
    assert!(
        seen[1].com > 0 && seen[1].dac > 0 && seen[1].def > 0 && seen[1].left_to_the_intervals > 0,
        "steps: {:?}",
        seen[1]
    );
    assert!(seen[2].all(), "remainders by c: {:?}", seen[2]);
    assert!(
        seen[3].com > 0 && seen[3].dac > 0 && seen[3].def > 0 && seen[3].left_to_the_intervals > 0,
        "remainders of c: {:?}",
        seen[3]
    );
    assert!(
        seen[4].com > 0 && seen[4].left_to_the_intervals > 0,
        "quotients: {:?}",
        seen[4]
    );
    std::println!("{count} forms: {seen:?}");
}

/// The remainders of `c` by divisors in `[lo, hi]` (one sign, zero not inside) all lie in `[below, above]`, and
/// both ends are reached: by a value, or within one part in 2^190 by values next to a jump.
fn remainders_fill(what: &str, c: &Rational, lo: &Rational, hi: &Rational, below: &Rational, above: &Rational) {
    let tiny = Rational::new(BigInt::ONE, BigInt::ONE.shl(200)).unwrap();
    let mut divisors = vec![lo.clone(), hi.clone(), &(lo + hi) * &q(1, 2)];
    for end in [lo, hi] {
        let near = Rational::from_integer(c.checked_div(end).unwrap().floor());
        for offset in -1..=2 {
            let k = &near + &Rational::from(offset);
            let Some(jump) = c.checked_div(&k) else { continue };
            if jump < *lo || jump > *hi {
                continue;
            }
            // Next to the jump on each side, well inside the piece between it and the next jump.
            let piece = jump.abs().checked_div(&(&k.abs() + &Rational::one())).unwrap();
            let step = |room: Rational| &(if room < piece { room } else { piece.clone() }) * &tiny;
            divisors.push(&jump + &step(hi - &jump));
            divisors.push(&jump - &step(&jump - lo));
            divisors.push(jump);
        }
    }
    let values: Vec<Rational> = divisors.iter().map(|d| range::modulo_at(c, d)).collect();
    for (value, divisor) in values.iter().zip(&divisors) {
        assert!(
            below <= value && value <= above,
            "{what}: by {divisor:?} it is {value:?}, outside [{below:?}, {above:?}]"
        );
    }
    let larger = if lo.abs() > hi.abs() { lo.abs() } else { hi.abs() };
    let slack = &larger * &Rational::new(BigInt::ONE, BigInt::ONE.shl(190)).unwrap();
    let (least, most) = (values.iter().min().unwrap(), values.iter().max().unwrap());
    assert!(
        (least - below) <= slack && (above - most) <= slack,
        "{what}: [{below:?}, {above:?}] is not reached, the values go from {least:?} to {most:?}"
    );
}

#[test]
fn operations_on_a_form_are_exact_ranges_rounded_once() {
    forms_against_the_definitions(0x6738_0001, SMALL * 4);
}

#[test]
#[ignore = "large: run optimized by npm run test:rust-core"]
fn operations_on_a_form_are_exact_ranges_rounded_once_large() {
    forms_against_the_definitions(0x6738_0002, LARGE);
}

/// The operations on exact numbers alone, written here from their definitions.
#[test]
fn operations_on_exact_numbers_are_exact() {
    let mut rng = Rng::new(0x6738_0003);
    let whole = |n: BigInt| Outcome::Number(Rational::from_integer(n));
    for _ in 0..SMALL * 2 {
        let (x, y) = (a_number(&mut rng), a_number(&mut rng));
        assert_eq!(exact::unary(Unary::Neg, &x), Outcome::Number(&Rational::zero() - &x));
        assert_eq!(
            exact::unary(Unary::Abs, &x),
            Outcome::Number(if x.is_negative() { -&x } else { x.clone() })
        );
        assert_eq!(exact::unary(Unary::Floor, &x), whole(x.floor()));
        assert_eq!(exact::unary(Unary::Ceil, &x), whole(x.ceil()));
        assert_eq!(exact::unary(Unary::Round, &x), whole(x.round_ties_even()));
        assert_eq!(exact::unary(Unary::Sign, &x), whole(BigInt::from(x.signum())));
        match exact::unary(Unary::Sqrt, &x) {
            Outcome::Nowhere => assert!(x.is_negative()),
            Outcome::Number(root) => assert!(!root.is_negative() && &root * &root == x),
            Outcome::Root(of) => {
                // Not the square of a fraction: neither part of the lowest terms is a square, or one is not.
                let squares = |n: &BigInt| n.isqrt().is_some_and(|r| &(&r * &r) == n);
                assert!(of == x && !(squares(x.numerator()) && squares(x.denominator())));
            }
            other => panic!("the root of {x:?}: {other:?}"),
        }
        assert_eq!(exact::binary(Binary::Add, &x, &y), Outcome::Number(&x + &y));
        assert_eq!(exact::binary(Binary::Sub, &x, &y), Outcome::Number(&x - &y));
        assert_eq!(exact::binary(Binary::Mul, &x, &y), Outcome::Number(&x * &y));
        assert_eq!(
            exact::binary(Binary::Min, &x, &y),
            Outcome::Number(if x <= y { x.clone() } else { y.clone() })
        );
        assert_eq!(
            exact::binary(Binary::Max, &x, &y),
            Outcome::Number(if x >= y { x.clone() } else { y.clone() })
        );
        if y.is_zero() {
            assert_eq!(exact::binary(Binary::Div, &x, &y), Outcome::Nowhere);
            assert_eq!(exact::binary(Binary::Mod, &x, &y), Outcome::Nowhere);
        } else {
            assert_eq!(
                exact::binary(Binary::Div, &x, &y),
                Outcome::Number(x.checked_div(&y).unwrap())
            );
            assert_eq!(
                exact::binary(Binary::Mod, &x, &y),
                Outcome::Number(range::modulo_at(&x, &y))
            );
        }
        let n = rng.range(-6, 6);
        match exact::pown(&x, n) {
            Outcome::Nowhere => assert!(x.is_zero() && n < 0),
            Outcome::Number(power) => assert_eq!(Some(power), x.pow(n)),
            other => panic!("{x:?} to the power {n}: {other:?}"),
        }
    }
    // Square roots of squares of fractions are fractions.
    assert_eq!(exact::unary(Unary::Sqrt, &q(1, 9)), Outcome::Number(q(1, 3)));
    assert_eq!(
        exact::unary(Unary::Sqrt, &decimal("2.25")),
        Outcome::Number(decimal("1.5"))
    );
    assert_eq!(exact::unary(Unary::Sqrt, &q(0, 1)), Outcome::Number(q(0, 1)));
    assert_eq!(exact::unary(Unary::Sqrt, &q(2, 9)), Outcome::Root(q(2, 9)));
    assert_eq!(exact::unary(Unary::Sqrt, &q(-4, 1)), Outcome::Nowhere);
    // 0⁰ is 1, as for the interval power; zero to a negative power has no value.
    assert_eq!(exact::pown(&q(0, 1), 0), Outcome::Number(q(1, 1)));
    assert_eq!(exact::pown(&q(0, 1), -2), Outcome::Nowhere);
    assert_eq!(exact::pown(&q(-1, 1), i64::MIN), Outcome::Number(q(1, 1)));
    assert_eq!(exact::pown(&q(-1, 1), i64::MAX), Outcome::Number(q(-1, 1)));
}

/// The length limit: a number of exactly the limit's bits is kept, one bit more is not; nothing is refused.
#[test]
fn the_length_limit_is_where_it_is_said_to_be() {
    let two_to = |k: u64| Rational::from_integer(BigInt::ONE.shl(k));
    // 2^k has k + 1 bits, and its denominator 1 has one.
    let (at_the_limit, beyond) = (two_to(MAX_EXACT_BITS - 2), two_to(MAX_EXACT_BITS - 1));
    assert_eq!(exact::length(&at_the_limit), MAX_EXACT_BITS);
    assert_eq!(exact::kept(at_the_limit.clone()), Outcome::Number(at_the_limit.clone()));
    assert_eq!(exact::kept(beyond.clone()), Outcome::Long(beyond.clone()));
    // A sum, a product and a quotient that come out too long are handed back whole, to be enclosed once.
    let one = Rational::one();
    assert_eq!(
        exact::binary(Binary::Mul, &at_the_limit, &q(2, 1)),
        Outcome::Long(beyond.clone())
    );
    assert_eq!(
        exact::binary(Binary::Add, &at_the_limit, &at_the_limit),
        Outcome::Long(beyond.clone())
    );
    assert_eq!(
        exact::binary(Binary::Div, &one, &beyond),
        Outcome::Long(one.checked_div(&beyond).unwrap())
    );
    // A power within the limit is exact, whatever the base and the exponent; one beyond it is not formed.
    assert_eq!(
        exact::pown(&q(2, 1), MAX_EXACT_BITS as i64 - 2),
        Outcome::Number(at_the_limit)
    );
    assert_eq!(
        exact::pown(&q(2, 1), MAX_EXACT_BITS as i64 - 1),
        Outcome::Power(q(2, 1), MAX_EXACT_BITS as i64 - 1)
    );
    let three = exact::pown(&q(3, 1), 41_000);
    assert!(matches!(&three, Outcome::Number(power) if exact::length(power) <= MAX_EXACT_BITS));
    assert!(matches!(
        exact::pown(&q(3, 1), 42_000),
        Outcome::Long(_) | Outcome::Power(..)
    ));
    assert_eq!(
        exact::pown(&decimal("1.0000001"), 1_000_000_000),
        Outcome::Power(decimal("1.0000001"), 1_000_000_000)
    );
    assert_eq!(exact::pown(&q(3, 2), i64::MIN), Outcome::Power(q(3, 2), i64::MIN));
}

fn small_bounds<const P: u32>(what: &str, got: round::Bounds<Small<P>>, want: (Small<P>, Small<P>)) {
    assert!(
        got.lo.same(want.0) && got.hi.same(want.1),
        "{what} (P = {P}): got {got:?}, expected {want:?}"
    );
}

/// Fractions that are values of no binary format, and a few that are: `u/v` for small `u` and `v`, scaled.
fn fractions() -> Vec<Rational> {
    let mut all = Vec::new();
    for u in 1..=24i64 {
        for v in 1..=24i64 {
            for scale in [1i64, 64, 4096] {
                all.push(q(u, v * scale));
                all.push(q(-u * scale, v));
            }
        }
    }
    all
}

/// Powers of fractions: every value of the format and fractions that are not values, against the power formed
/// exactly and placed by a search over the format's values.
fn powers_of_fractions<const P: u32>(reach: i64) {
    let values = Small::<P>::all().map(|value| value.exact());
    let (mut exact, mut inexact, mut overflow, mut vanishing) = (0u64, 0u64, 0u64, 0u64);
    for c in values.chain(fractions()) {
        for n in -reach..=reach {
            let got = round::pown_rational::<Small<P>>(&c, n);
            let Some(power) = c.pow(n) else {
                assert!(c.is_zero() && n < 0 && got.is_none(), "{c:?} to the power {n}: {got:?}");
                continue;
            };
            let want = Small::<P>::bounds_of(&power);
            small_bounds(&format!("{c:?} to the power {n}"), got.unwrap(), want);
            exact += u64::from(want.0.same(want.1));
            inexact += u64::from(!want.0.same(want.1));
            overflow += u64::from(!want.0.is_finite() || !want.1.is_finite());
            vanishing += u64::from(!want.0.same(want.1) && (want.0.is_zero() || want.1.is_zero()));
        }
    }
    assert!(exact > 0 && inexact > 0 && overflow > 0 && vanishing > 0);
}

/// Powers that cannot be formed: far beyond the range on either side, for a fraction that is not a value.
fn huge_powers_of_fractions<const P: u32>() {
    let largest = Small::<P>::finite(false, Small::<P>::value(Small::<P>::COUNT - 1));
    let (zero, smallest) = (Small::<P>::finite(false, 0), Small::<P>::finite(false, 1));
    let beyond = (largest, Small::<P>::infinite(false));
    let vanishing = (zero, smallest);
    for n in [1_000_003i64, 1 << 40, i64::MAX] {
        for (c, grows) in [(q(4, 3), true), (q(10_001, 10_000), true), (q(2, 3), false)] {
            let up = round::pown_rational::<Small<P>>(&c, n).unwrap();
            let down = round::pown_rational::<Small<P>>(&c, -n).unwrap();
            small_bounds("a huge power", up, if grows { beyond } else { vanishing });
            small_bounds("a huge negative power", down, if grows { vanishing } else { beyond });
        }
    }
    let odd = round::pown_rational::<Small<P>>(&q(-4, 3), 1_000_003).unwrap();
    assert!(odd.lo.same(Small::infinite(true)) && odd.hi.neg && odd.hi.units == largest.units);
}

/// Square roots of fractions: the largest value whose square is not above the fraction, and the smallest whose
/// square is not below it.
fn roots_of_fractions<const P: u32>() {
    let values = Small::<P>::all().filter(|value| !value.neg).map(|value| value.exact());
    let positive = fractions().into_iter().filter(|c| c.is_positive());
    let (mut exact, mut inexact) = (0u64, 0u64);
    for c in values.chain(positive) {
        // h half units against √c: h² against c · 4 · 4^ONE.
        let top = c.numerator().shl(2 * u64::from(Small::<P>::ONE) + 2);
        let want = Small::<P>::bounds(false, |h| {
            (&(&BigInt::from(h) * &BigInt::from(h)) * c.denominator()).cmp(&top)
        });
        small_bounds(
            &format!("the root of {c:?}"),
            round::sqrt_rational::<Small<P>>(&c),
            want,
        );
        exact += u64::from(want.0.same(want.1));
        inexact += u64::from(!want.0.same(want.1));
    }
    assert!(exact > 0 && inexact > 0);
    // A hair above a square: the whole root of the scaled fraction comes out even, and only the division's
    // remainder says that the root is above the value.
    let hair = Rational::new(BigInt::ONE, BigInt::ONE.shl(4_000)).unwrap();
    for value in Small::<P>::all().filter(|value| !value.neg && !value.is_zero()) {
        let square = &value.exact() * &value.exact();
        let above = round::succ(value);
        if above.is_finite() {
            small_bounds(
                &format!("the root of a hair above the square of {value:?}"),
                round::sqrt_rational::<Small<P>>(&(&square + &hair)),
                (value, above),
            );
        }
    }
    // Far outside the range: the root of a number beyond the square of the largest value, and of one whose root
    // is below the smallest step.
    let largest = Small::<P>::finite(false, Small::<P>::value(Small::<P>::COUNT - 1));
    let huge = Rational::from_integer(BigInt::ONE.shl(4_000)) + q(1, 3);
    small_bounds(
        "the root of a huge number",
        round::sqrt_rational::<Small<P>>(&huge),
        (largest, Small::infinite(false)),
    );
    let tiny = q(1, 3)
        .checked_div(&Rational::from_integer(BigInt::ONE.shl(4_000)))
        .unwrap();
    small_bounds(
        "the root of a tiny number",
        round::sqrt_rational::<Small<P>>(&tiny),
        (Small::finite(false, 0), Small::finite(false, 1)),
    );
}

#[test]
fn powers_and_roots_of_fractions_on_the_small_formats() {
    powers_of_fractions::<4>(9);
    huge_powers_of_fractions::<4>();
    huge_powers_of_fractions::<5>();
    roots_of_fractions::<4>();
    roots_of_fractions::<5>();
    roots_of_fractions::<6>();
}

#[test]
#[ignore = "large: run optimized by npm run test:rust-core"]
fn powers_of_fractions_on_the_small_formats_large() {
    powers_of_fractions::<5>(24);
    powers_of_fractions::<6>(40);
    huge_powers_of_fractions::<6>();
}

/// Powers and roots of fractions in binary64. A power short enough to form is formed and rounded once each way. A
/// root, and a power too long to form, are compared with the referee's own enclosures (300 and 600 leading bits, by
/// another method): the kernel's two bounds are the doubles around them.
#[test]
fn powers_and_roots_of_fractions_in_binary64() {
    let mut rng = Rng::new(0x6738_0004);
    let around = |what: &str, got: Double, referee: Exact| {
        let Some((Ext::Fin(lo), Ext::Fin(hi))) = referee.range else {
            panic!("{what}: the referee has no bounds");
        };
        let (below, above) = (got.interval().lo(), got.interval().hi());
        assert!(
            range::hull::<f64>(&Some((Ext::Fin(lo.clone()), Ext::Fin(lo)))).lo() == below
                && range::hull::<f64>(&Some((Ext::Fin(hi.clone()), Ext::Fin(hi)))).hi() == above,
            "{what}: {got:?}"
        );
        assert!(below == above || next_up(below) == above || above == f64::INFINITY && below == f64::MAX);
    };
    for _ in 0..SMALL {
        let c = a_number(&mut rng);
        if c.is_zero() {
            continue;
        }
        let n = match rng.below(4) {
            0 => rng.range(-40, 40),
            1 => rng.range(-3000, 3000),
            _ => rng.range(-12, 12),
        };
        // Powers short enough to form: the power itself, rounded once each way.
        if exact::length(&c) as i64 * n.abs() < 400_000 {
            let power = c.pow(n).unwrap();
            let want = range::hull::<f64>(&Some((Ext::Fin(power.clone()), Ext::Fin(power))));
            let got = Double::number_pown(&c, n);
            assert!(
                got.interval().lo() == want.lo() && got.interval().hi() == want.hi(),
                "{c:?} to the power {n}: {got:?}, expected {want:?}"
            );
        }
        if c.is_positive() {
            around(
                &format!("the root of {c:?}"),
                Double::number_sqrt(&c),
                Exact::number_sqrt(&c),
            );
        }
    }
    // A hair above 1 and above 2.25: the root is above 1 and above 1.5, by less than any double can show.
    let hair = Rational::new(BigInt::ONE, BigInt::ONE.shl(4_000)).unwrap();
    let root = Double::number_sqrt(&(&q(1, 1) + &hair));
    assert!(root.interval().lo() == 1.0 && root.interval().hi() == next_up(1.0));
    let root = Double::number_sqrt(&(&decimal("2.25") + &hair));
    assert!(root.interval().lo() == 1.5 && root.interval().hi() == next_up(1.5));
    // 1.0000001^(10^9) is e^99.999995…: the two doubles around it, without forming a number of 46 thousand million
    // bits.
    let got = Double::number_pown(&decimal("1.0000001"), 1_000_000_000);
    around(
        "1.0000001^(10^9)",
        got,
        Exact::number_pown(&decimal("1.0000001"), 1_000_000_000),
    );
    assert!(got.interval().lo() > 2.688e43 && got.interval().hi() < 2.689e43);
    assert!(got.decoration() == Decoration::Com && got.is_differentiable());
}

fn tape(symbols: &str, code: &str, result: usize) -> Tape {
    let text = format!(
        r#"{{"contract":"rezanova-graph/tape","version":1,"symbols":[{symbols}],"code":[{code}],"result":{result}}}"#
    );
    Tape::load(&text).unwrap_or_else(|error| panic!("{error:?}: {text}"))
}

const X: &str = r#"{"name":"x","kind":"box"}"#;
const XA: &str = r#"{"name":"x","kind":"box"},{"name":"a","kind":"parameter"}"#;

/// The result of a tape of one box symbol on a cell, with the parameter values given.
fn on(tape: &Tape, x: (f64, f64), parameters: &[f64]) -> Double {
    let evaluation = evaluate(tape, &[cell(x.0, x.1)], parameters).unwrap();
    match evaluation.result(tape) {
        Value::Scalar(value) => *value,
        Value::List(_) => panic!("a list"),
    }
}

fn is(value: Double, lo: f64, hi: f64, decoration: Decoration, differentiable: bool) -> bool {
    value.interval().lo() == lo
        && value.interval().hi() == hi
        && value.decoration() == decoration
        && value.is_differentiable() == differentiable
}

fn nowhere(value: Double) -> bool {
    value.interval().is_empty() && value.decoration() == Decoration::Trv
}

/// The two doubles around a typed number that is not one.
fn around(text: &str) -> (f64, f64) {
    let value = Double::number(&decimal(text));
    (value.interval().lo(), value.interval().hi())
}

#[test]
fn a_remainder_by_a_typed_decimal_knows_its_tooth() {
    // mod(x, 0.1): 0.3 is the fourth tooth's left edge, and it is not a double.
    let teeth = tape(X, r#"["symbol",0],["number","0.1"],["mod",0,1]"#, 2);
    let (below, above) = around("0.3");
    // The double just below 0.3 is on the third tooth, at its top: 0.3 − 0.2 less a hair.
    let third = on(&teeth, (below, below), &[]);
    assert!(third.decoration() == Decoration::Com && third.is_differentiable());
    assert!(third.interval().lo() > 0.0999 && third.interval().hi() < 0.1);
    // The double just above is on the fourth, at its bottom.
    let fourth = on(&teeth, (above, above), &[]);
    assert!(fourth.decoration() == Decoration::Com && fourth.interval().lo() > 0.0 && fourth.interval().hi() < 1e-16);
    // A cell that ends at the double below 0.3 is on one tooth, and the remainder is smooth there.
    let whole_tooth = on(&teeth, (0.25, below), &[]);
    assert!(whole_tooth.decoration() == Decoration::Com && whole_tooth.is_differentiable());
    assert!(whole_tooth.interval().lo() > 0.0499 && whole_tooth.interval().hi() < 0.1);
    // Across 0.3: the whole tooth, from 0 to the double above 0.1, defined and nothing more.
    assert!(is(
        on(&teeth, (below, above), &[]),
        0.0,
        around("0.1").1,
        Decoration::Def,
        false
    ));
    // A tooth's edge that is a double: mod(x, 0.25) on [0.5, 0.6] starts on the jump, and is continuous on the cell.
    let quarters = tape(X, r#"["symbol",0],["number","0.25"],["mod",0,1]"#, 2);
    let edge = on(&quarters, (0.5, 0.625), &[]);
    assert!(is(edge, 0.0, 0.125, Decoration::Dac, true));
    // A remainder by zero has no value, also by a slider at zero.
    let by_a = tape(XA, r#"["symbol",0],["symbol",1],["mod",0,1]"#, 2);
    assert!(nowhere(on(&by_a, (1.0, 2.0), &[0.0])));
    assert!(is(on(&by_a, (1.0, 2.0), &[4.0]), 1.0, 2.0, Decoration::Com, true));
}

#[test]
fn a_remainder_of_a_typed_number_by_a_variable_has_its_true_range() {
    // mod(−0.7, x) on [2, 3]: the quotient is −1 everywhere, the remainder −0.7 + x.
    let of = tape(X, r#"["number","-0.7"],["symbol",0],["mod",0,1]"#, 2);
    let (low, high) = (around("1.3"), around("2.3"));
    assert!(is(on(&of, (2.0, 3.0), &[]), low.0, high.1, Decoration::Com, true));
    // On [0.5, 3] the quotients differ: from 0 to the value at 3, which is above every jump's limit.
    assert!(is(on(&of, (0.5, 3.0), &[]), 0.0, high.1, Decoration::Def, false));
    // mod(10, x) on [3.2, 4.9]: one jump, at 10/3; the remainder stays below 10/3, far below 4.9.
    let ten = tape(X, r#"["number","10"],["symbol",0],["mod",0,1]"#, 2);
    let got = on(&ten, (3.2, 4.9), &[]);
    let third = Double::number(&q(10, 3));
    assert!(is(got, 0.0, third.interval().hi(), Decoration::Def, false));
    // A negative divisor mirrors it.
    let got = on(&ten, (-4.9, -3.2), &[]);
    // mod(10, y) for y < 0 is −mod(−10, −y): −10 by [3.2, 4.9] has the quotients −4 and −3; the supremum is the
    // larger of 3·4.9 − 10 = 4.7 and 10/3.
    let top = Double::number(&(&(&q(3, 1) * &Rational::from_f64(4.9).unwrap()) - &q(10, 1)));
    assert!(is(got, -top.interval().hi(), 0.0, Decoration::Def, false));
    // A cell that contains zero in the divisor is left to the interval remainder: partly defined.
    assert!(on(&ten, (-1.0, 1.0), &[]).decoration() == Decoration::Trv);
}

#[test]
fn steps_and_signs_of_a_form_are_decided_at_its_exact_ends() {
    // floor(0.1·x + 0.3): at x = 7 the form is exactly 1, which no double arithmetic on 0.1 and 0.3 knows.
    let floor = tape(
        X,
        r#"["symbol",0],["number","0.1"],["mul",0,1],["number","0.3"],["add",2,3],["floor",4]"#,
        5,
    );
    assert_eq!(floor.code().len(), 5, "{:?}", floor.code());
    // Up to 7: the floor is 0 before 7 and 1 at 7.
    assert!(is(on(&floor, (6.5, 7.0), &[]), 0.0, 1.0, Decoration::Def, false));
    // Ending just before 7: 0 everywhere, with no jump on the cell.
    assert!(is(
        on(&floor, (6.5, next_down(7.0)), &[]),
        0.0,
        0.0,
        Decoration::Com,
        true
    ));
    // Starting at 7: 1 everywhere, the jump on the cell's edge.
    assert!(is(on(&floor, (7.0, 7.5), &[]), 1.0, 1.0, Decoration::Dac, true));
    // sign(x − 10^-400): the number is below every positive double, and not zero.
    let sign = tape(X, r#"["symbol",0],["number","1e-400"],["sub",0,1],["sign",2]"#, 3);
    assert!(is(on(&sign, (0.0, 0.0), &[]), -1.0, -1.0, Decoration::Com, true));
    let least = f64::from_bits(1);
    assert!(is(on(&sign, (least, 1.0), &[]), 1.0, 1.0, Decoration::Com, true));
    assert!(is(on(&sign, (0.0, least), &[]), -1.0, 1.0, Decoration::Def, false));
    // A step of a typed whole number beyond 2^53 is the number: floor(10^23) − 10^23 is exactly zero.
    let big = tape(
        X,
        r#"["number","1e23"],["floor",0],["sub",1,0],["symbol",0],["add",2,3]"#,
        4,
    );
    assert_eq!(big.code(), [Instruction::Symbol(0)]);
    // |x − 0.1| is smooth on a cell that starts at the double above 0.1, and not on one that starts below it.
    let distance = tape(X, r#"["symbol",0],["number","0.1"],["sub",0,1],["abs",2]"#, 3);
    let (below, above) = around("0.1");
    assert!(on(&distance, (above, 1.0), &[]).is_differentiable());
    assert!(!on(&distance, (below, 1.0), &[]).is_differentiable());
    assert!(on(&distance, (-1.0, below), &[]).is_differentiable());
}

#[test]
fn a_comparison_with_a_typed_number_is_exact() {
    // max(0.1, 0.1) is 0.1.
    let same = tape(
        X,
        r#"["number","0.1"],["number","0.1"],["max",0,1],["symbol",0],["add",2,3]"#,
        4,
    );
    assert_eq!(
        same.code(),
        [
            Instruction::Number(decimal("0.1")),
            Instruction::Symbol(0),
            Instruction::Number(decimal("1")),
            Instruction::Affine {
                value: 1,
                scale: 2,
                shift: 0
            },
        ]
    );
    // max(0.1·x, 0.1) at x = 1: both sides are 0.1 exactly, and the result is the two doubles around it.
    let tie = tape(X, r#"["symbol",0],["number","0.1"],["mul",0,1],["max",2,1]"#, 3);
    let (below, above) = around("0.1");
    assert!(is(on(&tie, (1.0, 1.0), &[]), below, above, Decoration::Com, true));
    // Left of 1 the number wins everywhere, right of it the form: smooth on both, with a corner only across 1.
    assert!(is(on(&tie, (0.0, 1.0), &[]), below, above, Decoration::Com, true));
    assert!(on(&tie, (1.0, 2.0), &[]).is_differentiable());
    assert!(!on(&tie, (0.5, 2.0), &[]).is_differentiable());
    // min(x, 0.1) on a cell that ends at the double below 0.1 is x itself.
    let least = tape(X, r#"["symbol",0],["number","0.1"],["min",0,1]"#, 2);
    assert!(is(on(&least, (0.0, below), &[]), 0.0, below, Decoration::Com, true));
    assert!(is(on(&least, (0.0, above), &[]), 0.0, above, Decoration::Com, false));
}

#[test]
fn chains_with_exact_numbers_are_one_form() {
    // (x + 0.1) + 0.2 is x + 0.3, with 0.3 itself: at x = 0 the two doubles around 0.3.
    let chain = tape(
        X,
        r#"["symbol",0],["number","0.1"],["add",0,1],["number","0.2"],["add",2,3]"#,
        4,
    );
    assert_eq!(
        chain.code(),
        [
            Instruction::Symbol(0),
            Instruction::Number(decimal("1")),
            Instruction::Number(decimal("0.3")),
            Instruction::Affine {
                value: 0,
                scale: 1,
                shift: 2
            },
        ]
    );
    let (below, above) = around("0.3");
    assert!(is(on(&chain, (0.0, 0.0), &[]), below, above, Decoration::Com, true));
    // x/3 − 1 is (1/3)·x − 1; 0.1·x + 0.3·x is 0.4·x; x − x is 0·x, which is 0 wherever x has a value.
    let third = tape(
        X,
        r#"["symbol",0],["number","3"],["div",0,1],["number","1"],["sub",2,3]"#,
        4,
    );
    assert!(is(on(&third, (3.0, 6.0), &[]), 0.0, 1.0, Decoration::Com, true));
    let sum = tape(
        X,
        r#"["symbol",0],["number","0.1"],["mul",0,1],["number","0.3"],["mul",0,3],["add",2,4]"#,
        5,
    );
    assert!(is(on(&sum, (5.0, 10.0), &[]), 2.0, 4.0, Decoration::Com, true));
    let nothing = tape(X, r#"["symbol",0],["sub",0,0]"#, 1);
    assert!(is(on(&nothing, (-1e300, 1e300), &[]), 0.0, 0.0, Decoration::Com, true));
    assert!(is(
        on(&nothing, (f64::NEG_INFINITY, 1.0), &[]),
        0.0,
        0.0,
        Decoration::Dac,
        true
    ));
    // c − (0.5·x + 1) with a slider c: the opposite factor, and the slider in the addend, once per call.
    let slider = tape(
        XA,
        r#"["symbol",0],["number","0.5"],["mul",0,1],["number","1"],["add",2,3],["symbol",1],["sub",5,4]"#,
        6,
    );
    assert!(is(on(&slider, (2.0, 4.0), &[10.0]), 7.0, 8.0, Decoration::Com, true));
    assert!(is(
        on(&slider, (2.0, 4.0), &[0.25]),
        -2.75,
        -1.75,
        Decoration::Com,
        true
    ));
    // A difference of two forms of one value: (0.5·x + 1) − (0.25·x + 3) is 0.25·x − 2.
    let difference = tape(
        X,
        r#"["symbol",0],["number","0.5"],["mul",0,1],["number","1"],["add",2,3],
           ["number","0.25"],["mul",0,5],["number","3"],["add",6,7],["sub",4,8]"#,
        9,
    );
    assert_eq!(difference.code().len(), 4, "{:?}", difference.code());
    assert!(is(on(&difference, (4.0, 8.0), &[]), -1.0, 0.0, Decoration::Com, true));
    // Their sum is 0.75·x + 4.
    let sum = tape(
        X,
        r#"["symbol",0],["number","0.5"],["mul",0,1],["number","1"],["add",2,3],
           ["number","0.25"],["mul",0,5],["number","3"],["add",6,7],["add",4,8]"#,
        9,
    );
    assert!(is(on(&sum, (4.0, 8.0), &[]), 7.0, 10.0, Decoration::Com, true));
    // Two sliders, with the variable between them in the tape's symbols: a·x + b reads each at its own place.
    let two = tape(
        r#"{"name":"a","kind":"parameter"},{"name":"x","kind":"box"},{"name":"b","kind":"parameter"}"#,
        r#"["symbol",0],["symbol",1],["mul",0,1],["symbol",2],["add",2,3]"#,
        4,
    );
    assert!(is(
        on(&two, (1.0, 2.0), &[3.0, 10.0]),
        13.0,
        16.0,
        Decoration::Com,
        true
    ));
    assert!(is(
        on(&two, (1.0, 2.0), &[10.0, 3.0]),
        13.0,
        23.0,
        Decoration::Com,
        true
    ));
    // The opposite of a form is a form.
    let opposite = tape(X, r#"["symbol",0],["number","0.1"],["add",0,1],["neg",2]"#, 3);
    let (below, above) = around("0.1");
    assert!(is(
        on(&opposite, (0.0, 0.0), &[]),
        -above,
        -below,
        Decoration::Com,
        true
    ));
}

#[test]
fn an_exact_part_without_a_value_gives_no_value() {
    // x/0, x/a and x + 1/a at a = 0, 0/0, 0^-1 and √(−1): no value anywhere, never a number.
    for code in [
        r#"["symbol",0],["number","0"],["div",0,1]"#,
        r#"["symbol",0],["symbol",1],["div",0,1]"#,
        r#"["symbol",0],["number","1"],["symbol",1],["div",1,2],["add",0,3]"#,
        r#"["symbol",0],["number","0"],["div",1,1],["add",0,2]"#,
        r#"["symbol",0],["symbol",1],["pown",1,-1],["add",0,2]"#,
        r#"["symbol",0],["number","-1"],["sqrt",1],["mul",0,2]"#,
        // (x − x)·(1/a): the factor 0·(1/a) is not 0 where 1/a has no value.
        r#"["symbol",0],["sub",0,0],["number","1"],["symbol",1],["div",2,3],["mul",1,4]"#,
        // 0·(1/a) + x likewise, and 0·a⁻¹ + x, and 0·mod(1, a) + x.
        r#"["symbol",0],["number","0"],["number","1"],["symbol",1],["div",2,3],["mul",1,4],["add",0,5]"#,
        r#"["symbol",0],["number","0"],["symbol",1],["pown",2,-1],["mul",1,3],["add",0,4]"#,
        r#"["symbol",0],["number","0"],["number","1"],["symbol",1],["mod",2,3],["mul",1,4],["add",0,5]"#,
    ] {
        let instructions = code.matches('[').count();
        let without = tape(XA, code, instructions - 1);
        assert!(nowhere(on(&without, (1.0, 2.0), &[0.0])), "{code}");
    }
    // 0·√a + x where the slider is negative: no value either.
    let root = tape(
        XA,
        r#"["symbol",0],["number","0"],["symbol",1],["sqrt",2],["mul",1,3],["add",0,4]"#,
        5,
    );
    assert!(nowhere(on(&root, (1.0, 2.0), &[-1.0])));
    assert!(is(on(&root, (1.0, 2.0), &[2.0]), 1.0, 2.0, Decoration::Com, true));
    // 1/(√2 − √2) has no value, and the enclosures of the two roots cannot show it: the part is every number,
    // with no claim, and so is x plus it. (Never the claim of a constant: that is for a part that has a value.)
    let unknown = tape(
        X,
        r#"["symbol",0],["number","2"],["sqrt",1],["sub",2,2],["number","1"],["div",4,3],["add",0,5]"#,
        6,
    );
    let got = on(&unknown, (1.0, 2.0), &[]);
    assert!(
        got.decoration() == Decoration::Trv && !got.is_differentiable(),
        "{got:?}"
    );
    assert!(got.interval().lo() == f64::NEG_INFINITY && got.interval().hi() == f64::INFINITY);
    // √2 − √2 itself has a value, a constant: the few doubles around 0, continuous and differentiable.
    let known = tape(
        X,
        r#"["symbol",0],["number","2"],["sqrt",1],["sub",2,2],["add",0,3]"#,
        4,
    );
    let got = on(&known, (1.0, 2.0), &[]);
    assert!(
        got.decoration() == Decoration::Com && got.is_differentiable(),
        "{got:?}"
    );
    assert!(got.interval().lo() < 1.0 && got.interval().hi() > 2.0 && got.interval().hi() < 2.000_000_1);
    // With a value for 1/a the same tapes have one: (x − x)·(1/a) is 0.
    let product = tape(
        XA,
        r#"["symbol",0],["sub",0,0],["number","1"],["symbol",1],["div",2,3],["mul",1,4]"#,
        5,
    );
    assert!(is(on(&product, (1.0, 2.0), &[4.0]), 0.0, 0.0, Decoration::Com, true));
    // 0·a is 0 for every value of a slider, and the loader says so: 0·a + x is x.
    let nothing = tape(
        XA,
        r#"["symbol",0],["number","0"],["symbol",1],["mul",1,2],["add",0,3]"#,
        4,
    );
    assert_eq!(nothing.code(), [Instruction::Symbol(0)]);
}

#[test]
fn a_value_squared_again_and_again_stays_within_the_limit() {
    // 3 squared 25 times, each square reading the one before twice: 3^(2^25) has 53 million bits. The loader and
    // the evaluator stop keeping it exactly at the limit, and the result is still an enclosure: beyond every
    // double.
    let squares = |number: &str| {
        let mut code = vec![r#"["symbol",0]"#.to_string(), format!(r#"["number","{number}"]"#)];
        for k in 0..25 {
            code.push(format!(r#"["mul",{},{}]"#, k + 1, k + 1));
        }
        code.push(r#"["add",0,26]"#.into());
        tape(X, &code.join(","), 27)
    };
    let huge = squares("3");
    assert!(
        huge.code().iter().all(|instruction| match instruction {
            Instruction::Number(number) => exact::length(number) <= 2 * MAX_EXACT_BITS,
            _ => true,
        }),
        "a number beyond twice the limit is held"
    );
    assert!(is(
        on(&huge, (0.0, 0.0), &[]),
        f64::MAX,
        f64::INFINITY,
        Decoration::Dac,
        true
    ));
    // 1.0000001 squared 25 times is 1.0000001^(2^25) = 28.65…: exact for the first ten squarings, enclosed after,
    // and the enclosure holds the true value.
    let modest = squares("1.0000001");
    let got = on(&modest, (0.0, 0.0), &[]);
    let truth = Exact::number_pown(&decimal("1.0000001"), 1 << 25);
    let Some((Ext::Fin(lo), Ext::Fin(hi))) = truth.range else {
        panic!("the referee has no bounds");
    };
    let (below, above) = (
        Rational::from_f64(got.interval().lo()).unwrap(),
        Rational::from_f64(got.interval().hi()).unwrap(),
    );
    assert!(below <= lo && hi <= above, "{got:?}");
    assert!(got.interval().hi() - got.interval().lo() < 1e-9 && got.decoration() == Decoration::Com);
    // With a slider as the base nothing is folded at loading; each call computes the parts once.
    let mut code = vec![r#"["symbol",0]"#.to_string(), r#"["symbol",1]"#.into()];
    for k in 0..25 {
        code.push(format!(r#"["mul",{},{}]"#, k + 1, k + 1));
    }
    code.push(r#"["add",0,26]"#.into());
    let by_slider = tape(XA, &code.join(","), 27);
    assert!(is(
        on(&by_slider, (0.0, 0.0), &[3.0]),
        f64::MAX,
        f64::INFINITY,
        Decoration::Dac,
        true
    ));
    assert!(is(on(&by_slider, (0.0, 0.0), &[1.0]), 1.0, 1.0, Decoration::Com, true));
    assert!(is(
        on(&by_slider, (0.0, 0.0), &[0.5]),
        0.0,
        f64::from_bits(1),
        Decoration::Com,
        true
    ));
}

/// One rule of propagation for the exact paths and the interval operations (K1 specification G4): nothing that
/// reads an enclosure that has become unbounded claims more than `dac`, also where the exact numbers behind it are
/// finite. The shortened tape then claims what the full tape claims.
#[test]
fn an_operation_on_an_overflowed_form_claims_no_more_than_the_form() {
    use rezanova_graph::base::shorten::shorten;
    let a = r#"{"name":"a","kind":"parameter"}"#;
    // min(a, e·a) with a the largest double: the form e·a is beyond every double, the minimum is a.
    let least = tape(a, r#"["symbol",0],["constant","e"],["mul",0,1],["min",0,2]"#, 3);
    let full = evaluate(&least, &[] as &[Double], &[f64::MAX]).unwrap();
    let Value::Scalar(got) = full.result(&least) else {
        panic!("a list");
    };
    assert!(is(*got, f64::MAX, f64::MAX, Decoration::Dac, true), "{got:?}");
    let short = shorten(&least, &full);
    assert!(short.code().len() < least.code().len());
    let again = evaluate(&short, &[] as &[Double], &[f64::MAX]).unwrap();
    assert_eq!(again.result(&short), full.result(&least));
    // min(x, 10^400): the number is beyond every double, so its enclosure is unbounded; the minimum is x, `dac`.
    let below = tape(X, r#"["symbol",0],["number","1e400"],["min",0,1]"#, 2);
    assert!(is(on(&below, (1.0, 2.0), &[]), 1.0, 2.0, Decoration::Dac, true));
    // floor(x + 10^400) is beyond every double too.
    let floor = tape(X, r#"["symbol",0],["number","1e400"],["add",0,1],["floor",2]"#, 3);
    let got = on(&floor, (1.0, 2.0), &[]);
    assert!(got.interval().hi() == f64::INFINITY && got.decoration() <= Decoration::Dac);
    // mod(x, 10^400) is x on [1, 2], with the same cap; sign(e·a) is 1, read from the overflowed form.
    let remainder = tape(X, r#"["symbol",0],["number","1e400"],["mod",0,1]"#, 2);
    assert!(is(on(&remainder, (1.0, 2.0), &[]), 1.0, 2.0, Decoration::Dac, true));
    let sign = tape(a, r#"["symbol",0],["constant","e"],["mul",0,1],["sign",2]"#, 3);
    let Value::Scalar(got) = evaluate(&sign, &[] as &[Double], &[f64::MAX])
        .unwrap()
        .result(&sign)
        .clone()
    else {
        panic!("a list");
    };
    assert!(is(got, 1.0, 1.0, Decoration::Dac, true), "{got:?}");
    // With finite enclosures the same operations claim `com`.
    assert!(is(
        *match evaluate(&least, &[] as &[Double], &[2.0]).unwrap().result(&least) {
            Value::Scalar(got) => got,
            Value::List(_) => panic!("a list"),
        },
        2.0,
        2.0,
        Decoration::Com,
        true
    ));
}

/// An operation that reads a form takes its claim from the form's own value, not from the form's base: `0·|x|` is
/// the constant 0, differentiable although `|x|` is not, and what reads it says so.
#[test]
fn the_claim_comes_from_the_form() {
    // max(0.5, 0·|x|) on [−1, 1] is 0.5: `com` and differentiable.
    let most = tape(
        X,
        r#"["symbol",0],["abs",0],["number","0"],["mul",1,2],["number","0.5"],["max",3,4]"#,
        5,
    );
    assert!(is(on(&most, (-1.0, 1.0), &[]), 0.5, 0.5, Decoration::Com, true));
    // 0.5 / (0·|x| + 0.25) is 2, and mod(0·|x| + 0.75, 0.5) is 0.25, likewise.
    let quotient = tape(
        X,
        r#"["symbol",0],["abs",0],["number","0"],["mul",1,2],["number","0.25"],["add",3,4],["number","0.5"],["div",6,5]"#,
        7,
    );
    assert!(is(on(&quotient, (-1.0, 1.0), &[]), 2.0, 2.0, Decoration::Com, true));
}

/// A decided minimum, maximum or absolute value whose kept side is a form or an exact number: the shortened tape
/// gives the full tape's enclosure to the last digit. (G8 kept that side behind a cap; since G9 the full tape reads a
/// decided value as what it is, and the two agree without one.)
#[test]
fn a_shortened_tape_reads_a_kept_form_as_the_full_tape_does() {
    use rezanova_graph::base::shorten::shorten;
    let same_on = |tape: &Tape, x: (f64, f64)| {
        let full = evaluate(tape, &[cell(x.0, x.1)], &[]).unwrap();
        let short = shorten(tape, &full);
        // The decided instruction is gone, and the tape is not longer.
        let decided = |instruction: &Instruction| {
            matches!(
                instruction,
                Instruction::Binary(Binary::Min | Binary::Max, ..) | Instruction::Unary(Unary::Abs, _)
            )
        };
        assert!(short.code().len() <= tape.code().len() && !short.code().iter().any(decided));
        let again = evaluate(&short, &[cell(x.0, x.1)], &[]).unwrap();
        assert_eq!(
            again.result(&short),
            full.result(tape),
            "{:?} to {:?}",
            tape.code(),
            short.code()
        );
        // And on a cell inside.
        let inside = cell(x.0 + (x.1 - x.0) / 4.0, x.1 - (x.1 - x.0) / 4.0);
        let (full, again) = (
            evaluate(tape, &[inside], &[]).unwrap(),
            evaluate(&short, &[inside], &[]).unwrap(),
        );
        assert_eq!(again.result(&short), full.result(tape));
    };
    // 1 / max(x, 0.001 − x) left of zero: the maximum is the form 0.001 − x.
    let by_a_maximum = tape(
        X,
        r#"["symbol",0],["number","0.001"],["sub",1,0],["max",0,2],["number","1"],["div",4,3]"#,
        5,
    );
    same_on(&by_a_maximum, (-8.515625, -0.515625));
    // 1 / |0.001 − x| there: the absolute value is the form.
    let by_an_absolute_value = tape(
        X,
        r#"["symbol",0],["number","0.001"],["sub",1,0],["abs",2],["number","1"],["div",4,3]"#,
        5,
    );
    same_on(&by_an_absolute_value, (-8.515625, -0.515625));
    // 0.3 / max(x, 0.1) left of 0.1: the maximum is the typed 0.1.
    let by_a_number = tape(
        X,
        r#"["symbol",0],["number","0.1"],["max",0,1],["number","0.3"],["div",3,2]"#,
        4,
    );
    same_on(&by_a_number, (-1.0, 0.0625));
}

/// The limit holds for every exact number: a typed one, one made at loading, one made in a call.
#[test]
fn a_number_longer_than_the_limit_is_its_enclosure() {
    // 10^19000 has 63 thousand bits and is exact: x + (10^19000 − 10^19000) is x.
    let short = tape(
        X,
        r#"["symbol",0],["number","1e19000"],["number","1e19000"],["sub",1,2],["add",0,3]"#,
        4,
    );
    assert_eq!(short.code(), [Instruction::Symbol(0)]);
    // 10^19999 has 66 thousand: it is the enclosure [largest double, +∞], and the difference of two of them is
    // every number.
    let long = tape(
        X,
        r#"["symbol",0],["number","1e19999"],["number","1e19999"],["sub",1,2],["add",0,3]"#,
        4,
    );
    let got = on(&long, (1.0, 2.0), &[]);
    assert!(got.interval().lo() == f64::NEG_INFINITY && got.interval().hi() == f64::INFINITY);
    // The same in a call, with a slider between: (10^19999 + a) − 10^19999 at a = 0.
    let with_a_slider = tape(
        XA,
        r#"["symbol",0],["number","1e19999"],["symbol",1],["add",1,2],["sub",3,1],["add",0,4]"#,
        5,
    );
    let got = on(&with_a_slider, (1.0, 2.0), &[0.0]);
    assert!(got.interval().lo() == f64::NEG_INFINITY && got.interval().hi() == f64::INFINITY);
    // A slider squared again and again: a^(2^k) − a^(2^k) + x is x while the power is exact (48 bits times 2^10),
    // and an enclosure around x from the squaring that passes the limit.
    let squared = |times: usize| {
        let mut code = vec![r#"["symbol",0]"#.to_string(), r#"["symbol",1]"#.into()];
        for k in 0..times {
            code.push(format!(r#"["mul",{},{}]"#, k + 1, k + 1));
        }
        code.push(format!(r#"["sub",{},{}]"#, times + 1, times + 1));
        code.push(format!(r#"["add",0,{}]"#, times + 2));
        tape(XA, &code.join(","), times + 3)
    };
    let a = 1.000_000_1;
    assert_eq!(exact::length(&Rational::from_f64(a).unwrap()), 53 + 53);
    // 106 bits doubled nine times is 54 thousand; ten times, 108 thousand.
    assert!(is(on(&squared(9), (1.0, 2.0), &[a]), 1.0, 2.0, Decoration::Com, true));
    let beyond = on(&squared(10), (1.0, 2.0), &[a]);
    assert!(beyond.interval().lo() < 1.0 && beyond.interval().hi() > 2.0);
    assert!(beyond.interval().hi() - beyond.interval().lo() < 1.0 + 1e-9);
}

/// The flag "differentiable" (K1 specification G4, written down in G8): the function restricted to the cell, in
/// the directions in which the cell has width, one-sided at its edge.
#[test]
fn the_flag_speaks_of_the_function_on_the_cell() {
    let absolute = tape(X, r#"["symbol",0],["abs",0]"#, 1);
    // |x| on [0, 1] is x there: differentiable on the cell, though not across its edge at 0.
    assert!(on(&absolute, (0.0, 1.0), &[]).is_differentiable());
    // On [−1, 1] the corner is inside.
    assert!(!on(&absolute, (-1.0, 1.0), &[]).is_differentiable());
    // floor(x) on [1, 1.5] is 1 there: continuous on the cell (dac, not com: it jumps at the edge) and
    // differentiable on it.
    let floor = tape(X, r#"["symbol",0],["floor",0]"#, 1);
    assert!(is(on(&floor, (1.0, 1.5), &[]), 1.0, 1.0, Decoration::Dac, true));
    assert!(is(on(&floor, (0.5, 1.5), &[]), 0.0, 1.0, Decoration::Def, false));
}
