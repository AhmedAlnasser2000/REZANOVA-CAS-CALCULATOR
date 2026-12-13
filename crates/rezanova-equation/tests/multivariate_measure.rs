// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2c: the measurements behind `Factoring.mv2`, `Factoring.mvn` and the cap (`docs/architecture/equation/w2-spec.md`
//! §6.4, decisions 22 and 26): the work and native time of every method setting on
//! - the polynomials the recorded runs meet at the three wiring points (collected by the profile's hooks, as
//!   `tests/profile.rs::profile_multivariate_shapes` does), those in two or more variables;
//! - the stress set: factorizations known by construction, dense products in 2–5 variables, the papers' examples,
//!   and Fateman's f·(f + 1).
//!
//! Every setting must give the same factorization (checked here too). Run on request, optimised:
//!
//! `cargo test --profile vectors -p rezanova-equation --features profile --test multivariate_measure -- --ignored --nocapture`
//!
//! `REZANOVA_MEASURE_REPORT` writes the report to a file. A measurement, not a test of results (the unit tests in
//! `factor_multivariate_tests.rs` check the factorizations).

#![cfg(feature = "profile")]

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::time::Instant;

use rezanova_bigint::BigInt;
use rezanova_contract::json::{Json, parse};
use rezanova_equation::core::algebra::factor::Factoring;
use rezanova_equation::core::algebra::factor_multivariate::{Bivariate, MvFactorization, Several, factor_zx};
use rezanova_equation::core::algebra::multivariate::{present, product, total_degree};
use rezanova_equation::core::algebra::multivariate_text::parse as text;
use rezanova_equation::core::algebra::recursive::{RPoly, from_terms, terms};
use rezanova_equation::core::execution::Ctx;
use rezanova_equation::core::profile;
use rezanova_equation::service::service::execute_equation;

/// The work budget of one factorization (the page's, 2·10¹⁰): a run past it is reported as stopped.
const BUDGET: u64 = 20_000_000_000;

const SETTINGS: [(Bivariate, Several); 4] = [
    (Bivariate::Lecerf, Several::Hybrid),
    (Bivariate::Lecerf, Several::Eez),
    (Bivariate::Eez, Several::Hybrid),
    (Bivariate::Eez, Several::Eez),
];

struct Case {
    group: &'static str,
    name: String,
    n: usize,
    f: RPoly,
}

/// One profile key (`[e₁, e₂, …]:num/den` terms joined by spaces) as an integer polynomial, denominators cleared.
fn from_key(key: &str) -> Option<(usize, RPoly)> {
    let mut list: Vec<(Vec<usize>, BigInt, BigInt)> = Vec::new();
    let mut rest = key.trim();
    while !rest.is_empty() {
        let open = rest.find('[')?;
        let close = rest.find(']')?;
        let exps: Vec<usize> = rest[open + 1..close]
            .split(',')
            .map(|s| s.trim().parse().ok())
            .collect::<Option<_>>()?;
        let after = &rest[close + 2..];
        let end = after.find(' ').unwrap_or(after.len());
        let (num, den) = after[..end].split_once('/')?;
        list.push((exps, num.parse().ok()?, den.parse().ok()?));
        rest = after[end..].trim_start();
    }
    let n = list.iter().map(|(e, _, _)| e.len()).max()?;
    // The least common multiple of the denominators.
    let mut l = BigInt::ONE;
    for (_, _, d) in &list {
        let g = gcd(&l, d);
        l = (&l * d).div_rem_trunc(&g).0;
    }
    let mut ctx = Ctx::unbounded();
    let t: Vec<(Vec<usize>, BigInt)> = list
        .into_iter()
        .map(|(mut e, num, den)| {
            e.resize(n, 0);
            (e, &num * &l.div_rem_trunc(&den).0)
        })
        .collect();
    Some((n, from_terms(&mut ctx, &t, n).ok()?))
}

fn gcd(a: &BigInt, b: &BigInt) -> BigInt {
    let (mut a, mut b) = (a.abs(), b.abs());
    while !b.is_zero() {
        let r = a.div_rem_trunc(&b).1;
        a = b;
        b = r;
    }
    a
}

