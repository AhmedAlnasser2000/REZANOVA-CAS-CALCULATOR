// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Sweeps with a fixed xorshift seed (our own generator, no crates):
//! - token soup: random fragments must read or give a typed error with a valid span, never panic, and whatever reads
//!   must survive the round trip;
//! - a small grammar of valid rows: every generated row must read and survive the round trip;
//! - declaration rows from random fragments: never panic, and whatever reads survives its round trip;
//! - binding (part 4b-1): the soup, the generated rows (some under declarations) and the declaration soup bind
//!   without panicking, with every range inside its row and every fix applying cleanly;
//! - nesting at [`MAX_DEPTH`] reads, prints, binds and dumps on a small stack.

mod common;

use common::{check_bound, round_trip, rows};
use rezanova_input::bind::dump::dump;
use rezanova_input::bind::{RowInput, bind};
use rezanova_input::contract::{bound_json, json};
use rezanova_input::decl::{parse_decl_fields, parse_decl_text};
use rezanova_input::{ErrorKind, MAX_DEPTH, parse_math, print};

/// Binds rows, checks every range and fix, and checks that the contract reads back.
fn checked(input: &[RowInput]) {
    let bound = bind(input);
    check_bound(input, &bound);
    let doc = bound_json(input, &bound);
    if let Err(e) = json::parse_bounded(&doc, 1 << 10) {
        panic!("{input:?}: the contract does not read back: {e}");
    }
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.below(items.len())]
    }
}

const FRAGMENTS: &[&str] = &[
    "x",
    "y",
    "2",
    "0.5",
    "+",
    "-",
    "=",
    "<",
    "\\le",
    ",",
    ";",
    ":",
    "\\mid",
    "(",
    ")",
    "[",
    "]",
    "{",
    "}",
    "{}",
    "|",
    "\\vert",
    "\\|",
    "^",
    "_",
    "'",
    "!",
    "\\%",
    "^{\\circ}",
    "^{\\prime}",
    "\\frac",
    "\\sqrt",
    "\\sqrt[3]",
    "\\left(",
    "\\right)",
    "\\left.",
    "\\right|",
    "\\left|",
    "\\lvert",
    "\\rvert",
    "\\{",
    "\\}",
    "\\sin",
    "\\pi",
    "\\alpha",
    "\\mathrm{e}",
    "\\mathrm{",
    "\\operatorname{Re}",
    "\\text{a b}",
    "@m",
    "@",
    "\\sum",
    "\\int",
    "\\lim",
    "\\forall",
    "\\lnot",
    "\\land",
    "\\cdot",
    "\\times",
    "/",
    "\\pm",
    "\\htmlData{unit=m}{\\mathrm{m}}",
    "\\htmlData{unc=std}{\\pm}",
    "\\htmlData{sym=k}{k}",
    "\\htmlData{",
    "\\placeholder{}",
    "\\binom",
    "\\overline",
    "\\to",
    "\\in",
    "\\mathbb{R}",
    "\\quad",
    "\\,",
    " ",
    "~",
    "\\begin{cases}",
    "\\unknown",
    "é",
    "\\",
    "\\R",
    "\\exponentialE",
    "\\colon",
];

#[test]
fn token_soup_never_panics() {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let (mut read, mut failed) = (0, 0);
    for _ in 0..20_000 {
        let n = 1 + rng.below(10);
        let src: String = (0..n).map(|_| rng.pick(FRAGMENTS)).collect();
        match parse_math(&src) {
            Ok(_) => {
                round_trip(&src);
                let input = [RowInput::Math(src.clone())];
                checked(&input);
                read += 1;
            }
            Err(e) => {
                assert!(e.start <= e.end && e.end <= src.len(), "{src:?}: {e:?}");
                assert!(
                    src.is_char_boundary(e.start) && src.is_char_boundary(e.end),
                    "{src:?}: {e:?}"
                );
                assert!(!e.kind.message().is_empty());
                failed += 1;
            }
        }
    }
    println!("token soup: {read} read, {failed} typed errors");
    assert!(read > 500, "the soup should read sometimes ({read})");
}

/// A small grammar of valid rows.
struct Gen(Rng);

