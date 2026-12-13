// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Declaration rows (spec §4; units spec §3): their structure, their canonical text, and their round trip. What
//! the names mean (collisions, conflicts between rows, recursive `let`, relations between names in a header) is the
//! binder's (part 4b): here those rows read, and the tests say which gate rejects them.

use rezanova_input::decl::{
    Annotation, Decl, Guard, Keyword, Part, ScalarDomain, parse_decl, parse_decl_fields, parse_decl_text,
};
use rezanova_input::sexp::sexp;
use rezanova_input::tree::Op;

fn decl(text: &str) -> Decl {
    let d = parse_decl_text(text).unwrap_or_else(|e| panic!("{text}: {e:?}"));
    // Round trip through the canonical text and through the fields.
    let canon = d.text();
    assert_eq!(parse_decl_text(&canon).as_ref(), Ok(&d), "{text} → {canon}");
    let fields = parse_decl_fields(
        d.keyword().word(),
        &d.main_latex(),
        d.where_latex().as_deref(),
        d.meaning(),
    );
    assert_eq!(fields.as_ref(), Ok(&d), "{text} by fields");
    d
}

fn canon(text: &str) -> String {
    decl(text).text()
}

fn names(d: &Decl) -> Vec<String> {
    match d {
        Decl::Symbols { names, .. } | Decl::Index { names, .. } | Decl::Matrix { names, .. } => {
            names.iter().map(|n| n.latex()).collect()
        }
        Decl::Let { name, .. }
        | Decl::Function { name, .. }
        | Decl::Sequence { name, .. }
        | Decl::Constant { name, .. } => vec![name.latex()],
    }
}

fn error(text: &str) -> (Part, &'static str) {
    let e = parse_decl_text(text)
        .err()
        .unwrap_or_else(|| panic!("{text} should fail"));
    (e.part, e.error.kind.class())
}

#[test]
fn spec_section_12_declarations() {
    // Group 2 (shadowing): the binder decides products and collisions.
    assert_eq!(names(&decl("param W_0")), ["W_{0}"]);
    assert_eq!(names(&decl("param J")), ["J"]);
    let mass = decl("param mass");
    assert_eq!(names(&mass), ["mass"]);
    let Decl::Symbols { names: n, .. } = &mass else {
        panic!()
    };
    assert_eq!(n[0].parts.len(), 4, "adjacent letters stay one name of four symbols");
    assert_eq!(
        names(&decl("param mass, m, a, s")),
        ["mass", "m", "a", "s"],
        "the collision error is the binder's"
    );
    // Group 3 (scope).
    let k = decl("param k > 0");
    let Decl::Symbols { guards, .. } = &k else { panic!() };
    assert!(matches!(&guards[..], [Guard::Cmp(Op::Gt, z)] if sexp(z) == "0"));
    assert_eq!(canon("var k"), "var k");
    assert_eq!(
        canon("let f(x) = f(x-1)+1"),
        "let f(x)=f(x-1)+1",
        "the recursive-let error is the binder's"
    );
    // Group 4 and 5.
    assert_eq!(canon("sequence a(n)"), "sequence a(n)");
    assert_eq!(
        canon(r"matrix A \in \mathbb{R}^{2\times 2}"),
        r"matrix A\in \mathbb{R}^{2\times 2}"
    );
    assert_eq!(canon("function y(t)"), "function y(t)");
    assert_eq!(canon(r"param \tau > 0"), r"param \tau>0");
    // Group 6 (where): the binder lowers these to conditions.
    let w = decl("param a, b, c where a < c, b < c");
    let Decl::Symbols { conditions, .. } = &w else { panic!() };
    assert_eq!(conditions.iter().map(sexp).collect::<Vec<_>>(), ["(a < c)", "(b < c)"]);
    let w = decl("param a, b where 0 < a < b");
    let Decl::Symbols { conditions, .. } = &w else { panic!() };
    assert_eq!(conditions.iter().map(sexp).collect::<Vec<_>>(), ["(0 < a < b)"]);
    assert_eq!(
        canon("param a, b < c"),
        "param a,b<c",
        "the relation-between-names error is the binder's"
    );
    // Group 8.
    assert_eq!(names(&decl(r"param I_0, k, T > 0")), ["I_{0}", "k", "T"]);
}

