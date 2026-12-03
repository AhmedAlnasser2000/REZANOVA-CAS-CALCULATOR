//! PORT1 G2 differential vectors: each line of `vectors/g2.tsv` holds a corpus integrand as the TypeScript lowering
//! produced it (flat post-order nodes, root, supplied restrictions) and the frozen TypeScript kernel's normalization
//! and rational candidate (written by `tools/integration-port/vectors-g2.ts`). Rust recomputes them, prints them in
//! the same canonical text, and must match byte for byte.

mod common;

use common::{ctx, parse, px, pxt, qx};
use rezanova_bigint::BigInt;
use rezanova_integration::decision::integrate_rational;
use rezanova_integration::execution::{Code, Ctx};
use rezanova_integration::normalize::{Node, NormalizationInput, QFraction, Supplied};
use rezanova_integration::primitive::FormalDomain;

const VECTORS: &str = include_str!("vectors/g2.tsv");

fn fraction(c: &mut Ctx, o: &FormalDomain, text: &str) -> QFraction {
    let (n, d) = text.split_once("]/[").expect("a fraction");
    let (n, d) = (
        qx(c, &o.x, &parse(&format!("{n}]"))),
        qx(c, &o.x, &parse(&format!("[{d}"))),
    );
    o.fractions.make(c, &n, &d).unwrap()
}

fn show(f: &QFraction) -> String {
    format!("{}/{}", px(f.numerator()), px(f.denominator()))
}

fn pair(s: &str) -> (usize, usize) {
    let (l, r) = s.split_once(',').unwrap();
    (l.parse().unwrap(), r.parse().unwrap())
}

fn input(c: &mut Ctx, o: &FormalDomain, nodes: &str, root: &str, supplied: &str) -> NormalizationInput {
    let nodes = nodes
        .split(';')
        .map(|token| {
            let (kind, rest) = token.split_once(':').unwrap();
            match kind {
                "q" => Node::Rational(fraction(c, o, rest)),
                "exp" => Node::Exponential(fraction(c, o, rest)),
                "add" => Node::Add(pair(rest).0, pair(rest).1),
                "sub" => Node::Subtract(pair(rest).0, pair(rest).1),
                "mul" => Node::Multiply(pair(rest).0, pair(rest).1),
                "div" => Node::Divide(pair(rest).0, pair(rest).1),
                "neg" => Node::Negate(rest.parse().unwrap()),
                "pow" => {
                    let (v, e) = rest.split_once(',').unwrap();
                    Node::Power(v.parse().unwrap(), BigInt::from_str_decimal(e).unwrap())
                }
                other => panic!("unknown node {other}"),
            }
        })
        .collect();
    let supplied = if supplied == "-" {
        Vec::new()
    } else {
        supplied
            .split(';')
            .map(|s| {
                let (root, provenance) = s.split_once(':').unwrap();
                Supplied {
                    root: root.parse().unwrap(),
                    provenance: provenance.into(),
                }
            })
            .collect()
    };
    NormalizationInput {
        nodes,
        root: root.parse().unwrap(),
        supplied,
    }
}

fn run(c: &mut Ctx, variable: &str, nodes: &str, root: &str, supplied: &str) -> Vec<String> {
    let o = FormalDomain::new(variable).unwrap();
    let input = input(c, &o, nodes, root, supplied);
    let (normalization, candidate) = match integrate_rational(c, &o, &input) {
        Ok(v) => v,
        Err(e) if e.code == Code::Unsupported => return vec!["unsupported".into()],
        Err(e) => return vec![format!("error:{}", e.code.name())],
    };
    let restrictions: Vec<String> = normalization
        .restrictions
        .iter()
        .map(|r| format!("{},{},{},{}", r.node, r.kind.name(), r.provenance, show(&r.value)))
        .collect();
    let restrictions = if restrictions.is_empty() {
        "-".into()
    } else {
        restrictions.join(";")
    };
    let terms: Vec<String> = candidate
        .terms
        .iter()
        .map(|t| [px(&t.modulus), px(&t.weight), pxt(&t.argument), px(&t.norm)].join(","))
        .collect();
    let terms = if terms.is_empty() { "-".into() } else { terms.join(";") };
    let k = &candidate.conditions;
    let mut conditions = vec![px(&k.input_denominator), px(&k.rational_denominator)];
    conditions.extend(k.log_norms.iter().map(px));
    vec![
        restrictions,
        show(&normalization.integrand),
        show(&candidate.rational_part),
        terms,
        conditions.join(";"),
    ]
}

#[test]
fn rust_matches_the_typescript_rational_decision_byte_for_byte() {
    let mut checked = 0;
    for (number, line) in VECTORS.lines().enumerate() {
        let f: Vec<&str> = line.split('\t').collect();
        let arrow = f.iter().position(|v| *v == "=>").expect("each vector has =>");
        assert_eq!(arrow, 5, "vector {} layout", number + 1);
        let got = run(&mut ctx(), f[1], f[2], f[3], f[4]);
        assert_eq!(got, f[arrow + 1..].to_vec(), "vector {} ({})", number + 1, f[0]);
        checked += 1;
    }
    assert!(checked >= 100, "only {checked} vectors");
}