impl Gen {
    fn expr(&mut self, depth: u32) -> String {
        let mut out = self.term(depth);
        for _ in 0..self.0.below(if depth > 1 { 2 } else { 3 }) {
            out.push(' ');
            out.push_str(self.0.pick(&[
                "+",
                "-",
                "\\cdot",
                "\\times",
                "/",
                "=",
                "<",
                "\\le",
                ">",
                "\\ne",
                "\\in",
                "\\cup",
                "\\land",
                "\\lor",
                "\\implies",
                ",",
                ";",
                "\\pm",
                "\\mid",
                "\\to",
                "\\htmlData{unc=std}{\\pm}",
                "\\htmlData{unc=exp,k=2}{\\pm}",
            ]));
            out.push(' ');
            out.push_str(&self.term(depth));
        }
        out
    }

    fn term(&mut self, depth: u32) -> String {
        let mut out = String::from(self.0.pick(&["", "", "", "-", "+", "\\pm "]));
        let n = 1 + self.0.below(if depth > 1 { 2 } else { 3 });
        for i in 0..n {
            if i > 0 {
                out.push(' ');
            }
            if i == n - 1 && depth > 0 && self.0.below(8) == 0 {
                let op = self.0.pick(&["\\sum", "\\prod", "\\int", "\\lim"]);
                out.push_str(&format!(
                    "{op}_{{{}}}^{{{}}} {}",
                    self.expr(depth - 1),
                    self.expr(depth - 1),
                    self.item(depth - 1)
                ));
            } else {
                out.push_str(&self.item(depth));
            }
        }
        out
    }

    fn item(&mut self, depth: u32) -> String {
        let leaf = |g: &mut Gen| -> String {
            g.0.pick(&[
                "x",
                "y",
                "k",
                "2",
                "10",
                "0.50",
                "\\alpha",
                "\\pi",
                "\\infty",
                "\\sin",
                "\\log_{2}",
                "\\mathrm{e}",
                "\\mathit{mass}",
                "\\operatorname{Re}",
                "@mass",
                "\\text{if }",
                "\\mathbb{R}",
                "\\htmlData{unit=km}{\\mathrm{km}}",
                "\\htmlData{sym=elementary-charge}{e}",
                "\\placeholder{}",
                "30^{\\circ}15'",
                "x'",
                "y''",
                "{}_{2}F_{1}",
                "\\partial",
                "\\mathrm{d}",
                // Part 4b-2a's notations.
                "\\dot{x}",
                "\\frac{dy}{dx}",
                "\\frac{d}{dx}",
                "\\frac{\\partial u}{\\partial x}",
                "a_{n+1}",
                "\\partial_x",
                "\\nabla",
                "D^{\\alpha}",
                "f^{(2)}",
                "\\sin^{-1}",
                "\\sin^{2}",
                "y'(0)",
                // Part 4b-2b's notations.
                "x^2^{\\circ}",
                "5^{\\circ}",
                "\\cos(45)",
                "|a|b|c|",
                "\\phi",
                "\\varphi",
                "X",
                "z^{*}",
                "a^{+}",
                "\\iint f dx dy",
                "\\oint h dz",
                "\\text{or}",
                "\\displaystyle x",
                "\\mathbb{P}",
                "\\left(x\\right.",
            ])
            .into()
        };
        if depth == 0 {
            return leaf(self);
        }
        let d = depth - 1;
        match self.0.below(16) {
            0 => format!("({})", self.expr(d)),
            1 => format!("\\left[{}\\right)", self.expr(d)),
            2 => format!("\\frac{{{}}}{{{}}}", self.expr(d), self.expr(d)),
            3 => format!("\\sqrt{{{}}}", self.expr(d)),
            4 => format!("\\sqrt[{}]{{{}}}", self.item(d), self.expr(d)),
            5 => format!("{}^{{{}}}", self.0.pick(&["x", "e", "\\alpha", "f"]), self.expr(d)),
            6 => format!("{}_{{{}}}", self.0.pick(&["a", "x", "W"]), self.expr(d)),
            7 => format!("\\lvert {}\\rvert", self.expr(d)),
            8 => format!("\\left|{}\\right|", self.expr(d)),
            9 => format!("({})^{{\\circ}}", self.expr(d)),
            10 => format!("\\left\\{{{}\\right\\}}", self.expr(d)),
            11 => format!("\\binom{{{}}}{{{}}}", self.expr(d), self.expr(d)),
            12 => format!("\\overline{{{}}}", self.item(d)),
            13 => format!("{}!", self.item(d)),
            14 => format!("{{{}}}", self.expr(d)),
            _ => leaf(self),
        }
    }
}

