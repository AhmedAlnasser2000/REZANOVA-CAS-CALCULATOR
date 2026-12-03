//! PORT1 G1 differential vectors: each line of `vectors/g1.tsv` holds inputs and the frozen TypeScript kernel's
//! results (written by `tools/integration-port/vectors.ts`). Rust recomputes them, prints them in the same
//! canonical text, and must match byte for byte.

use rezanova_bigint::BigInt;
use rezanova_integration::execution::{Ctx, Limits};
use rezanova_integration::factor::factor_rational;
use rezanova_integration::field::RationalField;
use rezanova_integration::poly::{Poly, PolyRing, extended_gcd, pseudo_divide};
use rezanova_integration::quotient::Quotient;
use rezanova_integration::rational::Rational;
use rezanova_integration::rational_function::FractionField;
use rezanova_integration::square_free::square_free;
use rezanova_integration::subresultant::{IndexKind, Subresultants, subresultants};

const VECTORS: &str = include_str!("vectors/g1.tsv");

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: u64::MAX / 4,
        allocation: u64::MAX / 4,
    })
}

/// A parsed value: an atom or a bracketed list.
enum Node {
    Atom(String),
    List(Vec<Node>),
}

fn parse(text: &str) -> Node {
    fn go(tokens: &[String], at: &mut usize) -> Node {
        let token = &tokens[*at];
        *at += 1;
        if token != "[" {
            return Node::Atom(token.clone());
        }
        let mut items = Vec::new();
        while tokens[*at] != "]" {
            items.push(go(tokens, at));
        }
        *at += 1;
        Node::List(items)
    }
    let spaced = text.replace('[', " [ ").replace(']', " ] ");
    let tokens: Vec<String> = spaced.split_whitespace().map(String::from).collect();
    go(&tokens, &mut 0)
}

fn rational(c: &mut Ctx, node: &Node) -> Rational {
    let Node::Atom(s) = node else {
        panic!("expected a rational")
    };
    let (n, d) = s.split_once('/').unwrap_or((s, "1"));
    let (n, d) = (
        BigInt::from_str_decimal(n).unwrap(),
        BigInt::from_str_decimal(d).unwrap(),
    );
    Rational::new(c, &n, &d).unwrap()
}

fn qx(c: &mut Ctx, r: &PolyRing<RationalField>, node: &Node) -> Poly<Rational> {
    let Node::List(items) = node else {
        panic!("expected a polynomial")
    };
    let cs = items.iter().map(|n| rational(c, n)).collect();
    r.make(c, cs).unwrap()
}

type QT = PolyRing<PolyRing<RationalField>>;

fn qtx(c: &mut Ctx, r: &QT, node: &Node) -> Poly<Poly<Rational>> {
    let Node::List(items) = node else {
        panic!("expected a polynomial over Q[t]")
    };
    let cs = items.iter().map(|n| qx(c, &r.base, n)).collect();
    r.make(c, cs).unwrap()
}

fn q(v: &Rational) -> String {
    if v.is_integer() {
        v.numerator().to_string_decimal()
    } else {
        format!(
            "{}/{}",
            v.numerator().to_string_decimal(),
            v.denominator().to_string_decimal()
        )
    }
}

fn px(p: &Poly<Rational>) -> String {
    format!("[{}]", p.coefficients().iter().map(q).collect::<Vec<_>>().join(" "))
}

fn pxt(p: &Poly<Poly<Rational>>) -> String {
    format!("[{}]", p.coefficients().iter().map(px).collect::<Vec<_>>().join(" "))
}