/// The distinct polynomials in two or more variables met at the wiring points by the recorded runs.
fn profile_cases() -> Vec<Case> {
    let mut seen: BTreeMap<String, String> = BTreeMap::new();
    let mut note = |key: String, shapes: Vec<profile::ShapeRecord>| {
        for s in shapes {
            seen.entry(s.key.clone()).or_insert_with(|| format!("{}:{key}", s.site));
        }
    };
    for (name, text) in [
        ("base", include_str!("vectors/base.tsv")),
        ("polynomial", include_str!("vectors/polynomial.tsv")),
        ("responses", include_str!("vectors/responses.tsv")),
    ] {
        for line in text.lines().filter(|l| !l.is_empty()) {
            let _ = profile::take();
            let _ = rezanova_equation::harness::run_line(line);
            note(
                format!("{name}:{}", line.split('\t').next().unwrap_or("?")),
                profile::take().shapes,
            );
        }
    }
    let requests: BTreeMap<String, Json> = include_str!("../../../benchmarks/equation/requests.jsonl")
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let j = parse(l).expect("a request line is JSON");
            (j.get("id").and_then(Json::as_str).unwrap_or("").to_string(), j)
        })
        .collect();
    for line in include_str!("../../../benchmarks/equation/cases.jsonl")
        .lines()
        .filter(|l| !l.is_empty())
    {
        let case = parse(line).expect("a case line is JSON");
        let id = case.get("id").and_then(Json::as_str).unwrap_or("").to_string();
        // Parked and weekly cases are never run here (as in the profile).
        if case.get("parked").is_some() || case.get("lane").and_then(Json::as_str) == Some("weekly") {
            continue;
        }
        let Some(request) = requests.get(&id).and_then(|s| s.get("request")) else {
            continue;
        };
        let _ = profile::take();
        let _ = execute_equation(request, &mut |_| {});
        note(format!("benchmark:{id}"), profile::take().shapes);
    }
    let mut out = Vec::new();
    for (key, first) in seen {
        let Some((n, f)) = from_key(&key) else {
            continue;
        };
        if present(&f, n).len() >= 2 {
            out.push(Case {
                group: "profile",
                name: first,
                n,
                f,
            });
        }
    }
    out
}

/// A dense polynomial in n variables of total degree d with coefficients in [−9, 9] from a fixed generator.
fn dense(ctx: &mut Ctx, n: usize, d: usize, seed: &mut u64) -> RPoly {
    let mut list = Vec::new();
    let mut e = vec![0usize; n];
    loop {
        if e.iter().sum::<usize>() <= d {
            *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let c = ((*seed >> 33) % 19) as i64 - 9;
            if c != 0 {
                list.push((e.clone(), BigInt::from(c)));
            }
        }
        let mut i = 0;
        loop {
            if i == n {
                return from_terms(ctx, &list, n).expect("terms");
            }
            e[i] += 1;
            if e[i] <= d {
                break;
            }
            e[i] = 0;
            i += 1;
        }
    }
}

fn stress_cases() -> Vec<Case> {
    let mut c = Ctx::unbounded();
    let mut out = Vec::new();
    let mut add = |name: &str, n: usize, pieces: &[&str], c: &mut Ctx| {
        let fs: Vec<RPoly> = pieces.iter().map(|p| text(c, n, p)).collect();
        let f = product(c, &fs, n).expect("a product");
        out.push(Case {
            group: "stress",
            name: name.to_string(),
            n,
            f,
        });
    };
    add(
        "Lee 2x²y − x² + 6xy − 44y + 1",
        2,
        &["2*x^2*y - x^2 + 6*x*y - 44*y + 1"],
        &mut c,
    );
    add("Gao (y² − x)² − 2(x + 1)²", 2, &["(y^2 - x)^2 - 2*(x + 1)^2"], &mut c);
    add("(x + y)⁴ + 1", 2, &["(x + y)^4 + 1"], &mut c);
    add(
        "three bivariate factors",
        2,
        &["x^2 + x*y + y^3 + 1", "x^2 - x*y^2 + 3", "x*y^2 + y + 2*x^3 - 1"],
        &mut c,
    );
    add(
        "Wang-shape leading coefficient",
        3,
        &[
            "2*y*z*x^2 + (y + z)*x + 3",
            "2*z*(y + z)^2*(y - z)*x^3 + z*x^2 + y - 1",
            "x + y*z - 2",
        ],
        &mut c,
    );
    add(
        "three factors, 4 variables",
        4,
        &["x*y + z*w + 1", "x^2 - y*z + w^2 - 2", "x*w^2 + y^2*z - x + 3"],
        &mut c,
    );
    add(
        "Kaltofen gives up",
        3,
        &["(y + z)*x^2 + y*x + z - 1", "2*(y - z)*x + y^2 + 3"],
        &mut c,
    );
    add("(x + y + z)⁴ + 1", 3, &["(x + y + z)^4 + 1"], &mut c);
    let mut seed = 2026u64;
    for (n, d, k) in [(2, 8, 2), (2, 6, 3), (3, 4, 2), (3, 3, 3), (4, 3, 2), (5, 2, 2)] {
        let fs: Vec<RPoly> = (0..k).map(|_| dense(&mut c, n, d, &mut seed)).collect();
        let f = product(&mut c, &fs, n).expect("a product");
        out.push(Case {
            group: "stress",
            name: format!("dense: {k} factors, {n} variables, degree {d}"),
            n,
            f,
        });
    }
    let fateman = text(&mut c, 3, "((1 + x + y + z)^20 + 1)*((1 + x + y + z)^20 + 2)");
    out.push(Case {
        group: "stress",
        name: "Fateman f(f + 1), f = (1 + x + y + z)²⁰ + 1".into(),
        n: 3,
        f: fateman,
    });
    out
}

