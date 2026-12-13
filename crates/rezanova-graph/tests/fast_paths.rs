// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The fast paths (K1 specification G10) against the fractions they stand for.
//!
//! A fast path computes in whole numbers of a fixed size what the kernel otherwise computes with fractions of any
//! length, and must give the same bits. Here each is compared with the definition:
//!
//! - **An exact sum of products, rounded once** (`kernel::round::Scaled`, `Line`), on every value of small formats
//!   and on generated doubles, with a fraction's quotient by it: the expected bounds
//!   come from the exact rational, rounded by the tests' own search or by `Rational::to_f64`.
//! - **The tightest enclosures of a form's ends** that the binary64 intervals give at once, against the exact ends
//!   rounded once each way.
//! - **A short number rounded in a fixed size**, against its fraction rounded.
//!
//! The evaluator as a whole with and without the fast paths is compared in `tests/evaluator.rs`.

mod support;

use rezanova_bigint::BigInt;
use rezanova_graph::base::evaluate::prepare;
use rezanova_graph::base::exact::{self, End};
use rezanova_graph::base::interval::Of;
use rezanova_graph::base::tape::Tape;
use rezanova_graph::base::{Enclosure, Rational, Round};
use rezanova_graph::kernel::interval::{Decorated, Interval};
use rezanova_graph::kernel::round::{Bounds, Line, Scaled, Short, one};
use support::counted::{Counted, exact_ends_read};
use support::small::Small;
use support::{LARGE, Rng, SMALL, boxes};

fn short(neg: bool, num: u64, den: u64) -> Short {
    Short { neg, num, den }
}

fn fraction(value: Short) -> Rational {
    let numerator = BigInt::from(value.num);
    Rational::new(if value.neg { -numerator } else { numerator }, BigInt::from(value.den)).unwrap()
}

/// Short fractions of every kind a document has: whole numbers, halves, decimals, thirds, ones that are not in
/// lowest terms, and long ones.
fn fractions() -> Vec<Short> {
    let magnitudes = [
        (0, 1),
        (1, 1),
        (2, 1),
        (7, 1),
        (1, 2),
        (3, 8),
        (1, 10),
        (3, 10),
        (6, 20),
        (1, 3),
        (22, 7),
        (255, 256),
        (1_000_001, 1_000_000),
        (u64::MAX, 3),
        (5, u64::MAX),
    ];
    let signed = |neg: bool| magnitudes.iter().map(move |&(num, den)| short(neg, num, den));
    signed(false).chain(signed(true)).collect()
}

/// What was met, so that a test can say it reached every kind of result.
#[derive(Default, Debug)]
struct Seen {
    exact: u64,
    inexact: u64,
    zero: u64,
    not_finite: u64,
    did_not_fit: u64,
}

fn agree_small<const P: u32>(what: &str, got: Option<Scaled>, want: &Rational, seen: &mut Seen) {
    let Some(got) = got else {
        seen.did_not_fit += 1;
        return;
    };
    let Bounds { lo, hi } = got.bounds::<Small<P>>();
    let (below, above) = Small::<P>::bounds_of(want);
    assert!(
        lo.same(below) && hi.same(above),
        "{what} (P = {P}): got {lo:?} and {hi:?}, expected {below:?} and {above:?} around {want:?}"
    );
    if lo.same(hi) {
        seen.exact += 1;
    } else {
        seen.inexact += 1;
    }
    seen.zero += u64::from(lo.is_zero() || hi.is_zero());
    seen.not_finite += u64::from(!lo.is_finite() || !hi.is_finite());
}

/// Every value of a small format in the line `p·a + q`, for every pair of the fractions, alone and under a fraction.
fn lines_on_every_value<const P: u32>(with_quotients: bool) -> Seen {
    let fractions = fractions();
    let mut seen = Seen::default();
    for a in Small::<P>::all() {
        let value = a.exact();
        for &p in &fractions {
            for &q in &fractions {
                let want = &(&fraction(p) * &value) + &fraction(q);
                let line = Line::new(p, q);
                let at = line.and_then(|line| line.at(a));
                let what = format!("{p:?} · {a:?} + {q:?}");
                agree_small::<P>(&what, at, &want, &mut seen);
                // The same sum written as a sum of two products: one code for a line and for a form of several
                // variables.
                let summed = Scaled::sum(&[(p, a), (q, one::<Small<P>>())]);
                agree_small::<P>(&what, summed, &want, &mut seen);
                assert_eq!(
                    at.is_some(),
                    summed.is_some(),
                    "{what}: one way fits and the other does not"
                );
                if !with_quotients {
                    continue;
                }
                for &c in &fractions[1..6] {
                    let c_exact = fraction(c);
                    if let Some(quotient) = c_exact.checked_div(&want) {
                        let under = at.and_then(|form| form.under(c));
                        agree_small::<P>(&format!("{c:?} / ({what})"), under, &quotient, &mut seen);
                    } else {
                        assert!(at.is_none_or(|form| form.under(c).is_none()));
                    }
                }
            }
        }
    }
    seen
}