#[test]
fn generated_rows_read_and_round_trip() {
    let mut g = Gen(Rng(0xD1B5_4A32_D192_ED03));
    for i in 0..6_000 {
        let mut src = g.expr(1 + (i % 3) as u32);
        if i % 7 == 0 {
            src = format!("\\forall x\\in {} : {src}", g.item(1));
        }
        if let Err(e) = parse_math(&src) {
            panic!("generated row does not read: {src:?}: {e:?}");
        }
        round_trip(&src);
    }
}

/// Generated rows bind alone and under declarations of the names they use, with every range and fix checked.
#[test]
fn generated_rows_bind() {
    const DECLS: &[&[&str]] = &[
        &[],
        &["!param k > 0"],
        &["!var x, y"],
        &["!function f(x)", "!sequence a(n)"],
        &["!let c = 2", "!param mass"],
        &["!index k \\in \\mathbb{Z}", "!param W"],
        &["!function y(t)", "!var d"],
        &[
            "!sequence F(n \\in \\mathbb{N}_0)",
            "!matrix A \\in \\mathbb{R}^{2\\times 2}",
        ],
        &["!constant e: elementary-charge", "!constant j: imaginary-i"],
        &["!constant x: pi", "!param e"],
    ];
    let mut g = Gen(Rng(0x5851_F42D_4C95_7F2D));
    for i in 0..2_000 {
        let src = g.expr(1 + (i % 2) as u32);
        let mut spec: Vec<&str> = DECLS[i % DECLS.len()].to_vec();
        spec.push(&src);
        let input = rows(&spec);
        checked(&input);
    }
}

#[test]
fn declaration_soup_never_panics() {
    let mut rng = Rng(0x2545_F491_4F6C_DD1D);
    let keywords = [
        "let", "var", "param", "function", "sequence", "index", "matrix", "field", "constant", "nope",
    ];
    let meanings = ["elementary-charge", "pi", "name", "reals", "zz", "é-charge", ""];
    let parts = [
        "x",
        "y",
        "f(t)",
        "u(x,t)",
        ",",
        "=",
        ">",
        "0",
        "\\in",
        "\\mathbb{R}",
        "\\mathbb{N}_0",
        "\\mathbb{N}",
        "^{2}",
        "\\times",
        ":",
        "\\to",
        "[\\text{kind: torque}]",
        "[\\htmlData{unit=m}{\\mathrm{m}}]",
        "\\colon",
        "(",
        ")",
        "n",
        "mass",
        "'",
        "_{1}",
        "\\mathbb{Z}",
    ];
    let mut read = 0;
    for i in 0..15_000 {
        let kw = keywords[rng.below(keywords.len())];
        let main: String = (0..1 + rng.below(7)).map(|_| parts[rng.below(parts.len())]).collect();
        let where_field = if rng.below(3) == 0 { Some("a<b,c>0") } else { None };
        let meaning = (kw == "constant").then(|| meanings[rng.below(meanings.len())]);
        if let Ok(d) = parse_decl_fields(kw, &main, where_field, meaning) {
            read += 1;
            assert_eq!(parse_decl_text(&d.text()).as_ref(), Ok(&d), "{kw} {main}");
        }
        // Binding (every third row): any declaration row, readable or not, beside a math row that uses its names.
        if i % 3 != 0 {
            continue;
        }
        let where_field = where_field.map(String::from);
        let input = [
            RowInput::Decl {
                keyword: kw.into(),
                main: main.clone(),
                where_field,
                meaning: meaning.map(String::from),
            },
            RowInput::Math("mass\\,x+f(t)+u(x,t)+n=y".into()),
        ];
        checked(&input);
    }
    assert!(read > 100, "the declaration soup should read sometimes ({read})");
}

