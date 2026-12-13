// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3's leaf modules against their record: each case's result (MathJSON) and the store's node count
//! afterwards, which pins the order nodes are created in. The expected lines were printed by the TypeScript modules
//! (`generators/`, `constraints/`, `composition/`, `periodic/`) on the same calls; the log-linear and Lambert integer
//! cases are TypeScript's own (`generators/substrate.test.ts`).

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;
use rezanova_contract::json::parse;

use crate::core::algebra::rational::rational;
use crate::core::composition::injective::cancel_injective;
use crate::core::composition::limits::{End, Lim, limit};
use crate::core::constraints::elimination::{Eliminated, eliminate_radicals};
use crate::core::constraints::normal_form::RadicalDomain;
use crate::core::constraints::radical_chain::radical_chain_zeros;
use crate::core::constraints::radicals::{as_radical, invert_radical, same_base_substitution};
use crate::core::execution::Ctx;
use crate::core::generators::constants::{coprime_base, is_zero, parse_log_linear, ratio, single_log_term};
use crate::core::generators::lambert::{lambert_integer_solutions, lambert_roots, solve_lambert_form};
use crate::core::generators::lattice::{
    bivariate_terms, exponential_lattice, factor_log_argument, rational_ratio, scan_kernels,
};
use crate::core::generators::normal_form::{LogDomain, RealPowerNormalForm};
use crate::core::generators::samples::{sample_between, simplest_between};
use crate::core::insertion::InsertionMap;
use crate::core::periodic::complex_rules::{ComplexKernelNormalForm, ComplexLogDomain};
use crate::core::periodic::normal_form::TrigDomain;
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::mathjson::{read_expression, write_expression};
use crate::core::representation::relation::{Domain, Op, ProblemInput, Relation, condition_key, relation_problem};
use crate::core::representation::transform::TransformRule;

