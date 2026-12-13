// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `constant` rows (W0A-8 CONSTANT1; user decisions 2026-12-03 after an outside review): any name may take any
//! mathematical or physical constant; the checks for one constant under two names, the e-power trap and the quiet
//! notes; the meaning menu's problem scope; every fix and switch checked by binding its rows again.

mod common;

use common::{check_bound, rows};
use rezanova_input::bind::{Bound, Field, Level, Origin, Reading, RowInput, Rule, SymKind, apply, bind};

fn bound(spec: &[&str]) -> (Vec<RowInput>, Bound) {
    let input = rows(spec);
    let b = bind(&input);
    check_bound(&input, &b);
    (input, b)
}

/// The diagnostics as (rule, level, row).
fn diags(b: &Bound) -> Vec<(&'static str, Level, usize)> {
    b.diagnostics.iter().map(|d| (d.rule.id(), d.level, d.at.row)).collect()
}

fn titles(fixes: &[rezanova_input::bind::Fix]) -> Vec<&str> {
    fixes.iter().map(|f| f.title.as_str()).collect()
}

fn reading(b: &Bound, rule: Rule, row: usize) -> Vec<&Reading> {
    b.readings
        .iter()
        .filter(|r| r.rule == rule && r.at.row == row)
        .collect()
}

/// The symbol a name stands for.
fn symbol<'a>(b: &'a Bound, display: &str) -> &'a rezanova_input::bind::Symbol {
    b.symbols
        .iter()
        .find(|s| s.display == display)
        .unwrap_or_else(|| panic!("no symbol shown as {display}"))
}

/// Electrical engineering: j is the imaginary unit, so a plain i is one constant under two names, with the fixes
/// that write j or make i a name; `var i` clears it.
#[test]
fn j_for_the_imaginary_unit() {
    let (input, b) = bound(&["!constant j: imaginary-i", r"Z=R+j\omega L", "V=iZ"]);
    let j = symbol(&b, "j");
    assert_eq!(j.kind, SymKind::Constant("imaginary-i"));
    assert_eq!(j.origin, Origin::Declared { row: 0 });
    assert!(!j.target);
    assert_eq!(diags(&b), [("constant-two-names", Level::Warning, 2)]);
    let d = &b.diagnostics[0];
    assert_eq!(
        d.message,
        "the imaginary unit is both \\(j\\) (row 1) and \\(i\\) here: one constant under two names."
    );
    assert_eq!(
        titles(&d.fixes),
        [
            "write \\(j\\)",
            "make \\(i\\) a plain name: adds the row var \\(i\\)",
            "make \\(i\\) a parameter: adds the row param \\(i\\)"
        ]
    );
    let fixed = bind(&apply(&input, &d.fixes[1]));
    assert!(fixed.diagnostics.iter().all(|d| d.rule != Rule::ConstantTwoNames));
}

/// The diode equation with q and k: nothing to report; e stays Euler's number.
#[test]
fn diode_with_q() {
    let (_, b) = bound(&[
        "!constant q: elementary-charge",
        "!constant k: boltzmann",
        r"I=I_s\left(e^{qV/(kT)}-1\right)",
    ]);
    assert_eq!(diags(&b), []);
    assert_eq!(symbol(&b, "q").kind, SymKind::Constant("elementary-charge"));
    assert_eq!(symbol(&b, "k").kind, SymKind::Constant("boltzmann"));
    assert_eq!(symbol(&b, r"\mathrm{e}").kind, SymKind::Constant("euler-e"));
    let q = reading(&b, Rule::DeclaredMeaning, 2);
    assert_eq!(
        q.iter().map(|r| r.text.as_str()).collect::<Vec<_>>(),
        [
            "\\(q\\) · the elementary charge · row 1",
            "\\(k\\) · Boltzmann's constant · row 2"
        ]
    );
}

