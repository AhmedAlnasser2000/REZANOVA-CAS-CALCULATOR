// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4's leaf modules against their record: each case's result and the store's node count afterwards,
//! which pins the order nodes are created in. The expected lines were printed by the TypeScript modules (`cad/`,
//! `parameters/bivariate`, `shift`, `tidy`, `systems/zero-dim`, `verify-zero-dim`, `real-restriction`) on the same
//! calls; the decision procedures the shift and the real restriction take are fixed outcomes on both sides.

use rezanova_bigint::BigInt;
use rezanova_contract::json::parse;

use crate::core::algebra::rational::rational;
use crate::core::cad::atoms::cad_problem;
use crate::core::cad::decompose::decompose;
use crate::core::cad::feasible::feasible_point;
use crate::core::cad::region::region_set;
use crate::core::execution::Ctx;
use crate::core::parameters::bivariate as b;
use crate::core::parameters::mpoly::fraction_of;
use crate::core::parameters::shift::{decide_shifted, shift_plan};
use crate::core::parameters::tidy::{tidy_condition, tidy_conditions};
use crate::core::real_restriction::decide_real_restriction;
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::formula::canonical_formula;
use crate::core::representation::mathjson::{read_expression, read_formula, write_expression};
use crate::core::representation::relation::{
    Condition, ConditionKind, Domain, Formula, ProblemInput, RelationProblem, relation_problem,
};
use crate::core::representation::solution_set::{EquationOutcome, PointValue, RootValue, SolutionSet, value_key};
use crate::core::representation::transform::ProofLogBuilder;
use crate::core::systems::groebner::{Order, Term, groebner, normalize};
use crate::core::systems::verify_zero_dim::verify_points_in_number_field;
use crate::core::systems::zero_dim::{hermite, multiplication, quotient, rank_signature, zero_dimensional_points};
use crate::core::test_support::describe_set;