#[test]
fn every_form_of_the_grammar() {
    for (text, want) in [
        (r"let c = 3", r"let c=3"),
        (r"let V(x, y) = x^2 + y^2", r"let V(x,y)=x^{2}+y^{2}"),
        (
            r"var x, y \in \mathbb{R} where x^2 + y^2 \le 1",
            r"var x,y\in \mathbb{R} where x^{2}+y^{2}\le1",
        ),
        (r"param a > 1/2", r"param a>1/2"),
        (r"param n \in \mathbb{Z} \ge 0", r"param n\in \mathbb{Z}\ge0"),
        (
            r"var x' , v_{\mathrm{max}}, \Delta t",
            r"var x^{\prime},v_{\mathrm{max}},\Delta t",
        ),
        (
            r"function u(x, t): \mathbb{R}^2 \to \mathbb{R}",
            r"function u(x,t):\mathbb{R}^{2}\to \mathbb{R}",
        ),
        (
            r"function y(t) \colon \mathbb{R} \rightarrow \mathbb{C}",
            r"function y(t):\mathbb{R}\to \mathbb{C}",
        ),
        (
            r"sequence F(n \in \mathbb{N}_0): \to \mathbb{R}",
            r"sequence F(n\in \mathbb{N}_{0}):\to \mathbb{R}",
        ),
        (
            r"sequence F(n \in \mathbb{N}_{\geq 1})",
            r"sequence F(n\in \mathbb{N}_{\ge1})",
        ),
        (r"sequence F(n \in \mathbb{N}_1)", r"sequence F(n\in \mathbb{N}_{\ge1})"),
        (r"index n, k \in \mathbb{Z}", r"index n,k\in \mathbb{Z}"),
        (r"index i", r"index i"),
        (
            r"matrix A, B \in \mathbb{C}^{n\times m}",
            r"matrix A,B\in \mathbb{C}^{n\times m}",
        ),
        (
            r"field E(x, y, z): \mathbb{R}^3 \to \mathbb{R}^3",
            r"field E(x,y,z):\mathbb{R}^{3}\to \mathbb{R}^{3}",
        ),
        (r"var \mathrm{Heat}", r"var \mathrm{Heat}"),
        (r"var \mathit{mass} > 0", r"var \mathit{mass}>0"),
    ] {
        assert_eq!(canon(text), want, "{text}");
    }
    let Decl::Sequence {
        index_domain, codomain, ..
    } = decl(r"sequence F(n \in \mathbb{N}_0): \to \mathbb{R}")
    else {
        panic!()
    };
    assert_eq!(index_domain, Some(ScalarDomain::N0));
    assert_eq!(codomain.map(|c| c.scalar), Some(ScalarDomain::R));
    assert_eq!(decl("index i").keyword(), Keyword::Index);
}