/// The diode equation with e: the row turns the exponential's e into the charge too, so it warns there, with the
/// fixes that mark it Euler's number or rename the constant to q; e² never warns (Coulomb's law).
#[test]
fn diode_with_e_and_coulomb() {
    let (input, b) = bound(&[
        "!constant e: elementary-charge",
        "!constant k: boltzmann",
        r"I=I_s\left(e^{eV/(kT)}-1\right)",
    ]);
    assert_eq!(
        diags(&b),
        [("constant-shadows", Level::Hint, 0), ("e-power", Level::Warning, 2)]
    );
    let d = &b.diagnostics[1];
    assert_eq!(
        d.message,
        "\\(e\\) here means the elementary charge (row 1), not Euler's number."
    );
    assert_eq!((d.at.start, d.at.end), (11, 12));
    assert_eq!(
        titles(&d.fixes),
        [
            "make this \\(e\\) Euler's number",
            "rename the constant to \\(q\\), so \\(e^{…}\\) is Euler's number"
        ]
    );
    let marked = apply(&input, &d.fixes[0]);
    assert_eq!(
        marked[2],
        RowInput::Math(r"I=I_s\left(\mathrm{e}^{eV/(kT)}-1\right)".into())
    );
    let renamed = apply(&input, &d.fixes[1]);
    assert_eq!(renamed[0], rows(&["!constant q: elementary-charge"])[0]);
    assert_eq!(renamed[2], RowInput::Math(r"I=I_s\left(e^{qV/(kT)}-1\right)".into()));
    assert_eq!(diags(&bind(&renamed)), []);

    let (_, coulomb) = bound(&["!constant e: elementary-charge", r"F=k\cdot e^2/r^2", r"1-e^{2}=0"]);
    assert_eq!(diags(&coulomb), [("constant-shadows", Level::Hint, 0)]);
    assert_eq!(
        coulomb.diagnostics[0].message,
        r"\(e\) is the elementary charge in every row, not Euler's number; write \(\mathrm{e}\) for Euler's number where you need it."
    );
}

/// A declared e or a parameter e raised to a letter power warns too; a constant row may come after its uses.
#[test]
fn e_power_on_declared_names_and_order() {
    let (_, b) = bound(&["!param e", "y=e^{x}", "z=e^2"]);
    let powers: Vec<_> = b.diagnostics.iter().filter(|d| d.rule == Rule::EPower).collect();
    assert_eq!(powers.len(), 1);
    assert_eq!(powers[0].at.row, 1);
    assert_eq!(
        powers[0].message,
        "\\(e\\) here means the parameter declared (row 1), not Euler's number."
    );
    assert_eq!(titles(&powers[0].fixes), ["make this \\(e\\) Euler's number"]);
    // The row is read in any order.
    let (_, later) = bound(&["F=q E", "!constant q: elementary-charge"]);
    assert_eq!(symbol(&later, "q").kind, SymKind::Constant("elementary-charge"));
}

/// Any name may take any constant: an unusual pair is a quiet note, and the name is never a target or free.
#[test]
fn unusual_symbol() {
    let (_, b) = bound(&["!constant x: pi", "A=x r^2"]);
    assert_eq!(diags(&b), [("unusual-symbol", Level::Hint, 0)]);
    assert_eq!(
        b.diagnostics[0].message,
        r"\(x\) is an unusual symbol for pi (usually \(\pi\))."
    );
    let x = b.symbols.iter().position(|s| s.display == "x").unwrap();
    assert!(!b.free_names().iter().any(|id| id.0 as usize == x));
    assert!(b.targets().is_empty());
    // Conventional symbols with subscripts: no note.
    let (_, kb) = bound(&[r"!constant k_{\mathrm{B}}: boltzmann", r"E=k_{\mathrm{B}}T"]);
    assert_eq!(diags(&kb), []);
}

/// One constant under two names: a row and a token, and two rows.
#[test]
fn one_constant_under_two_names() {
    let (input, b) = bound(&[
        "!constant q: elementary-charge",
        r"F=\htmlData{sym=elementary-charge}{e}E+qE",
    ]);
    assert_eq!(diags(&b), [("constant-two-names", Level::Warning, 1)]);
    assert_eq!(titles(&b.diagnostics[0].fixes), ["write \\(q\\)"]);
    let fixed = apply(&input, &b.diagnostics[0].fixes[0]);
    assert_eq!(fixed[1], RowInput::Math("F=qE+qE".into()));

    let (input, b) = bound(&[
        "!constant q: elementary-charge",
        "!constant q_e: elementary-charge",
        "F=q_e E",
    ]);
    assert_eq!(diags(&b), [("constant-two-names", Level::Warning, 1)]);
    let d = &b.diagnostics[0];
    assert_eq!(
        d.message,
        "the elementary charge is already \\(q\\) (row 1): one constant under two names."
    );
    let fixed = apply(&input, &d.fixes[0]);
    assert_eq!(fixed, rows(&["!constant q: elementary-charge", "F=q E"]));
}