/// (work, milliseconds, the factorization or None when stopped).
fn run(case: &Case, s: (Bivariate, Several)) -> (u64, f64, Option<MvFactorization>) {
    let mut ctx = Ctx::new(BUDGET, u64::MAX);
    ctx.set_factoring(Factoring {
        mv2: s.0,
        mvn: s.1,
        ..Factoring::default()
    });
    let t0 = Instant::now();
    let r = factor_zx(&mut ctx, &case.f, case.n).ok();
    (ctx.usage().0, t0.elapsed().as_secs_f64() * 1000.0, r)
}

#[test]
#[ignore = "a measurement, run on request"]
fn measure_multivariate_methods() {
    let mut cases = stress_cases();
    cases.extend(profile_cases());
    let mut out = String::from("# W2c measurement: the method settings\n\n");
    let _ = writeln!(
        out,
        "Work units and native milliseconds per setting (bivariate method / several-variable method). \"stopped\" is \
         past the page's budget (2·10¹⁰).\n\n| Group | Case | Vars | Total degree | Terms | Factors | Lecerf/Hybrid | \
         Lecerf/EEZ | EEZ/Hybrid | EEZ/EEZ |\n| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |"
    );
    let mut totals: BTreeMap<&str, [u64; 4]> = BTreeMap::new();
    let mut maxima: BTreeMap<&str, [u64; 4]> = BTreeMap::new();
    for case in &cases {
        let mut cells = Vec::new();
        let mut first: Option<MvFactorization> = None;
        let mut factors = String::from("stopped");
        for (i, s) in SETTINGS.iter().enumerate() {
            let (work, ms, r) = run(case, *s);
            totals.entry(case.group).or_default()[i] += work;
            let m = &mut maxima.entry(case.group).or_default()[i];
            *m = (*m).max(work);
            match r {
                Some(r) => {
                    factors = r.factors.iter().map(|(_, m)| m).sum::<u64>().to_string();
                    if let Some(f) = &first {
                        assert_eq!(f, &r, "settings disagree on {}", case.name);
                    } else {
                        first = Some(r);
                    }
                    cells.push(format!("{work} / {ms:.1}"));
                }
                None => cells.push(format!("stopped / {ms:.1}")),
            }
        }
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} | {} |",
            case.group,
            case.name.replace('|', "/"),
            present(&case.f, case.n).len(),
            total_degree(&case.f, case.n),
            terms(&case.f, case.n).len(),
            factors,
            cells.join(" | ")
        );
        eprintln!("{} {}: {}", case.group, case.name, cells.join(", "));
    }
    let _ = writeln!(
        out,
        "\n## Totals and maxima of work\n\n| Group | Statistic | Lecerf/Hybrid | Lecerf/EEZ | EEZ/Hybrid | EEZ/EEZ |\n| --- | --- | --- | --- | --- | --- |"
    );
    for (g, t) in &totals {
        let _ = writeln!(out, "| {g} | total | {} | {} | {} | {} |", t[0], t[1], t[2], t[3]);
        let m = maxima[g];
        let _ = writeln!(out, "| {g} | largest | {} | {} | {} | {} |", m[0], m[1], m[2], m[3]);
    }
    println!("{out}");
    if let Ok(path) = std::env::var("REZANOVA_MEASURE_REPORT") {
        std::fs::write(path, &out).expect("the report is written");
    }
}