fn all_kinds(seen: &Seen) -> bool {
    seen.exact > 0 && seen.inexact > 0 && seen.zero > 0 && seen.not_finite > 0 && seen.did_not_fit > 0
}

#[test]
fn a_line_at_every_value_with_4_bits() {
    let seen = lines_on_every_value::<4>(false);
    assert!(all_kinds(&seen), "{seen:?}");
    // The numbers of a document fit the fixed size: what does not fit are the long fractions of this list.
    assert!(seen.did_not_fit * 3 < seen.exact + seen.inexact, "{seen:?}");
    std::println!("{seen:?}");
}

#[test]
#[ignore = "large: run optimized by npm run test:rust-core"]
fn a_line_and_a_fraction_over_it_at_every_value_with_4_5_and_6_bits() {
    for seen in [
        lines_on_every_value::<4>(true),
        lines_on_every_value::<5>(true),
        lines_on_every_value::<6>(true),
    ] {
        assert!(all_kinds(&seen), "{seen:?}");
        std::println!("{seen:?}");
    }
}

/// Sums of three products on pairs of values of a small format: the form of two variables that K3 will ask for.
#[test]
fn a_sum_of_three_products_on_pairs_of_values() {
    let fractions = fractions();
    let values: Vec<Small<5>> = Small::all().collect();
    let mut rng = Rng::new(0x6710_0001);
    let mut seen = Seen::default();
    for _ in 0..SMALL * 20 {
        let pick = |rng: &mut Rng| fractions[rng.below(fractions.len() as u64) as usize];
        let (r, s, t) = (pick(&mut rng), pick(&mut rng), pick(&mut rng));
        let (a, b) = (
            values[rng.below(values.len() as u64) as usize],
            values[rng.below(values.len() as u64) as usize],
        );
        let want = &(&(&fraction(r) * &a.exact()) + &(&fraction(s) * &b.exact())) + &fraction(t);
        let got = Scaled::sum(&[(r, a), (s, b), (t, one::<Small<5>>())]);
        agree_small::<5>(&format!("{r:?} · {a:?} + {s:?} · {b:?} + {t:?}"), got, &want, &mut seen);
    }
    assert!(seen.exact > 0 && seen.inexact > 0 && seen.did_not_fit > 0, "{seen:?}");
    // More than four products are not held, and no products give nothing.
    let five = [(short(false, 1, 1), one::<Small<5>>()); 5];
    assert!(Scaled::sum(&five).is_none() && Scaled::sum::<Small<5>>(&[]).is_none());
}

/// A short fraction from several families: the numbers of a document, and any 64 bits.
fn a_short(rng: &mut Rng) -> Short {
    let (num, den) = match rng.below(6) {
        0 => (rng.below(20), 1),
        1 => (rng.below(1000), [1, 2, 4, 5, 8, 10, 100, 1000][rng.below(8) as usize]),
        2 => (rng.below(1 << 20), 1 + rng.below(1 << 20)),
        3 => (rng.u64() >> rng.below(64), 1 << rng.below(64)),
        4 => (rng.u64() >> rng.below(64), (rng.u64() >> rng.below(64)).max(1)),
        _ => (rng.u64(), rng.u64().max(1)),
    };
    short(rng.flip(), num, den)
}

/// A double as a bound of an enclosure: the largest double not above the number and the smallest not below it, a
/// zero bound being `+0`.
fn rounded(value: &Rational) -> (u64, u64) {
    let bits = |x: f64| (x + 0.0).to_bits();
    (bits(value.to_f64(Round::Down)), bits(value.to_f64(Round::Up)))
}