fn certificate<E>(
    s: &Subresultants<E>,
    item: impl Fn(&Poly<E>) -> String,
    scalar: impl Fn(&E) -> String,
) -> Vec<String> {
    let steps: Vec<String> = s
        .steps
        .iter()
        .map(|k| {
            let principal = k.negative_principal.as_ref().map_or(String::from("-"), &scalar);
            [
                k.pseudo.exponent.to_string(),
                scalar(&k.pseudo.multiplier),
                item(&k.pseudo.quotient),
                item(&k.pseudo.remainder),
                scalar(&k.divisor),
                item(&k.next),
                principal,
            ]
            .join(",")
        })
        .collect();
    let indexed: Vec<String> = s
        .indexed
        .iter()
        .map(|k| {
            let kind = if k.kind == IndexKind::Ordinary { "o" } else { "h" };
            [
                k.index.to_string(),
                kind.into(),
                k.degree.to_string(),
                scalar(&k.principal),
                item(&k.polynomial),
            ]
            .join(",")
        })
        .collect();
    let or_dash = |v: Vec<String>| if v.is_empty() { String::from("-") } else { v.join(";") };
    vec![
        format!("{},{}", s.input_degrees.0, s.input_degrees.1),
        String::from(if s.swapped { "swapped" } else { "kept" }),
        scalar(&s.resultant),
        or_dash(steps),
        or_dash(indexed),
    ]
}

fn run(c: &mut Ctx, op: &str, inputs: &[Node]) -> Vec<String> {
    let x = PolyRing::new(RationalField, "x").unwrap();
    match op {
        "pdiv" => {
            let (a, b) = (qx(c, &x, &inputs[0]), qx(c, &x, &inputs[1]));
            let d = pseudo_divide(c, &x, &a, &b).unwrap();
            vec![
                d.exponent.to_string(),
                q(&d.multiplier),
                px(&d.quotient),
                px(&d.remainder),
            ]
        }
        "exgcd" => {
            let (a, b) = (qx(c, &x, &inputs[0]), qx(c, &x, &inputs[1]));
            let g = extended_gcd(c, &x, &a, &b).unwrap();
            vec![px(&g.gcd), px(&g.s), px(&g.t)]
        }
        "subres" => {
            let (a, b) = (qx(c, &x, &inputs[0]), qx(c, &x, &inputs[1]));
            certificate(&subresultants(c, &x, &a, &b).unwrap(), px, q)
        }
        "fraction" => {
            let (a, b) = (qx(c, &x, &inputs[0]), qx(c, &x, &inputs[1]));
            let f = FractionField::new(x.clone()).make(c, &a, &b).unwrap();
            vec![px(f.numerator()), px(f.denominator())]
        }
        "squarefree" => {
            let p = qx(c, &x, &inputs[0]);
            let s = square_free(c, &x, &p).unwrap();
            let parts: Vec<String> = s
                .factors
                .iter()
                .map(|f| format!("{}^{}", px(&f.factor), f.multiplicity))
                .collect();
            vec![
                q(&s.scalar),
                if parts.is_empty() {
                    String::from("-")
                } else {
                    parts.join(" ")
                },
            ]
        }
        "factor" => {
            let p = qx(c, &x, &inputs[0]);
            let f = factor_rational(c, &x, &p).unwrap().unwrap();
            let mut parts: Vec<String> = f.factors.iter().map(|(g, m)| format!("{}^{}", px(g), m)).collect();
            parts.sort();
            vec![q(&f.unit), parts.join(" ")]
        }
        "trace" => {
            let (m, v) = (qx(c, &x, &inputs[0]), qx(c, &x, &inputs[1]));
            let k = Quotient::new(c, x, m).unwrap();
            vec![q(&k.trace(c, &v).unwrap())]
        }
        "subres-t" => {
            let xt: QT = PolyRing::new(PolyRing::new(RationalField, "t").unwrap(), "x").unwrap();
            let (a, b) = (qtx(c, &xt, &inputs[0]), qtx(c, &xt, &inputs[1]));
            certificate(&subresultants(c, &xt, &a, &b).unwrap(), pxt, px)
        }
        other => panic!("unknown vector operation {other}"),
    }
}

#[test]
fn rust_matches_the_typescript_kernel_byte_for_byte() {
    let mut checked = 0;
    for (number, line) in VECTORS.lines().enumerate() {
        let fields: Vec<&str> = line.split('\t').collect();
        let arrow = fields.iter().position(|f| *f == "=>").expect("each vector has =>");
        let inputs: Vec<Node> = fields[1..arrow].iter().map(|f| parse(f)).collect();
        let expected: Vec<&str> = fields[arrow + 1..].to_vec();
        let got = run(&mut ctx(), fields[0], &inputs);
        assert_eq!(got, expected, "vector {} ({})", number + 1, fields[0]);
        checked += 1;
    }
    assert!(checked >= 250, "only {checked} vectors");
}
