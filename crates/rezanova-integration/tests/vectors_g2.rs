//! PORT1 G2 differential vectors: each line of `vectors/g2.tsv` holds a corpus integrand as the TypeScript lowering
//! produced it (flat post-order nodes, root, supplied restrictions) and the frozen TypeScript kernel's normalization
//! and rational candidate (written by `tools/integration-port/vectors-g2.ts`). Rust recomputes them, prints them in
//! the same canonical text, and must match byte for byte.

mod common;

use common::{ctx, input, px, pxt, show};
use rezanova_integration::decision::integrate_rational;
use rezanova_integration::execution::{Code, Ctx};
use rezanova_integration::primitive::FormalDomain;

const VECTORS: &str = include_str!("vectors/g2.tsv");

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