fn agree_double(what: &str, got: Option<Scaled>, want: &Rational, seen: &mut Seen) {
    let Some(got) = got else {
        seen.did_not_fit += 1;
        return;
    };
    let Bounds { lo, hi } = got.bounds::<f64>();
    assert_eq!(
        (lo.to_bits(), hi.to_bits()),
        rounded(want),
        "{what}: got {lo:e} and {hi:e} around {want:?}"
    );
    if lo == hi {
        seen.exact += 1;
    } else {
        seen.inexact += 1;
    }
    seen.zero += u64::from(lo == 0.0 || hi == 0.0);
    seen.not_finite += u64::from(!lo.is_finite() || !hi.is_finite());
}

fn lines_on_doubles(seed: u64, count: usize) {
    let mut rng = Rng::new(seed);
    let mut seen = Seen::default();
    for _ in 0..count {
        let (p, q, c) = (a_short(&mut rng), a_short(&mut rng), a_short(&mut rng));
        let a = match rng.below(3) {
            0 => rng.double(),
            _ => boxes::finite(&mut rng),
        };
        let want = &(&fraction(p) * &Rational::from_f64(a).unwrap()) + &fraction(q);
        let at = Line::new(p, q).and_then(|line| line.at(a));
        let what = format!("{p:?} · {a:e} + {q:?}");
        agree_double(&what, at, &want, &mut seen);
        agree_double(&what, Scaled::sum(&[(p, a), (q, 1.0)]), &want, &mut seen);
        if let Some(quotient) = fraction(c).checked_div(&want) {
            agree_double(
                &format!("{c:?} / ({what})"),
                at.and_then(|form| form.under(c)),
                &quotient,
                &mut seen,
            );
        }
        // A short number by itself.
        let number = Decorated::<f64>::number(&fraction(p)).interval();
        assert_eq!(
            (number.lo().to_bits(), number.hi().to_bits()),
            rounded(&fraction(p)),
            "the number {p:?}"
        );
    }
    assert!(all_kinds(&seen), "{seen:?}");
    std::println!("{count} lines on doubles: {seen:?}");
}

#[test]
fn a_line_at_generated_doubles() {
    lines_on_doubles(0x6710_0002, SMALL * 4);
}

#[test]
#[ignore = "large: run optimized by npm run test:rust-core"]
fn a_line_at_generated_doubles_large() {
    lines_on_doubles(0x6710_0003, LARGE * 4);
}

/// A number as a document most often has them: a small whole number, or a decimal of up to three places.
fn of_a_document(rng: &mut Rng) -> Rational {
    let (num, den) = match rng.below(2) {
        0 => (rng.below(20), 1),
        _ => (rng.below(1000), [1, 2, 4, 5, 8, 10, 100, 1000][rng.below(8) as usize]),
    };
    fraction(short(rng.flip(), num, den))
}

fn rational(rng: &mut Rng) -> Rational {
    match rng.below(8) {
        // Now and then a fraction of any length: it does not fit, and the exact ends must answer.
        0 => rng.rational(),
        _ => fraction(a_short(rng)),
    }
}

/// The tightest enclosures of a form's ends, as the binary64 intervals give them at once, against the exact ends
/// rounded once each way.
fn tight_ends_on_cells(seed: u64, count: usize) {
    let mut rng = Rng::new(seed);
    let (mut answered, mut left) = (0u64, 0u64);
    for _ in 0..count {
        // Half of the cases are a view's cell with a document's usual numbers, which must be answered at once (but
        // for a division by zero); the others are anything.
        let usual = rng.flip();
        let x = Decorated::new(if usual || rng.below(4) != 0 {
            boxes::cell(&mut rng)
        } else {
            boxes::interval(&mut rng)
        });
        let number = |rng: &mut Rng| if usual { of_a_document(rng) } else { rational(rng) };
        let (p, q, c) = (number(&mut rng), number(&mut rng), number(&mut rng));
        let ends = exact::form_ends(&x, &p, &q);
        for of in [Of::Itself, Of::Under(&c)] {
            let at = |end: &Rational| match of {
                Of::Itself => Some(end.clone()),
                Of::Under(c) => c.checked_div(end),
            };
            let Some((first, second)) = x.tight_ends(&p, &q, of) else {
                left += 1;
                if usual && let Some((End::Number(lo), End::Number(hi))) = &ends {
                    assert!(
                        at(lo).is_none() || at(hi).is_none(),
                        "{of:?} at the ends of {p:?}·x + {q:?} over {x:?} is not answered at once"
                    );
                }
                continue;
            };
            answered += 1;
            let Some((End::Number(lo), End::Number(hi))) = &ends else {
                panic!("ends given at once for {x:?} in {p:?}·x + {q:?}, which has none or an unbounded one");
            };
            for (got, end) in [(first, lo), (second, hi)] {
                let got = got.interval();
                assert_eq!(
                    (got.lo().to_bits(), got.hi().to_bits()),
                    rounded(&at(end).expect("answered, so nothing is divided by zero")),
                    "{of:?} at an end of {p:?}·x + {q:?} over {x:?}"
                );
            }
        }
    }
    assert!(answered > left && left > 0, "{answered} answered, {left} left");
    std::println!("{count} cells: {answered} ends answered at once, {left} left to the exact ends.");
}