const EXPECTED: &str = r#"
elim/nested	[["RootOf",["List",16,-9,1],0]]	17
elim/s2	[["Rational",16,9]]	13
elim/cube	[1]	11
elim/dependent	refused:EQUATION-CONSTRAINTS1:dependent radicals (the elimination norm vanishes identically)	12
elim/algebraic	[2]	9
elim/pi	refused:EQUATION-CERTIFIED-NUMERICS1:radical elimination with the transcendental constant pi	5
chain/deep	[["RootOf",["List",-1,6,-5,1],0]]	29
chain/s1	[["RootOf",["List",3,-5,1],1]]	16
chain/none	none	8
radicals/invert	["Add",1,"x"]=["Rational",1,8];["Add",1,"x"]=["Rational",-1,8]	14
radicals/same-base	["Add",["Multiply",["Rational",1,2],["Add",-1,["Power","τ",6]]],["Power","τ",2],["Power","τ",3]]|6|["Add",1,["Multiply",2,"x"]]	21
inj/atan	[["Add",-1,"x"]]	13
inj/exp	[["Add",["Multiply",-1,"x"],["Multiply",-1,["Ln",["Rational",3,2]]]]]	19
inj/exp-none	[]	13
inj/pow-even	none	16
inj/pow-odd	none	16
inj/scaled	[["Add",["Multiply",-1,["Add",-2,["Power","x",2]]],"x"]]	16
inj/poly	none	10
lim/atan	["Add",1,["Multiply",["Rational",1,2],"Pi"]]	9
lim/log0	inf:-1	4
lim/pole	inf:1	8
lim/odd-pole	inf:-1	7
lim/cancel	none	7
lim/exp	0	6
lim/cube	inf:-1	4
lim/value	["Add",4,["Exp",2]]	9
samples/simplest	3/2 377/120 -2/1	0
samples/between	["Rational",3,2] 2 3 0	10
lambert/w1	[["LambertW",1]]	4
lambert/square	[["Add",-1,["LambertW",["Multiply",2,["Exp",1]]]]]	13
lambert/odd	[]	11
lambert/neg	[]	3
lroots/log	[["Multiply",-1,["Ln",2]],["Multiply",-2,["Ln",2]]]	13
lroots/minus-e	[-1]	3
lroots/below	[]	2
lroots/between	[["LambertW",["Rational",-1,4]],["LambertW",["Rational",-1,4],-1]]	5
lroots/positive	[["Ln",3]]	6
lattice/exp	"x"|0|["Exp",["Multiply",2,"x"]]:2:1;["Exp",["Add",1,"x"]]:1:["Exp",1]|false	15
lattice/independent	refused:EQUATION-CERTIFIED-NUMERICS1:independent exponential generators	17
lattice/bivariate	0,0:-1;0,-1:3;1,2:2;2,1:2;3,0:1;2,0:1	15
lattice/factor-log	1/2|-1,1^1;1,1^1;0,1^-1|-1,1;1,1;0,1	10
lattice/ratio	9/1	9
rule/log-domain	EQUIVALENT_UNDER_CONDITIONS|missing-kernel-domain-conditions:2>0|+positive|e91ddfb87ce9e5de729011cfeeef01e320ecfdd3adaa832414af3ae6fb359c56;nonnegative|d46da9ce74018f19d7f4208b040644217add6ab715401e27426c20410b1ab747|-|ae41ddd08722b3457e489d8c81696cae476664cafdece099af1a33b7520a661d|eq:0:["Add",["Power","x","x"],["Ln","x"],["LambertW",["Add",-1,"x"]]]|true	11
rule/real-power	EQUIVALENT|non-normal-real-powers:4>0|+|-|38fa1cac9ec30463470736a3eb94a0832d6e50924ec103f4d8df6647344448ec|eq:0:["Add",-3,["Power","x",4],["Abs","x"],["Exp",["Multiply",["Ln",2],"x"]],"x"]|true	20
rule/real-power-none	null	4
rule/radical-domain	EQUIVALENT_UNDER_CONDITIONS|missing-radical-domain-conditions:2>0|+nonnegative|e91ddfb87ce9e5de729011cfeeef01e320ecfdd3adaa832414af3ae6fb359c56;nonzero|e91ddfb87ce9e5de729011cfeeef01e320ecfdd3adaa832414af3ae6fb359c56|-|38e026a3ad0ba938c6c910af3e54d9d440bd11e47b1db440596724e324393783|eq:0:["Add",-1,["Power","x",["Rational",1,2]],["Power","x",["Rational",-1,3]]]|true	9
rule/trig-domain	EQUIVALENT_UNDER_CONDITIONS|missing-trig-domain-conditions:3>0|+nonnegative|0f54c51ed2f2bf324f5167551f5151b65b8ef16bfddea1a8142ab72eccfb597a;nonnegative|9a723034bbbbb75ff2f69c936dcd552106b97c98aa47675b4c8a868e34e91dcb;nonzero|609a5320b637df69bcc7bee44480a8594922ba5d0bed8aba571c93f6685c8552|-|1e1ef34bfa43465b160d9ae03fb41ddf06540f35e503e85784f9ee1474336cb1|eq:0:["Add",["Arcsin","x"],["Tan","x"]]|true	11
rule/complex-kernel	EQUIVALENT|non-normal-complex-kernels:3>0|+|-|836f4ecf33c441f6d3d1f32e395cc30b896e34157be1da167de8675e5b1a57c4|eq:0:["Add",["Multiply",["Rational",-1,2],["Add",["Multiply",-1,["Exp",["Multiply",-1,"x","ImaginaryUnit"]]],["Exp",["Multiply","x","ImaginaryUnit"]]],"ImaginaryUnit"],["Multiply",["Power",["Multiply",["Add",["Exp",["Multiply",-1,"x","ImaginaryUnit"]],["Exp",["Multiply","x","ImaginaryUnit"]]],"ImaginaryUnit"],-1],["Add",["Multiply",-1,["Exp",["Multiply",-1,"x","ImaginaryUnit"]]],["Exp",["Multiply","x","ImaginaryUnit"]]]],["Exp",["Multiply",["Ln",2],"x"]]]|true	33
rule/complex-log	EQUIVALENT_UNDER_CONDITIONS|missing-complex-log-conditions:1>0|+nonzero|e91ddfb87ce9e5de729011cfeeef01e320ecfdd3adaa832414af3ae6fb359c56|-|f4b2f0a201bbc9c503b78cf122b6e05b287fc2b3599f0c6e446547e9df383915|eq:0:["Add",-1,["Ln","x"]]|true	5
"#;