/// Every kind of nesting reads, prints, binds, dumps and drops at [`MAX_DEPTH`] levels on a 1 MiB stack when
/// optimised (as the shipped WebAssembly build is) and a 2 MiB stack unoptimised, and one level more is the typed
/// error, never a stack overflow.
#[test]
fn nesting_is_bounded_and_fits_a_small_stack() {
    type Make = fn(usize) -> String;
    let kinds: [(&str, Make); 8] = [
        ("brackets", |n| "(".repeat(n) + "x" + &")".repeat(n)),
        ("sized", |n| "\\left(".repeat(n) + "x" + &"\\right)".repeat(n)),
        ("fractions", |n| "\\frac{".repeat(n) + "x" + &"}{2}".repeat(n)),
        ("signs", |n| "-".repeat(n) + "x"),
        ("superscripts", |n| "x^{".repeat(n) + "2" + &"}".repeat(n)),
        ("factorials", |n| String::from("x") + &"!".repeat(n)),
        ("negations", |n| "\\lnot ".repeat(n) + "P"),
        ("sums", |n| "\\sum_{k}".repeat(n) + "a"),
    ];
    for (name, make) in kinds {
        let fits = make(MAX_DEPTH as usize);
        let deeper = make(MAX_DEPTH as usize + 1);
        let outcome = std::thread::Builder::new()
            .stack_size(if cfg!(debug_assertions) { 2 << 20 } else { 1 << 20 })
            .spawn(move || {
                let tree = parse_math(&fits).map_err(|e| format!("{name} at the limit: {e:?}"))?;
                let printed = print(&tree);
                let again = parse_math(&printed).map_err(|e| format!("{name} printed: {e:?}"))?;
                if again != tree {
                    return Err(format!("{name}: the round trip changed the tree"));
                }
                let input = [RowInput::Math(fits.clone())];
                let bound = bind(&input);
                if json::parse_bounded(&bound_json(&input, &bound), 1 << 10).is_err() {
                    return Err(format!("{name}: the contract does not read back"));
                }
                if dump(&bound).is_empty() {
                    return Err(format!("{name}: no dump"));
                }
                check_bound(&input, &bound);
                match parse_math(&deeper) {
                    Err(e) if e.kind == ErrorKind::TooDeep => Ok(()),
                    other => Err(format!("{name} past the limit: {other:?}")),
                }
            })
            .expect("thread")
            .join()
            .expect("no stack overflow");
        assert_eq!(outcome, Ok(()));
    }
}

/// Derivatives nested to [`MAX_DEPTH`] levels (d/dx of d/dx of …, primes on brackets, ∂_x of ∂_x of …) bind and dump
/// on the small stacks, since the binder's derivative paths recurse through their own frames.
#[test]
fn derivative_nesting_binds_on_a_small_stack() {
    type Make = fn(usize) -> String;
    let kinds: [(&str, Make); 3] = [
        ("d/dx", |n| "\\frac{d}{dx}(".repeat(n) + "x" + &")".repeat(n)),
        ("primes on brackets", |n| "(".repeat(n) + "x" + &")'".repeat(n)),
        ("partials", |n| "\\partial_x(".repeat(n) + "u" + &")".repeat(n)),
    ];
    for (name, make) in kinds {
        // The fraction's own arguments sit one level below its bracket, so d/dx nests one level less.
        let row = make(MAX_DEPTH as usize - 1);
        let outcome = std::thread::Builder::new()
            .stack_size(if cfg!(debug_assertions) { 2 << 20 } else { 1 << 20 })
            .spawn(move || {
                parse_math(&row).map_err(|e| format!("{name}: {e:?}"))?;
                let input = [RowInput::Math(row)];
                let bound = bind(&input);
                if json::parse_bounded(&bound_json(&input, &bound), 1 << 10).is_err() {
                    return Err(format!("{name}: the contract does not read back"));
                }
                if dump(&bound).is_empty() {
                    return Err(format!("{name}: no dump"));
                }
                Ok(())
            })
            .expect("thread")
            .join()
            .expect("no stack overflow");
        assert_eq!(outcome, Ok(()));
    }
}