const EXPECTED: &str = r#"
region/closed-disc	x ∈ [-1, 1] ∧ y ∈ [["Multiply",-1,["Power",["Add",1,["Multiply",-1,["Power","x",2]]],["Rational",1,2]]], ["Power",["Add",1,["Multiply",-1,["Power","x",2]]],["Rational",1,2]]]	17
region/or	x ∈ (-1, 1) ∧ y ∈ (["Multiply",-1,["Power",["Add",1,["Multiply",-1,["Power","x",2]]],["Rational",1,2]]], ["Power",["Add",1,["Multiply",-1,["Power","x",2]]],["Rational",1,2]]) ∨ x ∈ (2, +inf)	17
region/diagonal	x ∈ (-1, ≈-0.707107] ∧ y ∈ (["Multiply",-1,["Power",["Add",1,["Multiply",-1,["Power","x",2]]],["Rational",1,2]]], ["Power",["Add",1,["Multiply",-1,["Power","x",2]]],["Rational",1,2]]) ∨ x ∈ (≈-0.707107, ≈0.707107) ∧ y ∈ ("x", ["Power",["Add",1,["Multiply",-1,["Power","x",2]]],["Rational",1,2]])	26
region/arc	x ∈ (0, 1) ∧ y = ["Power",["Add",1,["Multiply",-1,["Power","x",2]]],["Rational",1,2]]	18
region/hyperbola	x ∈ (-inf, 0) ∧ y ∈ (-inf, ["Power","x",-1]) ∨ x ∈ (0, +inf) ∧ y ∈ (["Power","x",-1], +inf)	9
region/points	{(1, 2), (2, 1)}	15
region/empty	empty	12
region/ball-plane	x ∈ [≈-0.816497, ≈0.816497] ∧ y ∈ [["Add",["Multiply",["Rational",-1,2],"x"],["Multiply",["Rational",-1,2],["Power",["Add",2,["Multiply",-3,["Power","x",2]]],["Rational",1,2]]]], ["Add",["Multiply",["Rational",-1,2],"x"],["Multiply",["Rational",1,2],["Power",["Add",2,["Multiply",-3,["Power","x",2]]],["Rational",1,2]]]]] ∧ z = ["Add","y","x"]	132
region/cubic	x ∈ (0, +inf) ∧ y ∈ (["Multiply",-1,"x"], root1(["Add",["Multiply",-1,"x"],["Power","y",3]], y))	11
region/exists	(≈-0.866025, ≈0.866025)	21
region/forall	[-2, 2]	15
feasible/no	false	6
feasible/yes	true	5
feasible/equal	true	8
feasible/fraction	false	5
feasible/sin	undefined	2
tidy/ci	positive ["Add","c","I"]	12
tidy/nonzero	nonzero "b"	7
tidy/negative	positive ["Multiply",-1,"b"]	8
tidy/equal	equal "b" 0	9
tidy/content	positive "b"	8
tidy/unchanged	none	3
tidy/other	none	2
tidy/list	positive ["Multiply","a","b"]; positive "a"; nonzero ["Add",1,"b"]	10
bivariate/gcd	["Add","x",["Multiply",-1,"p"]]	17
bivariate/basis	["Add","x",["Multiply",-1,"p"]];["Add","p","x"]	18
bivariate/resultant	["Add",4,["Multiply",-1,["Power","p",2]]]	20
bivariate/square-free	["Add","x",["Multiply",-1,"p"]]	20
bivariate/divide	["Add","p","x"]	20
bivariate/deg	2 2	20
bivariate/specialize	1/4,-1/1,1/1	20
shift/fifth	0=["Add",["Power","x",5],["Multiply",-1,"b"]]|"a"|["Add",["Power",["Add","a","x"],5],["Multiply",-1,"b"]]|b	17
shift/two-left	none	34
shift/quadratic	none	10
shift/scaled	0=["Add",["Multiply",-1,"b"],["Multiply",2,["Power","x",4]]]|"a"|["Add",["Multiply",8,["Power","a",3],"x"],["Multiply",8,"a",["Power","x",3]],["Multiply",-1,"b"],["Multiply",2,["Power","x",4]],["Multiply",2,["Power","a",4]],["Multiply",12,["Power","a",2],["Power","x",2]]]|b	44
shift/decide	solved {["Add",["Power","b",["Rational",1,5]],["Multiply",-1,"a"]], ["Add",3,["Multiply",-1,"a"]], root1(["Add",["Power",["Add","a","x"],5],["Multiply",-1,"b"]], x)}	21
shift/decide-empty	empty	17
zero/two-points/real	4 4 (q:2/1,q:1/1) (q:-1/1,q:-2/1) (q:-2/1,q:-1/1) (q:1/1,q:2/1) true	0
zero/two-points/complex	4 4 (q:2/1,q:1/1) (q:-1/1,q:-2/1) (q:-2/1,q:-1/1) (q:1/1,q:2/1) true	0
zero/irrational/real	4 2 (a:-2,0,1#1~["Power",2,["Rational",1,2]],a:-2,0,0,0,1#0~["Multiply",-1,["Power",2,["Rational",1,4]]]) (a:-2,0,1#1~["Power",2,["Rational",1,2]],a:-2,0,0,0,1#1~["Power",2,["Rational",1,4]]) true	8
zero/irrational/complex	4 2 (a:-2,0,1#1~["Power",2,["Rational",1,2]],a:-2,0,0,0,1#0~["Multiply",-1,["Power",2,["Rational",1,4]]]) (a:-2,0,1#1~["Power",2,["Rational",1,2]],a:-2,0,0,0,1#1~["Power",2,["Rational",1,4]]) (a:-2,0,1#0~["Multiply",-1,["Power",2,["Rational",1,2]]],a:-2,0,0,0,1#2) (a:-2,0,1#0~["Multiply",-1,["Power",2,["Rational",1,2]]],a:-2,0,0,0,1#3) true	8
zero/complex/real	2 0  true	0
zero/complex/complex	2 0 (a:1,0,1#0~["Power",-1,["Rational",1,2]],a:1,0,1#0~["Power",-1,["Rational",1,2]]) (a:1,0,1#1~["Multiply",-1,["Power",-1,["Rational",1,2]]],a:1,0,1#1~["Multiply",-1,["Power",-1,["Rational",1,2]]]) true	4
zero/project/real	2 2 (a:-2,0,1#0~["Multiply",-1,["Power",2,["Rational",1,2]]]) (a:-2,0,1#1~["Power",2,["Rational",1,2]]) skip	5
zero/project/complex	2 2 (a:-2,0,1#0~["Multiply",-1,["Power",2,["Rational",1,2]]]) (a:-2,0,1#1~["Power",2,["Rational",1,2]]) skip	5
real/finite	solved {≈1.414214, 2}	14
real/none	empty	8
real/periodic	solved {1/2} + "Pi"ℤ	25
real/negative-period	solved {1} + ["Multiply",2,"Pi"]ℤ	29
real/member	solved {-1}	29
real/no-member	empty	39
real/anchor	empty	26
real/union	solved {5}	27
real/order	unsupported:in Real mode, inequalities cannot hold the imaginary unit: non-real values are not ordered	5
real/empty	empty	6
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

struct Out(Vec<String>);

impl Out {
    fn emit(&mut self, name: &str, s: &ExpressionStore, v: String) {
        self.0.push(format!("{name}\t{v}\t{}", s.count()));
    }
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|t| t.to_string()).collect()
}

fn problem(s: &mut ExpressionStore, rows: &[&str], targets: &[&str]) -> RelationProblem {
    let mut relations = Vec::new();
    let mut formulas = Vec::new();
    for row in rows {
        let f = read_formula(s, &parse(row).unwrap()).unwrap().unwrap();
        match canonical_formula(s, &f, false).unwrap() {
            Formula::Rel(r) => relations.push(r),
            other => formulas.push(other),
        }
    }
    let mut input = ProblemInput::new(Domain::Real, relations, names(targets));
    input.formulas = formulas;
    relation_problem(s, input).unwrap()
}

fn kind(name: &str) -> ConditionKind {
    match name {
        "positive" => ConditionKind::Positive,
        "nonnegative" => ConditionKind::Nonnegative,
        "nonzero" => ConditionKind::Nonzero,
        "equal" => ConditionKind::Equal,
        "not-equal" => ConditionKind::NotEqual,
        _ => ConditionKind::InDomain,
    }
}

fn cond(s: &mut ExpressionStore, k: &str, e: &str, other: Option<&str>) -> Condition {
    let e = rd(s, e);
    match other {
        Some(o) => {
            let o = rd(s, o);
            Condition::binary(kind(k), e, o)
        }
        None => Condition::unary(kind(k), e),
    }
}

fn show_condition(s: &mut ExpressionStore, c: &Condition) -> String {
    let e = w(s, c.expr);
    let other = c.other.map(|o| format!(" {}", w(s, o))).unwrap_or_default();
    format!("{} {e}{other}", c.kind.name())
}

fn outcome(s: &mut ExpressionStore, o: Option<&EquationOutcome>) -> String {
    match o {
        None => "none".into(),
        Some(EquationOutcome::Solved { set, .. }) => format!("solved {}", describe_set(s, set)),
        Some(EquationOutcome::Empty { .. }) => "empty".into(),
        Some(EquationOutcome::Unsupported(r)) => format!("unsupported:{r}"),
        Some(EquationOutcome::Undecided(r)) => format!("undecided:{r}"),
        Some(EquationOutcome::IncompleteImplementation(r)) => format!("incomplete-implementation:{r}"),
        Some(EquationOutcome::Resource(_)) => "resource:".into(),
    }
}

const DISC: &str = r#"["Less",["Add",["Power","x",2],["Power","y",2]],1]"#;

fn regions(out: &mut Out) {
    let or = format!(r#"["Or",{DISC},["Greater","x",2]]"#);
    let cases: Vec<(&str, Vec<&str>, Vec<&str>)> = vec![
        (
            "region/closed-disc",
            vec![r#"["LessEqual",["Add",["Power","x",2],["Power","y",2]],1]"#],
            vec!["x", "y"],
        ),
        ("region/or", vec![&or], vec!["x", "y"]),
        ("region/diagonal", vec![DISC, r#"["Greater","y","x"]"#], vec!["x", "y"]),
        (
            "region/arc",
            vec![
                r#"["Equal",["Add",["Power","x",2],["Power","y",2]],1]"#,
                r#"["Greater","x",0]"#,
                r#"["Greater","y",0]"#,
            ],
            vec!["x", "y"],
        ),
        (
            "region/hyperbola",
            vec![r#"["Greater",["Multiply","x","y"],1]"#],
            vec!["x", "y"],
        ),
        (
            "region/points",
            vec![
                r#"["Equal",["Add",["Power","x",2],["Power","y",2]],5]"#,
                r#"["Equal",["Multiply","x","y"],2]"#,
                r#"["Greater","x",0]"#,
            ],
            vec!["x", "y"],
        ),
        (
            "region/empty",
            vec![DISC, r#"["Greater",["Add","x","y"],2]"#],
            vec!["x", "y"],
        ),
        (
            "region/ball-plane",
            vec![
                r#"["LessEqual",["Add",["Power","x",2],["Power","y",2],["Power","z",2]],1]"#,
                r#"["Equal","z",["Add","x","y"]]"#,
            ],
            vec!["x", "y", "z"],
        ),
        (
            "region/cubic",
            vec![
                r#"["Less",["Add",["Power","y",3],["Multiply",-1,"x"]],0]"#,
                r#"["Greater",["Add","y","x"],0]"#,
            ],
            vec!["x", "y"],
        ),
        (
            "region/exists",
            vec![
                r#"["Exists","y",["And",["Equal",["Add",["Power","x",2],["Power","y",2]],1],["Greater","y",["Rational",1,2]]]]"#,
            ],
            vec!["x"],
        ),
        (
            "region/forall",
            vec![r#"["ForAll","y",["GreaterEqual",["Add",["Power","y",2],["Multiply","x","y"],1],0]]"#],
            vec!["x"],
        ),
    ];
    for (name, rows, targets) in cases {
        let mut s = store();
        let p = problem(&mut s, &rows, &targets);
        let Some(cp) = cad_problem(&mut s, &p, &names(&targets)).unwrap() else {
            out.emit(name, &s, "not polynomial".into());
            continue;
        };
        let d = decompose(&mut s, &cp, false).unwrap();
        let v = match region_set(&mut s, &d, &names(&targets)).unwrap() {
            Some(set) => describe_set(&mut s, &set),
            None => "empty".into(),
        };
        out.emit(name, &s, v);
    }
}

type Cond<'a> = (&'a str, &'a str, Option<&'a str>);

fn feasibility(out: &mut Out) {
    let cases: Vec<(&str, Vec<Cond>)> = vec![
        (
            "feasible/no",
            vec![
                ("positive", r#""a""#, None),
                ("positive", r#""b""#, None),
                ("positive", r#"["Add",["Multiply",-1,"a"],["Multiply",-1,"b"]]"#, None),
            ],
        ),
        (
            "feasible/yes",
            vec![
                ("positive", r#"["Add",["Multiply","a","b"],-1]"#, None),
                ("positive", r#""a""#, None),
            ],
        ),
        (
            "feasible/equal",
            vec![
                ("equal", r#"["Multiply","a","b"]"#, Some("1")),
                ("nonnegative", r#"["Add",["Multiply",-1,"a"],-1]"#, None),
            ],
        ),
        (
            "feasible/fraction",
            vec![
                ("positive", r#"["Divide",1,"a"]"#, None),
                ("positive", r#"["Multiply",-1,"a"]"#, None),
            ],
        ),
        ("feasible/sin", vec![("positive", r#"["Sin","a"]"#, None)]),
    ];
    for (name, cs) in cases {
        let mut s = store();
        let list: Vec<Condition> = cs.iter().map(|(k, e, o)| cond(&mut s, k, e, *o)).collect();
        let v = match feasible_point(&mut s, &list).unwrap().map(|p| p.is_some()) {
            Some(true) => "true",
            Some(false) => "false",
            None => "undefined",
        };
        out.emit(name, &s, v.into());
    }
}

fn tidy(out: &mut Out) {
    let cases: Vec<(&str, Cond, Vec<Cond>)> = vec![
        (
            "tidy/ci",
            ("positive", r#"["Add",["Multiply","c","I"],["Power","c",2]]"#, None),
            vec![("positive", r#""c""#, None)],
        ),
        (
            "tidy/nonzero",
            ("nonzero", r#"["Multiply","a","b"]"#, None),
            vec![("positive", r#""a""#, None)],
        ),
        (
            "tidy/negative",
            ("positive", r#"["Multiply","a","b"]"#, None),
            vec![("positive", r#"["Multiply",-1,"a"]"#, None)],
        ),
        (
            "tidy/equal",
            ("equal", r#"["Multiply",["Power","a",2],"b"]"#, Some("0")),
            vec![("positive", r#""a""#, None)],
        ),
        ("tidy/content", ("positive", r#"["Multiply",3,"b"]"#, None), vec![]),
        (
            "tidy/unchanged",
            ("positive", r#"["Add","a","b"]"#, None),
            vec![("positive", r#""a""#, None)],
        ),
        ("tidy/other", ("equal", r#""a""#, Some(r#""b""#)), vec![]),
    ];
    let mut sat = |s: &mut ExpressionStore, cs: &[Condition]| Ok(feasible_point(s, cs)?.map(|p| p.is_some()));
    for (name, c, known) in cases {
        let mut s = store();
        let k: Vec<Condition> = known.iter().map(|(kd, e, o)| cond(&mut s, kd, e, *o)).collect();
        let c = cond(&mut s, c.0, c.1, c.2);
        let v = match tidy_condition(&mut s, &c, &k, &mut sat).unwrap() {
            Some(r) => show_condition(&mut s, &r),
            None => "none".into(),
        };
        out.emit(name, &s, v);
    }
    let mut s = store();
    let cs = vec![
        cond(&mut s, "positive", r#"["Multiply","a","b"]"#, None),
        cond(&mut s, "positive", r#""a""#, None),
        cond(&mut s, "nonzero", r#"["Multiply","a",["Add","b",1]]"#, None),
    ];
    let assumptions = vec![cond(&mut s, "positive", r#""b""#, None)];
    let r = tidy_conditions(&mut s, &cs, &assumptions, &mut sat).unwrap();
    let v: Vec<String> = r.iter().map(|c| show_condition(&mut s, c)).collect();
    out.emit("tidy/list", &s, v.join("; "));
}

fn bivariate(out: &mut Out) {
    let mut s = store();
    let vars = names(&["x", "p"]);
    let bp = |s: &mut ExpressionStore, j: &str| {
        let e = rd(s, j);
        let f = fraction_of(s, e, &vars).unwrap().unwrap();
        b::from_mpoly(&mut s.ctx, &f.num, 0, 1).unwrap()
    };
    let a = bp(&mut s, r#"["Add",["Power","x",2],["Multiply",-1,["Power","p",2]]]"#);
    let c = bp(
        &mut s,
        r#"["Add",["Power","x",2],["Multiply",-2,"p","x"],["Power","p",2]]"#,
    );
    let l = bp(&mut s, r#"["Add","x",-2]"#);
    let show = |s: &mut ExpressionStore, v: &b::BPoly| {
        let e = b::b_expression(s, v, "x", "p").unwrap();
        w(s, e)
    };
    let g = b::gcd_x(&mut s.ctx, &a, &c).unwrap();
    let v = show(&mut s, &g);
    out.emit("bivariate/gcd", &s, v);
    let basis = b::coprime_basis(&mut s.ctx, &[a.clone(), c.clone()]).unwrap();
    let v: Vec<String> = basis.iter().map(|x| show(&mut s, x)).collect();
    out.emit("bivariate/basis", &s, v.join(";"));
    let r = b::resultant_x(&mut s.ctx, &a, &l).unwrap();
    let e = b::p_expression(&mut s, &r, "p").unwrap();
    let v = w(&mut s, e);
    out.emit("bivariate/resultant", &s, v);
    let sf = b::square_free_x(&mut s.ctx, &c).unwrap();
    let v = show(&mut s, &sf);
    out.emit("bivariate/square-free", &s, v);
    let xp = bp(&mut s, r#"["Add","x",["Multiply",-1,"p"]]"#);
    let d = b::divide_x(&mut s.ctx, &a, &xp).unwrap();
    let v = show(&mut s, &d);
    out.emit("bivariate/divide", &s, v);
    let dp = b::deg_p(&mut s.ctx, &c).unwrap();
    out.emit("bivariate/deg", &s, format!("{} {dp}", b::deg_x(&a)));
    let half = rational(&mut s.ctx, BigInt::ONE, BigInt::from(2u64)).unwrap();
    let sp = b::specialize(&mut s.ctx, &c, &half).unwrap();
    let v: Vec<String> = sp.iter().map(|q| format!("{}/{}", q.num, q.den)).collect();
    out.emit("bivariate/specialize", &s, v.join(","));
}

const FIFTH: &str = r#"["Equal",["Power",["Add","x","a"],5],"b"]"#;

fn shift(out: &mut Out) {
    for (name, row) in [
        ("shift/fifth", FIFTH),
        (
            "shift/two-left",
            r#"["Equal",["Add",["Power","x",3],["Multiply",3,"a",["Power","x",2]],"b"],0]"#,
        ),
        (
            "shift/quadratic",
            r#"["Equal",["Add",["Power","x",2],["Multiply","a","x"]],"b"]"#,
        ),
        (
            "shift/scaled",
            r#"["Equal",["Add",["Multiply",2,["Power","x",4]],["Multiply",8,"a",["Power","x",3]],["Multiply",12,["Power","a",2],["Power","x",2]],["Multiply",8,["Power","a",3],"x"],["Multiply",2,["Power","a",4]]],"b"]"#,
        ),
    ] {
        let mut s = store();
        let p = problem(&mut s, &[row], &["x"]);
        let v = match shift_plan(&mut s, &p).unwrap() {
            Some(plan) => {
                let lhs = w(&mut s, plan.sub.relations[0].lhs);
                let rhs = w(&mut s, plan.sub.relations[0].rhs);
                let sh = w(&mut s, plan.s);
                let pp = w(&mut s, plan.p);
                format!("{lhs}={rhs}|{sh}|{pp}|{}", plan.sub.parameters.join(","))
            }
            None => "none".into(),
        };
        out.emit(name, &s, v);
    }
    let mut s = store();
    let p = problem(&mut s, &[FIFTH], &["x"]);
    let mut decide = |s: &mut ExpressionStore, sub: &RelationProblem| {
        let t = rd(s, r#"["Power","b",["Rational",1,5]]"#);
        let three = rational(&mut s.ctx, BigInt::from(3u64), BigInt::ONE)?;
        let set = SolutionSet::Finite {
            variables: names(&["x"]),
            points: vec![
                vec![PointValue::Expression(t)],
                vec![PointValue::Root(Box::new(RootValue {
                    poly: sub.relations[0].lhs,
                    variable: "x".into(),
                    index: 1,
                    lo: None,
                    hi: None,
                }))],
                vec![PointValue::Rational(three)],
            ],
        };
        Ok(EquationOutcome::Solved {
            set,
            proof: Box::new(ProofLogBuilder::new(sub).build()),
        })
    };
    let o = decide_shifted(&mut s, &p, &mut decide).unwrap();
    let v = outcome(&mut s, o.as_ref());
    out.emit("shift/decide", &s, v);
    let mut s = store();
    let p = problem(&mut s, &[FIFTH], &["x"]);
    let mut empty = |_: &mut ExpressionStore, sub: &RelationProblem| {
        Ok(EquationOutcome::Empty {
            proof: Box::new(ProofLogBuilder::new(sub).build()),
        })
    };
    let o = decide_shifted(&mut s, &p, &mut empty).unwrap();
    let v = outcome(&mut s, o.as_ref());
    out.emit("shift/decide-empty", &s, v);
}

fn poly(ctx: &mut Ctx, ts: &[&[i64]]) -> Vec<Term> {
    let terms: Vec<Term> = ts
        .iter()
        .map(|t| Term {
            e: t[1..].iter().map(|e| *e as u64).collect(),
            c: rational(ctx, BigInt::from(t[0]), BigInt::ONE).unwrap(),
        })
        .collect();
    normalize(ctx, Order::Grevlex, &terms).unwrap()
}

fn zero_dim(out: &mut Out) {
    type Case<'a> = (&'a str, Vec<Vec<&'a [i64]>>, usize);
    let cases: Vec<Case> = vec![
        (
            "zero/two-points",
            vec![vec![&[1, 2, 0], &[1, 0, 2], &[-5, 0, 0]], vec![&[1, 1, 1], &[-2, 0, 0]]],
            2,
        ),
        (
            "zero/irrational",
            vec![vec![&[1, 2, 0], &[-2, 0, 0]], vec![&[1, 0, 2], &[-1, 1, 0]]],
            2,
        ),
        (
            "zero/complex",
            vec![vec![&[1, 2, 0], &[1, 0, 0]], vec![&[1, 0, 1], &[-1, 1, 0]]],
            2,
        ),
        (
            "zero/project",
            vec![
                vec![&[1, 2, 0, 0], &[-2, 0, 0, 0]],
                vec![&[1, 0, 1, 0], &[-1, 1, 0, 0]],
                vec![&[1, 0, 0, 1], &[-1, 0, 1, 0], &[-1, 0, 0, 0]],
            ],
            1,
        ),
    ];
    for (name, ps, keep) in cases {
        for domain in [Domain::Real, Domain::Complex] {
            let label = format!("{name}/{}", domain.name());
            let mut s = store();
            let inputs: Vec<Vec<Term>> = ps.iter().map(|t| poly(&mut s.ctx, t)).collect();
            let n = inputs[0][0].e.len();
            let g = groebner(&mut s.ctx, Order::Grevlex, &inputs).unwrap();
            let Some(q) = quotient(&mut s.ctx, Order::Grevlex, &g, n).unwrap() else {
                out.emit(&label, &s, "infinite".into());
                continue;
            };
            let r = zero_dimensional_points(&mut s, &q, &inputs, domain, keep).unwrap();
            let mut pts = Vec::new();
            for p in &r.points {
                let mut each = Vec::new();
                for v in p {
                    let key = value_key(&mut s, v).unwrap();
                    let form = match v {
                        PointValue::Algebraic { form: Some(f), .. } => format!("~{}", w(&mut s, *f)),
                        _ => String::new(),
                    };
                    each.push(format!("{key}{form}"));
                }
                pts.push(format!("({})", each.join(",")));
            }
            let mut verified = "skip".to_string();
            if keep == n {
                let mut vars = Vec::new();
                for v in 0..n {
                    let unit: Vec<u64> = (0..n).map(|i| u64::from(i == v)).collect();
                    vars.push(multiplication(&mut s.ctx, &q, &unit).unwrap());
                }
                let h = hermite(&mut s.ctx, &q, &vars).unwrap();
                let (rank, _, _) = rank_signature(&mut s.ctx, &h).unwrap();
                verified = verify_points_in_number_field(&mut s, domain, &vars, rank, &inputs, &r.points, n)
                    .unwrap()
                    .to_string();
            }
            let v = format!("{} {} {} {verified}", r.complex_count, r.real_count, pts.join(" "));
            out.emit(&label, &s, v);
        }
    }
}

fn periodic(s: &mut ExpressionStore, value: &str) -> SolutionSet {
    SolutionSet::Periodic {
        variables: names(&["x"]),
        values: vec![rd(s, value)],
        integer_parameters: names(&["k"]),
        constraints: Vec::new(),
    }
}

fn finite(s: &mut ExpressionStore, values: &[&str]) -> SolutionSet {
    SolutionSet::Finite {
        variables: names(&["x"]),
        points: values.iter().map(|j| vec![PointValue::Expression(rd(s, j))]).collect(),
    }
}

fn real(out: &mut Out) {
    const ROW: &str = r#"["Equal",["Multiply",["Add",1,"ImaginaryUnit"],"x"],2]"#;
    type Make = fn(&mut ExpressionStore) -> Option<SolutionSet>;
    let cases: Vec<(&str, Make, &str)> = vec![
        (
            "real/finite",
            |s| {
                Some(finite(
                    s,
                    &[
                        "2",
                        r#"["Add",1,"ImaginaryUnit"]"#,
                        r#"["Multiply",3,"ImaginaryUnit"]"#,
                        r#"["Add",["Sqrt",2],["Multiply",["Add",["Power","ImaginaryUnit",2],1],"ImaginaryUnit"]]"#,
                    ],
                ))
            },
            ROW,
        ),
        ("real/none", |s| Some(finite(s, &[r#"["Add",1,"ImaginaryUnit"]"#])), ROW),
        (
            "real/periodic",
            |s| Some(periodic(s, r#"["Add",["Multiply","k","Pi"],["Rational",1,2]]"#)),
            ROW,
        ),
        (
            "real/negative-period",
            |s| Some(periodic(s, r#"["Add",["Multiply",-2,"k","Pi"],1]"#)),
            ROW,
        ),
        (
            "real/member",
            |s| {
                Some(periodic(
                    s,
                    r#"["Add","ImaginaryUnit",["Multiply","k",["Add",1,"ImaginaryUnit"]]]"#,
                ))
            },
            ROW,
        ),
        (
            "real/no-member",
            |s| {
                Some(periodic(
                    s,
                    r#"["Add",["Rational",1,2],["Multiply","ImaginaryUnit",["Rational",1,3]],["Multiply","k",["Add",1,"ImaginaryUnit"]]]"#,
                ))
            },
            ROW,
        ),
        (
            "real/anchor",
            |s| Some(periodic(s, r#"["Add","ImaginaryUnit",["Multiply","k","Pi"]]"#)),
            ROW,
        ),
        (
            "real/union",
            |s| {
                let a = finite(s, &["5"]);
                let b = periodic(s, r#"["Add",["Multiply","k","Pi"],"ImaginaryUnit"]"#);
                Some(SolutionSet::Union(vec![a, b]))
            },
            ROW,
        ),
        (
            "real/order",
            |s| Some(finite(s, &["1"])),
            r#"["Less",["Multiply","ImaginaryUnit","x"],2]"#,
        ),
        ("real/empty", |_| None, ROW),
    ];
    for (name, make, row) in cases {
        let mut s = store();
        let p = problem(&mut s, &[row], &["x"]);
        let set = make(&mut s);
        let mut decide = |_: &mut ExpressionStore, sub: &RelationProblem| {
            let proof = Box::new(ProofLogBuilder::new(sub).build());
            Ok(match &set {
                Some(set) => EquationOutcome::Solved {
                    set: set.clone(),
                    proof,
                },
                None => EquationOutcome::Empty { proof },
            })
        };
        let o = decide_real_restriction(&mut s, &p, &mut decide).unwrap();
        let v = outcome(&mut s, Some(&o));
        out.emit(name, &s, v);
    }
}

#[test]
fn port4_leaf_modules_match_their_record() {
    let mut out = Out(Vec::new());
    regions(&mut out);
    feasibility(&mut out);
    tidy(&mut out);
    bivariate(&mut out);
    shift(&mut out);
    zero_dim(&mut out);
    real(&mut out);
    let expected: Vec<&str> = EXPECTED.trim().lines().collect();
    let mut wrong = Vec::new();
    for (i, want) in expected.iter().enumerate() {
        let got = out.0.get(i).map(String::as_str).unwrap_or("(missing)");
        if got != *want {
            wrong.push(format!("want {want}\n got {got}"));
        }
    }
    assert_eq!(out.0.len(), expected.len(), "case count");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