#[test]
fn the_ends_given_at_once_are_the_exact_ends_rounded() {
    tight_ends_on_cells(0x6710_0004, SMALL * 4);
}

#[test]
#[ignore = "large: run optimized by npm run test:rust-core"]
fn the_ends_given_at_once_are_the_exact_ends_rounded_large() {
    tight_ends_on_cells(0x6710_0005, LARGE * 4);
}

/// Named cases at the edges of the fixed size and of the format.
#[test]
fn named_lines() {
    let double = |p: Short, a: f64, q: Short| {
        Line::new(p, q)
            .and_then(|line| line.at(a))
            .map(|form| form.bounds::<f64>())
    };
    let whole = |n: u64| short(false, n, 1);
    // 0.1·7 + 0.3 is 1, though no double is 0.1 or 0.3.
    let one_exactly = double(short(false, 1, 10), 7.0, short(false, 3, 10)).unwrap();
    assert_eq!((one_exactly.lo, one_exactly.hi), (1.0, 1.0));
    // A sum that cancels to zero is +0 on both sides.
    let nothing = double(short(true, 1, 3), 3.0, whole(1)).unwrap();
    assert_eq!((nothing.lo.to_bits(), nothing.hi.to_bits()), (0, 0));
    // Next to the largest double, and beyond it.
    let top = double(whole(1), f64::MAX, whole(0)).unwrap();
    assert_eq!((top.lo, top.hi), (f64::MAX, f64::MAX));
    let beyond = double(whole(2), f64::MAX, whole(0)).unwrap();
    assert_eq!((beyond.lo, beyond.hi), (f64::MAX, f64::INFINITY));
    let below = double(short(true, 2, 1), f64::MAX, whole(0)).unwrap();
    assert_eq!((below.lo, below.hi), (f64::NEG_INFINITY, f64::MIN));
    // Under the smallest subnormal.
    let tiny = double(short(false, 1, 3), f64::from_bits(1), whole(0)).unwrap();
    assert_eq!((tiny.lo.to_bits(), tiny.hi.to_bits()), (0, 1));
    let tiny_negative = double(short(true, 1, 3), f64::from_bits(1), whole(0)).unwrap();
    assert_eq!((tiny_negative.lo, tiny_negative.hi.to_bits()), (-f64::from_bits(1), 0));
    // An addend far below the product's last place does not fit the fixed size; neither does an infinite value,
    // nor two denominators without a common multiple of 64 bits.
    assert!(double(whole(1), 1e300, whole(1)).is_none());
    assert!(double(whole(1), f64::INFINITY, whole(1)).is_none());
    assert!(Line::new(short(false, 1, u64::MAX), short(false, 1, u64::MAX - 1)).is_none());
    // A product of more than 128 bits does not fit: a numerator of 84 bits over the common denominator, times the
    // 53 bits of 0.1.
    assert!(double(short(false, (1 << 63) + 1, 3), 0.1, short(false, 1, 1 << 20)).is_none());
    // The same where the bits that do not fit would leave a number that looks short: 2^125 · 9.
    assert!(double(short(false, 1 << 63, 3), 9.0, short(false, 1, 1 << 62)).is_none());
    // Without an addend the product fits at every magnitude.
    let far = double(short(false, 1, 7), 1e300, whole(0)).unwrap();
    let seventh = &Rational::from_f64(1e300).unwrap() * &fraction(short(false, 1, 7));
    assert_eq!((far.lo.to_bits(), far.hi.to_bits()), rounded(&seventh));
    assert!(far.lo < far.hi);
    // The intervals: a form over an empty or an unbounded cell is not answered at once.
    let (p, q) = (Rational::from(2), Rational::from(1));
    let empty = Decorated::<f64>::new(Interval::empty());
    let unbounded = Decorated::new(Interval::new(0.0, f64::INFINITY).unwrap());
    assert!(empty.tight_ends(&p, &q, Of::Itself).is_none());
    assert!(unbounded.tight_ends(&p, &q, Of::Itself).is_none());
    // A falling form has its lower end at the upper end of the cell.
    let cell = Decorated::new(Interval::new(1.0, 2.0).unwrap());
    let (lo, hi) = cell.tight_ends(&Rational::from(-2), &q, Of::Itself).unwrap();
    assert_eq!((lo.interval().lo(), hi.interval().hi()), (-3.0, -1.0));
    // A division by zero is not answered at once.
    assert!(
        cell.tight_ends(&Rational::from(1), &Rational::from(-1), Of::Under(&p))
            .is_none()
    );
}