fn store() -> ExpressionStore {
    ExpressionStore::new(Ctx::new(20_000_000_000, 1_000_000_000_000))
}

fn rd(s: &mut ExpressionStore, json: &str) -> ExprId {
    read_expression(s, &parse(json).unwrap()).unwrap().unwrap()
}

fn w(s: &mut ExpressionStore, id: ExprId) -> String {
    write_expression(s, id).unwrap().to_text()
}

fn list(s: &mut ExpressionStore, ids: Option<Vec<ExprId>>) -> String {
    match ids {
        None => "none".into(),
        Some(ids) => format!("[{}]", ids.into_iter().map(|i| w(s, i)).collect::<Vec<_>>().join(",")),
    }
}

struct Out(Vec<String>);

impl Out {
    fn emit(&mut self, name: &str, s: &ExpressionStore, v: String) {
        self.0.push(format!("{name}\t{v}\t{}", s.count()));
    }
}

fn eliminations(out: &mut Out) {
    for (name, f) in [
        ("elim/nested", r#"["Add",["Sqrt",["Add","x",["Sqrt","x"]]],-2]"#),
        ("elim/s2", r#"["Add",["Sqrt","x"],["Sqrt",["Add","x",1]],-3]"#),
        ("elim/cube", r#"["Add",["Root","x",3],["Sqrt","x"],-2]"#),
        (
            "elim/dependent",
            r#"["Add",["Sqrt",["Add",["Power","x",2],["Multiply",2,"x"],1]],["Multiply",-1,["Add","x",1]]]"#,
        ),
        ("elim/algebraic", r#"["Add",["Sqrt","x"],["Multiply",-1,["Sqrt",2]]]"#),
        ("elim/pi", r#"["Add",["Sqrt","x"],"Pi"]"#),
    ] {
        let mut s = store();
        let f = rd(&mut s, f);
        let v = match eliminate_radicals(&mut s, f, "x").unwrap() {
            Eliminated::Values(v) => list(&mut s, Some(v)),
            Eliminated::All => "all".into(),
            Eliminated::Refused(r) => format!("refused:{}:{}", r.owner, r.detail),
        };
        out.emit(name, &s, v);
    }
    for (name, f) in [
        (
            "chain/deep",
            r#"["Add",["Sqrt",["Add","x",["Sqrt",["Add","x",["Sqrt","x"]]]]],-1]"#,
        ),
        ("chain/s1", r#"["Add",["Sqrt",["Add","x",1]],["Multiply",-1,"x"],2]"#),
        ("chain/none", r#"["Add",["Sqrt","x"],["Sqrt",["Add","x",1]],-3]"#),
    ] {
        let mut s = store();
        let f = rd(&mut s, f);
        let z = radical_chain_zeros(&mut s, f, "x").unwrap();
        let v = list(&mut s, z);
        out.emit(name, &s, v);
    }
    let mut s = store();
    let k = rd(&mut s, r#"["Power",["Add","x",1],["Rational",-2,3]]"#);
    let r = as_radical(&s, k).unwrap();
    let four = rd(&mut s, "4");
    let goals = invert_radical(&mut s, &r, four).unwrap();
    let v = goals
        .iter()
        .map(|g| format!("{}={}", w(&mut s, g.h), w(&mut s, g.level)))
        .collect::<Vec<_>>()
        .join(";");
    out.emit("radicals/invert", &s, v);
    let mut s = store();
    let h = rd(
        &mut s,
        r#"["Add",["Sqrt",["Add",["Multiply",2,"x"],1]],["Root",["Add",["Multiply",2,"x"],1],3],"x"]"#,
    );
    let scan = scan_kernels(&mut s, h, "x").unwrap();
    let tau = s.symbol("τ").unwrap();
    let radicals: Vec<_> = scan.kernels.iter().map(|&k| as_radical(&s, k).unwrap()).collect();
    let sb = same_base_substitution(&mut s, h, &radicals, "x", scan.variable_outside, tau).unwrap();
    let v = match sb {
        Some(sb) => format!("{}|{}|{}", w(&mut s, sb.expression), sb.order, w(&mut s, sb.base)),
        None => "none".into(),
    };
    out.emit("radicals/same-base", &s, v);
}

fn compositions(out: &mut Out) {
    for (name, h) in [
        (
            "inj/atan",
            r#"["Add",["Arctan","x"],["Multiply",-1,["Arctan",["Add",["Multiply",2,"x"],-1]]]]"#,
        ),
        (
            "inj/exp",
            r#"["Add",["Multiply",2,["Exp","x"]],["Multiply",-3,["Exp",["Multiply",2,"x"]]]]"#,
        ),
        (
            "inj/exp-none",
            r#"["Add",["Multiply",2,["Exp","x"]],["Multiply",3,["Exp",["Multiply",2,"x"]]]]"#,
        ),
        (
            "inj/pow-even",
            r#"["Add",["Power",["Add","x",1],["Rational",2,3]],["Multiply",-1,["Power",["Multiply",2,"x"],["Rational",2,3]]]]"#,
        ),
        (
            "inj/pow-odd",
            r#"["Add",["Power",["Add","x",1],["Rational",1,3]],["Multiply",-1,["Power",["Multiply",2,"x"],["Rational",1,3]]]]"#,
        ),
        (
            "inj/scaled",
            r#"["Multiply",3,["Add",["Ln","x"],["Multiply",-1,["Ln",["Add",["Power","x",2],-2]]]]]"#,
        ),
        (
            "inj/poly",
            r#"["Add",["Power",["Add","x",1],2],["Multiply",-1,["Power","x",2]]]"#,
        ),
    ] {
        let mut s = store();
        let h = rd(&mut s, h);
        let r = cancel_injective(&mut s, h, "x").unwrap();
        let v = list(&mut s, r);
        out.emit(name, &s, v);
    }
    for (name, phi, end, sample) in [
        ("lim/atan", r#"["Add",["Arctan","x"],1]"#, Err(1), "1"),
        ("lim/log0", r#"["Ln","x"]"#, Ok("0"), "1"),
        ("lim/pole", r#"["Power",["Add","x",-1],-2]"#, Ok("1"), "2"),
        ("lim/odd-pole", r#"["Power",["Add","x",-1],-3]"#, Ok("1"), "0"),
        (
            "lim/cancel",
            r#"["Add",["Power","x",3],["Multiply",-1,"x"]]"#,
            Err(-1),
            "0",
        ),
        ("lim/exp", r#"["Multiply",["Exp","x"],["Sin",1]]"#, Err(-1), "0"),
        ("lim/cube", r#"["Power","x",3]"#, Err(-1), "0"),
        ("lim/value", r#"["Add",["Power","x",2],["Exp","x"]]"#, Ok("2"), "0"),
    ] {
        let mut s = store();
        let end = match end {
            Ok(at) => End::At(rd(&mut s, at)),
            Err(i) => End::Inf(i),
        };
        let phi = rd(&mut s, phi);
        let sample = rd(&mut s, sample);
        let v = match limit(&mut s, phi, "x", end, sample).unwrap() {
            None => "none".into(),
            Some(Lim::Inf(i)) => format!("inf:{i}"),
            Some(Lim::V(v)) => w(&mut s, v),
        };
        out.emit(name, &s, v);
    }
}

fn generators(out: &mut Out) {
    let mut s = store();
    let q = |s: &mut ExpressionStore, n: i64, d: i64| rational(&mut s.ctx, BigInt::from(n), BigInt::from(d)).unwrap();
    let (a, b) = (q(&mut s, 141, 100), q(&mut s, 173, 100));
    let r = simplest_between(&mut s.ctx, &a, Some(&b)).unwrap();
    let (a, b) = (q(&mut s, 355, 113), q(&mut s, 22, 7));
    let r2 = simplest_between(&mut s.ctx, &a, Some(&b)).unwrap();
    let a = q(&mut s, -5, 2);
    let r3 = simplest_between(&mut s.ctx, &a, None).unwrap();
    out.emit(
        "samples/simplest",
        &store(),
        format!("{} {} {}", r.text(), r2.text(), r3.text()),
    );
    let mut s = store();
    let (r2, r3) = (rd(&mut s, r#"["Sqrt",2]"#), rd(&mut s, r#"["Sqrt",3]"#));
    let a = sample_between(&mut s, Some(r2), Some(r3)).unwrap();
    let pi = rd(&mut s, r#""Pi""#);
    let b = sample_between(&mut s, None, Some(pi)).unwrap();
    let e = rd(&mut s, r#"["Exp",1]"#);
    let c = sample_between(&mut s, Some(e), None).unwrap();
    let d = sample_between(&mut s, None, None).unwrap();
    let v = [a, b, c, d].iter().map(|&i| w(&mut s, i)).collect::<Vec<_>>().join(" ");
    out.emit("samples/between", &s, v);
    for (name, (sx, n, p, qq, k)) in [
        ("lambert/w1", ("0", 1, "1", "0", "1")),
        ("lambert/square", ("1", 2, "2", "0", "4")),
        ("lambert/odd", ("0", 3, "1", "0", "-8")),
        ("lambert/neg", ("0", 2, "1", "0", "-1")),
    ] {
        let mut s = store();
        let sx = rd(&mut s, sx);
        let p = rd(&mut s, p);
        let qq = rd(&mut s, qq);
        let k = rd(&mut s, k);
        let r = solve_lambert_form(&mut s, sx, n, p, qq, k).unwrap();
        let v = list(&mut s, Some(r));
        out.emit(name, &s, v);
    }
    for (name, k) in [
        ("lroots/log", r#"["Multiply",["Rational",-1,2],["Ln",2]]"#),
        ("lroots/minus-e", r#"["Multiply",-1,["Exp",-1]]"#),
        ("lroots/below", "-1"),
        ("lroots/between", r#"["Rational",-1,4]"#),
        ("lroots/positive", r#"["Multiply",3,["Ln",3]]"#),
    ] {
        let mut s = store();
        let k = rd(&mut s, k);
        let r = lambert_roots(&mut s, k).unwrap();
        let v = list(&mut s, Some(r));
        out.emit(name, &s, v);
    }
    let mut s = store();
    let h = rd(&mut s, r#"["Add",["Exp",["Multiply",2,"x"]],["Exp",["Add","x",1]],-3]"#);
    let scan = scan_kernels(&mut s, h, "x").unwrap();
    let v = match exponential_lattice(&mut s, &scan.kernels, "x").unwrap() {
        Ok(l) => {
            let parts = l
                .parts
                .iter()
                .map(|(k, p)| (*k, p.power.clone(), p.coefficient))
                .collect::<Vec<_>>();
            let parts = parts
                .into_iter()
                .map(|(k, n, c)| format!("{}:{}:{}", w(&mut s, k), n, w(&mut s, c)))
                .collect::<Vec<_>>()
                .join(";");
            format!(
                "{}|{}|{}|{}",
                w(&mut s, l.exponent),
                w(&mut s, l.shift),
                parts,
                scan.variable_outside
            )
        }
        Err(r) => format!("refused:{}", r.detail),
    };
    out.emit("lattice/exp", &s, v);
    let mut s = store();
    let h = rd(
        &mut s,
        r#"["Add",["Exp",["Multiply",2,"x"]],["Exp",["Multiply",["Sqrt",2],"x"]]]"#,
    );
    let kernels = scan_kernels(&mut s, h, "x").unwrap().kernels;
    let v = match exponential_lattice(&mut s, &kernels, "x").unwrap() {
        Ok(_) => "ok".into(),
        Err(r) => format!("refused:{}:{}", r.owner, r.detail),
    };
    out.emit("lattice/independent", &s, v);
    let mut s = store();
    let h = rd(
        &mut s,
        r#"["Add",["Multiply","x",["Power","t",2]],["Multiply",3,["Power","t",-1]],["Power","x",2],-1,["Multiply","x",["Power",["Add","x","t"],2]]]"#,
    );
    let v = match bivariate_terms(&mut s, h, "x", "t").unwrap() {
        Some(t) => {
            let t: Vec<_> = t.iter().map(|(k, c)| (*k, *c)).collect();
            t.into_iter()
                .map(|((i, j), c)| format!("{i},{j}:{}", w(&mut s, c)))
                .collect::<Vec<_>>()
                .join(";")
        }
        None => "none".into(),
    };
    out.emit("lattice/bivariate", &s, v);
    let mut s = store();
    let mut catalog = InsertionMap::new();
    let v = rd(&mut s, r#"["Divide",["Add",["Power","x",2],-1],["Multiply",2,"x"]]"#);
    let v = match factor_log_argument(&mut s, v, "x", &mut catalog).unwrap() {
        Some(fl) => format!(
            "{}|{}|{}",
            fl.unit.text(),
            fl.factors
                .iter()
                .map(|(k, e)| format!("{k}^{e}"))
                .collect::<Vec<_>>()
                .join(";"),
            catalog.keys().cloned().collect::<Vec<_>>().join(";")
        ),
        None => "none".into(),
    };
    out.emit("lattice/factor-log", &s, v);
    let mut s = store();
    let (a, b) = (rd(&mut s, r#"["Multiply",3,["Ln",8]]"#), rd(&mut s, r#"["Ln",2]"#));
    let v = match rational_ratio(&mut s, a, b).unwrap() {
        Some(r) => r.text(),
        None => "none".into(),
    };
    out.emit("lattice/ratio", &s, v);
}

fn rule(out: &mut Out, name: &str, r: &dyn TransformRule, domain: Domain, rel: &str) {
    let mut s = store();
    let lhs = rd(&mut s, rel);
    let zero = s.integer(0).unwrap();
    let p = relation_problem(
        &mut s,
        ProblemInput::new(
            domain,
            vec![Relation {
                op: Op::Eq,
                lhs,
                rhs: zero,
            }],
            vec!["x".into()],
        ),
    )
    .unwrap();
    let Some(st) = r.apply(&mut s, &p).unwrap() else {
        out.emit(name, &s, "null".into());
        return;
    };
    let o = st.outputs[0].clone();
    let rec = st.record.clone();
    let conds = |s: &ExpressionStore, cs: &[crate::core::representation::relation::Condition]| {
        cs.iter().map(|c| condition_key(s, c)).collect::<Vec<_>>().join(";")
    };
    let rels = o
        .relations
        .iter()
        .map(|x| format!("{}:{}:{}", x.op.name(), w(&mut s, x.lhs), w(&mut s, x.rhs)))
        .collect::<Vec<_>>()
        .join(";");
    let checked = r.check(&mut s, &p, &st.outputs, &rec).unwrap();
    let v = format!(
        "{}|{}:{}>{}|+{}|-{}|{}|{}|{}",
        rec.kind.name(),
        rec.measure.name,
        rec.measure.before[0],
        rec.measure.after[0],
        conds(&s, &rec.to[0].added),
        conds(&s, &rec.to[0].removed),
        o.hash,
        rels,
        checked
    );
    out.emit(name, &s, v);
}

fn rules(out: &mut Out) {
    rule(
        out,
        "rule/log-domain",
        &LogDomain,
        Domain::Real,
        r#"["Add",["Ln","x"],["LambertW",["Add","x",-1]],["Power","x","x"]]"#,
    );
    rule(
        out,
        "rule/real-power",
        &RealPowerNormalForm,
        Domain::Real,
        r#"["Add",["Power",2,"x"],["Power",["Power","x",2],["Rational",1,2]],["Power",["Abs","x"],4],["Ln",["Exp","x"]],-3]"#,
    );
    rule(
        out,
        "rule/real-power-none",
        &RealPowerNormalForm,
        Domain::Real,
        r#"["Add","x",-3]"#,
    );
    rule(
        out,
        "rule/radical-domain",
        &RadicalDomain,
        Domain::Real,
        r#"["Add",["Sqrt","x"],["Power","x",["Rational",-1,3]],-1]"#,
    );
    rule(
        out,
        "rule/trig-domain",
        &TrigDomain,
        Domain::Real,
        r#"["Add",["Tan","x"],["Arcsin","x"]]"#,
    );
    rule(
        out,
        "rule/complex-kernel",
        &ComplexKernelNormalForm,
        Domain::Complex,
        r#"["Add",["Power",2,"x"],["Sin","x"],["Tan","x"]]"#,
    );
    rule(
        out,
        "rule/complex-log",
        &ComplexLogDomain,
        Domain::Complex,
        r#"["Add",["Ln","x"],-1]"#,
    );
}

#[test]
fn leaf_modules_match_their_record() {
    let mut out = Out(Vec::new());
    eliminations(&mut out);
    compositions(&mut out);
    generators(&mut out);
    rules(&mut out);
    let expected: BTreeMap<&str, &str> = EXPECTED
        .trim()
        .lines()
        .map(|l| (l.split('\t').next().unwrap(), l))
        .collect();
    assert_eq!(out.0.len(), expected.len(), "every recorded case runs");
    for got in &out.0 {
        let name = got.split('\t').next().unwrap();
        assert_eq!(got, expected[name], "{name}");
    }
}

#[test]
fn log_linear_constants_decide_dependence_through_a_coprime_base() {
    let mut s = store();
    let big = |v: &[i64]| v.iter().map(|&x| BigInt::from(x)).collect::<Vec<_>>();
    assert_eq!(
        coprime_base(&mut s.ctx, &big(&[6, 4, 9, 35])).unwrap(),
        big(&[2, 3, 35])
    );
    let ln = |s: &mut ExpressionStore, q: i64| {
        let n = s.integer(q).unwrap();
        s.log(n).unwrap()
    };
    let parse = |s: &mut ExpressionStore, id: ExprId| parse_log_linear(s, id).unwrap().unwrap();
    let three = s.integer(3).unwrap();
    let l8 = ln(&mut s, 8);
    let a = s.mul(&[three, l8]).unwrap();
    let a = parse(&mut s, a);
    let l2 = ln(&mut s, 2);
    let b = parse(&mut s, l2);
    assert_eq!(ratio(&mut s.ctx, &a, &b).unwrap().unwrap().text(), "9/1");
    let (l6, l3) = (ln(&mut s, 6), ln(&mut s, 3));
    let sum = s.add(&[l2, l3]).unwrap();
    let d = s.sub(l6, sum).unwrap();
    let d = parse(&mut s, d);
    assert!(is_zero(&mut s.ctx, &d).unwrap());
    let l5 = ln(&mut s, 5);
    let d = s.sub(l6, l5).unwrap();
    let d = parse(&mut s, d);
    assert!(!is_zero(&mut s.ctx, &d).unwrap());
    let (x, y) = (parse(&mut s, l3), parse(&mut s, l2));
    assert!(ratio(&mut s.ctx, &x, &y).unwrap().is_none());
    let sum = parse(&mut s, sum);
    assert!(single_log_term(&mut s.ctx, &sum).unwrap().is_none());
    let half = s.fraction(-1, 2).unwrap();
    let m = s.mul(&[half, l2]).unwrap();
    let m = parse(&mut s, m);
    let (c, base) = single_log_term(&mut s.ctx, &m).unwrap().unwrap();
    assert_eq!((c.text(), base.text()), ("-1/2".to_string(), "2/1".to_string()));
}

#[test]
fn lambert_finds_every_integer_m_with_m_b_to_the_m_equal_to_r() {
    let mut ctx = Ctx::unbounded();
    let mut case = |n: i64, d: i64, b: i64| {
        let r = rational(&mut ctx, BigInt::from(n), BigInt::from(d)).unwrap();
        lambert_integer_solutions(&mut ctx, &r, &BigInt::from(b))
            .unwrap()
            .iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
            .join(",")
    };
    assert_eq!(case(-1, 2, 2), "-1,-2");
    assert_eq!(case(3, 1, 3), "1");
    assert_eq!(case(2, 1, 2), "1");
    assert_eq!(case(5, 1, 2), "");
    assert_eq!(case(-1, 3, 3), "-1");
}
