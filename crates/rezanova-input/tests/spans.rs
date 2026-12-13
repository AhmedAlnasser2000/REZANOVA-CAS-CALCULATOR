// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Source positions: every node's range, read on its own, gives that node's tree (positions are ignored by
//! equality), on the parity corpus and on generated rows. Script-only forms (a lone sign, a relation with no left
//! side) are checked as script contents instead.

mod common;

use common::parse_json;
use rezanova_input::tree::{Node, NodeKind};
use rezanova_input::{parse_math, sexp::sexp};

fn check(row: &str) -> usize {
    let Ok(tree) = parse_math(row) else { return 0 };
    let mut stack = vec![&tree];
    let mut checked = 0;
    while let Some(node) = stack.pop() {
        stack.extend(node.children());
        let (s, e) = (node.src.start, node.src.end);
        assert!(s <= e && e <= row.len(), "{row:?}: range {s}..{e} of {}", sexp(node));
        if matches!(node.kind, NodeKind::LoneOp(_) | NodeKind::Bound(..)) {
            // A script's own form: read it as the contents of a superscript.
            let wrapped = format!("x^{{{}}}", &row[s..e]);
            let again = parse_math(&wrapped).unwrap_or_else(|err| panic!("{row:?}: {wrapped:?}: {err:?}"));
            let NodeKind::Atom(a) = &again.kind else {
                panic!("{wrapped:?}")
            };
            assert_eq!(a.sup.as_deref(), Some(node), "{row:?}: script {:?}", &row[s..e]);
        } else {
            let again: Node = parse_math(&row[s..e]).unwrap_or_else(|err| {
                panic!(
                    "{row:?}: {:?} ({}) does not read alone: {err:?}",
                    &row[s..e],
                    sexp(node)
                )
            });
            assert_eq!(
                &again,
                node,
                "{row:?}: {:?} reads as {} alone",
                &row[s..e],
                sexp(&again)
            );
        }
        checked += 1;
    }
    checked
}

#[test]
fn every_range_reads_as_its_node_on_the_corpus() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/equation-parity/corpus.json");
    let json = parse_json(&std::fs::read_to_string(path).expect("corpus.json"));
    let mut nodes = 0;
    for case in json.get("cases").expect("cases").as_array() {
        nodes += check(case.get("latex").and_then(|l| l.as_str()).expect("latex"));
    }
    assert!(nodes > 13_000, "every corpus row that reads is checked ({nodes} nodes)");
}

#[test]
fn every_range_reads_as_its_node_on_hand_picked_rows() {
    for row in [
        r"x_1^2+\frac12-\sqrt[3]{y}\cdot\left|z\right|=-30^{\circ}15'",
        r"\htmlData{sym=bessel-j}{J_{\nu}}(x)+{}_2F_1+\mathbb{N}_{\ge 1}+0^{+}",
        r"\forall t\in[-\tau,0):y(t)=1\land\lnot P",
        r"\sum_{k=0}^{n}a_k b_k+\int x\,dx+(x+5)^{\circ}+n!^2",
        r"d=\left(150\htmlData{unc=std}{\pm}1\right)\htmlData{unit=km}{\mathrm{km}}",
        r"\{x\mid x>0\};\lvert a\rvert\,\|v\|",
        r"y'^2+@mass\,x+\text{if }x+\overline{z}+\binom{n}{k}+5\%",
    ] {
        assert!(check(row) > 0, "{row}");
    }
}