/// The usual formulas of a graph on the cells of a view are answered without fractions: the lines, the steps, the
/// remainders, the quotients and the comparisons below read no exact end at all, on a view with round edges and on
/// one whose edges are not round. No result shows a fast path that has stopped answering; this count does.
#[test]
fn the_usual_cases_are_answered_without_fractions() {
    const X: &str = r#"{"name":"x","kind":"box"}"#;
    let formulas = [
        (
            "0.5·x + 2",
            r#"["symbol",0],["number","0.5"],["mul",0,1],["number","2"],["add",2,3]"#,
            4,
        ),
        (
            "0.1·x + 0.3",
            r#"["symbol",0],["number","0.1"],["mul",0,1],["number","0.3"],["add",2,3]"#,
            4,
        ),
        ("2 − x", r#"["symbol",0],["neg",0],["number","2"],["add",1,2]"#, 3),
        (
            "|2·x − 1|",
            r#"["symbol",0],["number","2"],["mul",0,1],["number","1"],["sub",2,3],["abs",4]"#,
            5,
        ),
        (
            "floor(0.1·x + 0.3)",
            r#"["symbol",0],["number","0.1"],["mul",0,1],["number","0.3"],["add",2,3],["floor",4]"#,
            5,
        ),
        ("round(x)", r#"["symbol",0],["round",0]"#, 1),
        (
            "sign(x − 0.5)",
            r#"["symbol",0],["number","0.5"],["sub",0,1],["sign",2]"#,
            3,
        ),
        ("mod(x, 0.1)", r#"["symbol",0],["number","0.1"],["mod",0,1]"#, 2),
        ("mod(x, −0.1)", r#"["symbol",0],["number","-0.1"],["mod",0,1]"#, 2),
        (
            "mod(3·x + 1, 0.25)",
            r#"["symbol",0],["number","3"],["mul",0,1],["number","1"],["add",2,3],["number","0.25"],["mod",4,5]"#,
            6,
        ),
        ("min(x, 0.3)", r#"["symbol",0],["number","0.3"],["min",0,1]"#, 2),
        (
            "max(0.1·x, 0.3)",
            r#"["symbol",0],["number","0.1"],["mul",0,1],["number","0.3"],["max",2,3]"#,
            4,
        ),
        (
            "1 / (x − 0.3)",
            r#"["symbol",0],["number","0.3"],["sub",0,1],["number","1"],["div",3,2]"#,
            4,
        ),
        (
            "x³ − 3·x",
            r#"["symbol",0],["pown",0,3],["number","-3"],["mul",2,0],["add",1,3]"#,
            4,
        ),
    ];
    // 256 cells of a view from −8 to 8, and 256 of a view from −7.3 to 12.9.
    let strip = |lo: f64, hi: f64| {
        (0..256).map(move |k| {
            let at = |k: i32| lo + (hi - lo) * f64::from(k) / 256.0;
            Counted(Decorated::new(Interval::new(at(k), at(k + 1)).unwrap()))
        })
    };
    for (name, code, result) in formulas {
        let text = format!(
            r#"{{"contract":"rezanova-graph/tape","version":1,"symbols":[{X}],"code":[{code}],"result":{result}}}"#
        );
        let tape = Tape::load(&text).unwrap();
        let prepared = prepare::<Counted>(&tape, &[]).unwrap();
        exact_ends_read();
        for cell in strip(-8.0, 8.0).chain(strip(-7.3, 12.9)) {
            prepared.evaluate(&[cell]).unwrap();
        }
        assert_eq!(exact_ends_read(), 0, "{name} read exact ends on the cells of a view");
    }
}