/// The same row twice is a warning; another meaning for the name, or `param` beside `constant`, is declared twice.
#[test]
fn conflicts() {
    let (_, b) = bound(&[
        "!constant e: elementary-charge",
        "!constant e: elementary-charge",
        "F=eE",
    ]);
    assert!(diags(&b).contains(&("duplicate-constant", Level::Warning, 1)));
    let (_, b) = bound(&["!constant e: elementary-charge", "!constant e: pi"]);
    assert!(diags(&b).contains(&("redeclared", Level::Error, 1)));
    let (_, b) = bound(&["!constant e: elementary-charge", "!param e"]);
    assert!(diags(&b).contains(&("redeclared", Level::Error, 1)));
    let (_, b) = bound(&["!param e", "!constant e: elementary-charge"]);
    assert!(diags(&b).contains(&("redeclared", Level::Error, 1)));
}

/// A meaning that is not a constant (a plain name, a set, infinity) or that the registry does not know: an error on
/// the meaning field, with the closest constants as fixes.
#[test]
fn meanings_a_constant_row_refuses() {
    let (_, b) = bound(&["!constant e: name"]);
    assert_eq!(diags(&b), [("not-a-constant", Level::Error, 0)]);
    assert_eq!(b.diagnostics[0].at.field, Field::Meaning);
    assert_eq!(
        titles(&b.diagnostics[0].fixes),
        [
            "make \\(e\\) a plain name: the row becomes var \\(e\\)",
            "make \\(e\\) a plain name: the row becomes param \\(e\\)"
        ]
    );
    for spec in ["!constant K: reals", "!constant x: infinity"] {
        let (_, b) = bound(&[spec]);
        assert_eq!(diags(&b), [("not-a-constant", Level::Error, 0)], "{spec}");
    }
    let (input, b) = bound(&["!constant e: elemntary-charge", "F=eE"]);
    assert_eq!(diags(&b), [("unknown-meaning", Level::Error, 0)]);
    let d = &b.diagnostics[0];
    assert_eq!((d.at.field, d.at.start, d.at.end), (Field::Meaning, 0, 16));
    assert_eq!(titles(&d.fixes), ["the elementary charge (elementary-charge)"]);
    assert_eq!(
        apply(&input, &d.fixes[0])[0],
        rows(&["!constant e: elementary-charge"])[0]
    );
    let (_, b) = bound(&["!constant e: The elementary charge"]);
    assert_eq!(
        titles(&b.diagnostics[0].fixes),
        ["the elementary charge (elementary-charge)"]
    );
}

/// The meaning menu: a default e offers the problem scope as a `constant` row; a declared e offers Euler's number
/// for one occurrence.
#[test]
fn meaning_menu_scopes() {
    let (input, b) = bound(&[r"F=k\cdot e^2"]);
    let e = reading(&b, Rule::DefaultMeaning, 0);
    let scope = e[0]
        .switches
        .iter()
        .find(|s| s.title == "the elementary charge (every \\(e\\) in the problem)")
        .expect("the problem scope");
    let declared = apply(&input, scope);
    assert_eq!(declared[1], rows(&["!constant e: elementary-charge"])[0]);
    let after = bind(&declared);
    assert!(reading(&after, Rule::DefaultMeaning, 0).is_empty());
    let menu = reading(&after, Rule::DeclaredMeaning, 0);
    assert_eq!(menu[0].text, "\\(e\\) · the elementary charge · row 2");
    assert_eq!(titles(&menu[0].switches), ["Euler's number (this occurrence)"]);
    assert_eq!(
        apply(&declared, &menu[0].switches[0])[0],
        RowInput::Math(r"F=k\cdot \mathrm{e}^2".into())
    );
}