/// Units spec §3: annotations are reserved and kept uninterpreted.
#[test]
fn annotations() {
    let km_h = r"\left[\htmlData{unit=km}{\mathrm{km}}/\htmlData{unit=h}{\mathrm{h}}\right]";
    let v = decl(&format!("var v {km_h}"));
    let Decl::Symbols {
        annotation: Some(Annotation::Unit(u)),
        ..
    } = &v
    else {
        panic!("{v:?}")
    };
    assert_eq!(sexp(u), r#"((unit km "\mathrm{km}") / (unit h "\mathrm{h}"))"#);
    let m = decl(r"param m [\htmlData{unit=kg}{\mathrm{kg}}] > 0");
    let Decl::Symbols {
        annotation: Some(Annotation::Unit(_)),
        guards,
        ..
    } = &m
    else {
        panic!()
    };
    assert_eq!(guards.len(), 1);
    assert_eq!(m.text(), r"param m[\htmlData{unit=kg}{\mathrm{kg}}]>0");
    for (text, want) in [
        (
            r"var s [\text{dim: length/time}]",
            Annotation::Dim("length/time".into()),
        ),
        (r"var \tau [\text{kind: torque}]", Annotation::Kind("torque".into())),
        (
            r"var \Delta T [\text{kind:  temperature difference }]",
            Annotation::Kind("temperature difference".into()),
        ),
    ] {
        let Decl::Symbols {
            annotation: Some(a), ..
        } = decl(text)
        else {
            panic!("{text}")
        };
        assert_eq!(a, want, "{text}");
    }
    let g = decl(r"let g = 9.80665\htmlData{unit=m}{\mathrm{m}}/\htmlData{unit=s}{\mathrm{s}}^{2}");
    assert!(matches!(g, Decl::Let { .. }));
    let t = decl(r"param T [\htmlData{unit=K}{\mathrm{K}}] where T > 273.15\htmlData{unit=K}{\mathrm{K}}");
    let Decl::Symbols { conditions, .. } = &t else { panic!() };
    assert_eq!(conditions.len(), 1);
}

#[test]
fn typed_errors() {
    for (text, want) in [
        ("natural x", (Part::Keyword, "unknown-keyword")),
        (r"index n \in \mathbb{N}", (Part::Main, "bare-naturals")),
        (r"var n \in \mathbb{N}", (Part::Main, "bare-naturals")),
        (r"index n \in \mathbb{R}", (Part::Main, "bad-guard")),
        (r"var x = 3", (Part::Main, "bad-guard")),
        (r"var x \to 3", (Part::Main, "bad-guard")),
        (r"var 2x", (Part::Main, "bad-name")),
        (r"var \sin", (Part::Main, "bad-name")),
        (r"var x^2", (Part::Main, "bad-name")),
        (r"var x_1 y", (Part::Main, "bad-name")),
        (r"var \htmlData{sym=e}{e}", (Part::Main, "bad-name")),
        ("var x where y", (Part::Where, "not-a-relation")),
        ("var x where", (Part::Where, "empty")),
        ("let x = 1 where x > 0", (Part::Where, "unexpected")),
        ("let x", (Part::Main, "bad-signature")),
        ("let x = 1 = 2", (Part::Main, "bad-signature")),
        ("field E(x)", (Part::Main, "bad-signature")),
        ("function f", (Part::Main, "bad-signature")),
        (r"function f(x): \mathbb{R}", (Part::Main, "bad-signature")),
        (r"sequence F(n): \mathbb{R}", (Part::Main, "bad-signature")),
        (r"sequence F(m, n)", (Part::Main, "bad-signature")),
        (r"sequence F(n \in \mathbb{R})", (Part::Main, "bad-domain")),
        (
            r"var x [\htmlData{unit=m}{\mathrm{m}}], y",
            (Part::Main, "bad-annotation"),
        ),
        (r"var v [\text{speed}]", (Part::Main, "bad-annotation")),
        (r"var v [\text{dim: }]", (Part::Main, "bad-annotation")),
        (
            r"index n [\htmlData{unit=m}{\mathrm{m}}]",
            (Part::Main, "bad-annotation"),
        ),
        (r"matrix A \in \mathbb{R}^{2}", (Part::Main, "bad-domain")),
        (r"matrix A", (Part::Main, "bad-domain")),
        (r"var x \in \mathbb{R}_{>0}", (Part::Main, "bad-domain")),
        (r"var x \in [0, 1]", (Part::Main, "bad-domain")),
        (r"var x (t)", (Part::Main, "bad-name")),
        // PAGE-FIX: an equation in a function row, and a variable that is not a name, are signature errors.
        ("function f(x+1)=2", (Part::Main, "bad-signature")),
        ("function f(x+1)", (Part::Main, "bad-signature")),
        ("sequence a_n", (Part::Main, "bad-signature")),
        (r"var x+", (Part::Main, "expected-operand")),
    ] {
        assert_eq!(error(text), want, "{text}");
    }
    let e = parse_decl("var", "x", Some("y")).unwrap_err();
    assert_eq!((e.part, e.error.start, e.error.end), (Part::Where, 0, 1));
}

/// `constant` rows (W0A-8): one name, a meaning field read as written, the canonical text with `: `, and the forms
/// it refuses (several names, guards, primes, a value, a missing meaning, a meaning on another keyword).
#[test]
fn constant_rows() {
    let d = decl("constant e: elementary-charge");
    assert_eq!(d.keyword(), Keyword::Constant);
    assert_eq!(names(&d), ["e"]);
    assert_eq!(d.meaning(), Some("elementary-charge"));
    assert_eq!(d.text(), "constant e: elementary-charge");
    assert_eq!(
        canon(r"constant  k_{\mathrm{B}} :boltzmann "),
        r"constant k_{\mathrm{B}}: boltzmann"
    );
    assert_eq!(
        canon(r"constant \varepsilon_0: vacuum-permittivity"),
        r"constant \varepsilon_{0}: vacuum-permittivity"
    );
    assert_eq!(canon("constant mass: electron-mass"), "constant mass: electron-mass");
    // The meaning is read as written; whether it names a constant is the binder's.
    assert_eq!(
        decl("constant q: the elementary charge").meaning(),
        Some("the elementary charge")
    );
    // By fields, the meaning's range is in its own field.
    let Decl::Constant { meaning_src, .. } = parse_decl_fields("constant", "q", None, Some("  pi ")).unwrap() else {
        panic!("not a constant row")
    };
    assert_eq!((meaning_src.start, meaning_src.end), (2, 4));
    for (text, want) in [
        ("constant e", (Part::Meaning, "bad-constant")),
        ("constant e:  ", (Part::Meaning, "bad-constant")),
        ("constant e, q: elementary-charge", (Part::Main, "bad-constant")),
        ("constant e > 0: elementary-charge", (Part::Main, "bad-constant")),
        ("constant g = 9.81", (Part::Main, "bad-constant")),
        ("constant e': elementary-charge", (Part::Main, "bad-constant")),
        ("constant 2: pi", (Part::Main, "bad-name")),
        ("constant : pi", (Part::Main, "empty")),
    ] {
        assert_eq!(error(text), want, "{text}");
    }
    let e = parse_decl_fields("param", "a", None, Some("pi")).unwrap_err();
    assert_eq!((e.part, e.error.kind.class()), (Part::Meaning, "unexpected"));
    let e = parse_decl_fields("constant", "e", Some("e>0"), Some("pi")).unwrap_err();
    assert_eq!(e.part, Part::Where);
}

/// PAGE-FIX (live testing): `function` and `sequence` rows explain what to write, in plain sentences.
#[test]
fn plain_signature_messages() {
    let message = |text: &str| {
        parse_decl_text(text)
            .err()
            .unwrap_or_else(|| panic!("{text} should fail"))
            .error
            .kind
            .message()
    };
    assert_eq!(
        message("sequence a_n"),
        "A sequence is declared with its index in parentheses, \\(a(n)\\); in Math rows \\(a_n\\) reads as \\(a(n)\\)."
    );
    assert_eq!(
        message("function f"),
        "A function is declared with its variables in parentheses, \\(f(t)\\)."
    );
    assert_eq!(
        message("function f(x+1)=2"),
        "A function row declares the name and its variables, \\(f(t)\\); write its equation in a Math row."
    );
    assert_eq!(
        message("function f(x+1)"),
        "A function's variables are names, as in \\(f(t)\\)."
    );
    assert_eq!(
        message("sequence a(n+1)"),
        "A sequence's index is a name, as in \\(a(n)\\)."
    );
    assert_eq!(message("let x"), "A let row is name = value.");
    for text in ["sequence a_n", "function f", "function f(x+1)=2", "let x"] {
        assert!(!message(text).contains("Malformed"), "{text}");
    }
}
