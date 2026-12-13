// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The meaning registry (spec §15; user decision 2026-12-03: the spec's set plus named constants without values).
//! A meaning is stored in its token (`\htmlData{sym=<id>}{…}`). Function meanings are the built-in registry's ids;
//! the entries here are constants, sets and the plain name. Values come with the units wave.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// What a meaning is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeaningKind {
    /// A mathematical constant (upright when shown, ISO 80000-2).
    MathConstant,
    /// A physical constant: exact by the 2019 SI definitions, or measured (CODATA).
    PhysicalConstant {
        /// Whether its value is exact.
        exact: bool,
    },
    /// A number set.
    Set,
    /// A plain name: the letter means nothing but itself.
    Name,
}

/// A meaning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Meaning {
    /// The id stored in tokens and `constant` rows. Ids are permanent: new ones are added, none is renamed.
    pub id: &'static str,
    /// What it is.
    pub kind: MeaningKind,
    /// Its name.
    pub name: &'static str,
    /// Its own symbol (LaTeX), used when answers must not print two different objects alike (k_B).
    pub symbol: &'static str,
    /// Its conventional symbols, in the plain form of [`plain_symbol`] (W0A-8: they order the suggestions and
    /// decide the unusual-symbol hint; any name may still take any constant).
    pub symbols: &'static [&'static str],
}

const fn m(
    id: &'static str,
    kind: MeaningKind,
    name: &'static str,
    symbol: &'static str,
    symbols: &'static [&'static str],
) -> Meaning {
    Meaning {
        id,
        kind,
        name,
        symbol,
        symbols,
    }
}

const EXACT: MeaningKind = MeaningKind::PhysicalConstant { exact: true };
const MEASURED: MeaningKind = MeaningKind::PhysicalConstant { exact: false };
const MATH: MeaningKind = MeaningKind::MathConstant;
const SET: MeaningKind = MeaningKind::Set;

/// The registry. Conventional symbols follow ISO 80000-2 (i and j for the imaginary unit), the SI Brochure and
/// CODATA's symbols (c and c₀, N_A and L), and common use (q and q_e for the elementary charge, k and k_B).
pub const MEANINGS: &[Meaning] = &[
    m("euler-e", MATH, "Euler's number", "\\mathrm{e}", &["e"]),
    m("imaginary-i", MATH, "the imaginary unit", "\\mathrm{i}", &["i", "j"]),
    m("pi", MATH, "pi", "\\pi", &["\\pi"]),
    m("infinity", MATH, "infinity", "\\infty", &[]),
    m(
        "elementary-charge",
        EXACT,
        "the elementary charge",
        "e",
        &["e", "q", "q_e"],
    ),
    m(
        "boltzmann",
        EXACT,
        "Boltzmann's constant",
        "k_{\\mathrm{B}}",
        &["k", "k_B"],
    ),
    m("speed-of-light", EXACT, "the speed of light", "c", &["c", "c_0"]),
    m("planck", EXACT, "Planck's constant", "h", &["h"]),
    m(
        "reduced-planck",
        EXACT,
        "the reduced Planck constant",
        "\\hbar",
        &["\\hbar"],
    ),
    m(
        "avogadro",
        EXACT,
        "Avogadro's constant",
        "N_{\\mathrm{A}}",
        &["N_A", "L"],
    ),
    m("gas-constant", EXACT, "the molar gas constant", "R", &["R"]),
    m("faraday", EXACT, "Faraday's constant", "F", &["F"]),
    m("gravitational", MEASURED, "the gravitational constant", "G", &["G"]),
    m(
        "electron-mass",
        MEASURED,
        "the electron mass",
        "m_{\\mathrm{e}}",
        &["m_e"],
    ),
    m(
        "vacuum-permittivity",
        MEASURED,
        "the vacuum permittivity",
        "\\varepsilon_{0}",
        &["\\varepsilon_0", "\\epsilon_0"],
    ),
    m(
        "vacuum-permeability",
        MEASURED,
        "the vacuum permeability",
        "\\mu_{0}",
        &["\\mu_0"],
    ),
    m("reals", SET, "the real numbers", "\\mathbb{R}", &[]),
    m("complexes", SET, "the complex numbers", "\\mathbb{C}", &[]),
    m("rationals", SET, "the rational numbers", "\\mathbb{Q}", &[]),
    m("integers", SET, "the integers", "\\mathbb{Z}", &[]),
    m("naturals-0", SET, "the natural numbers from 0", "\\mathbb{N}_{0}", &[]),
    m(
        "naturals-1",
        SET,
        "the natural numbers from 1",
        "\\mathbb{N}_{\\ge1}",
        &[],
    ),
    m("empty-set", SET, "the empty set", "\\emptyset", &[]),
    m("name", MeaningKind::Name, "a plain name", "", &[]),
];

/// The meaning with this id.
pub fn by_id(id: &str) -> Option<&'static Meaning> {
    MEANINGS.iter().find(|m| m.id == id)
}

/// Whether a `constant` row may take this meaning: mathematical and physical constants, never infinity (not a
/// number to compute with), a number set or a plain name (W0A-8, user decision 2026-12-03).
pub fn accepts_constant(m: &Meaning) -> bool {
    matches!(m.kind, MeaningKind::MathConstant | MeaningKind::PhysicalConstant { .. }) && m.id != "infinity"
}

/// A symbol's plain form, for comparing with conventional symbols: style wrappers, braces and spaces dropped
/// (`k_{\mathrm{B}}` → `k_B`, `\varepsilon_{0}` → `\varepsilon_0`).
pub fn plain_symbol(latex: &str) -> String {
    let mut s = String::from(latex);
    for wrapper in [
        "\\mathrm{",
        "\\mathit{",
        "\\text{",
        "\\textrm{",
        "\\textit{",
        "\\operatorname{",
    ] {
        s = s.replace(wrapper, "{");
    }
    s.chars().filter(|c| !matches!(c, '{' | '}' | ' ')).collect()
}

/// Whether a symbol is one of a meaning's conventional symbols.
pub fn conventional(m: &Meaning, latex: &str) -> bool {
    let plain = plain_symbol(latex);
    m.symbols.contains(&plain.as_str())
}

/// The constants a `constant` row may take whose conventional symbols include this one, in registry order.
pub fn conventional_for(latex: &str) -> Vec<&'static Meaning> {
    let plain = plain_symbol(latex);
    MEANINGS
        .iter()
        .filter(|m| accepts_constant(m) && m.symbols.contains(&plain.as_str()))
        .collect()
}

/// The alternatives the meaning menu offers for a symbol besides `current`: the constants it conventionally
/// writes, then a plain name for the letters with a default meaning (e, i, π).
pub fn alternatives(latex: &str, current: &str) -> Vec<&'static Meaning> {
    let mut out: Vec<&'static Meaning> = conventional_for(latex)
        .into_iter()
        .filter(|m| m.id != current)
        .collect();
    if matches!(plain_symbol(latex).as_str(), "e" | "i" | "\\pi") && current != "name" {
        out.extend(by_id("name"));
    }
    out
}

/// Up to three constants closest to a meaning as written (for the unknown-meaning fixes): an exact id or name
/// (case and a leading "the" ignored), then ids and names containing every word written, then ids at most two
/// edits away; registry order within each.
pub fn closest(written: &str) -> Vec<&'static Meaning> {
    let lower = written.trim().to_ascii_lowercase();
    let text = lower.strip_prefix("the ").unwrap_or(&lower).trim();
    let words: Vec<&str> = text.split([' ', '-']).filter(|w| !w.is_empty()).collect();
    let plain_name = |m: &Meaning| {
        let n = m.name.to_ascii_lowercase();
        n.strip_prefix("the ").map(String::from).unwrap_or(n)
    };
    let rank = |m: &Meaning| -> Option<u8> {
        let name = plain_name(m);
        if m.id == text || name == text {
            return Some(0);
        }
        let haystack = format!("{} {}", m.id, name);
        if !words.is_empty() && words.iter().all(|w| haystack.contains(w)) {
            return Some(1);
        }
        (edit_distance(m.id, &text.replace(' ', "-")) <= 2).then_some(2)
    };
    let mut ranked: Vec<(u8, usize, &'static Meaning)> = MEANINGS
        .iter()
        .enumerate()
        .filter(|(_, m)| accepts_constant(m))
        .filter_map(|(k, m)| rank(m).map(|r| (r, k, m)))
        .collect();
    ranked.sort_by_key(|(r, k, _)| (*r, *k));
    ranked.into_iter().take(3).map(|(_, _, m)| m).collect()
}

/// The edit distance between two ASCII strings.
fn edit_distance(a: &str, b: &str) -> usize {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = Vec::with_capacity(b.len() + 1);
        cur.push(i + 1);
        for (j, cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            cur.push((prev[j] + cost).min(prev[j + 1] + 1).min(cur[j] + 1));
        }
        prev = cur;
    }
    prev[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_disjoint_from_functions() {
        for (i, a) in MEANINGS.iter().enumerate() {
            assert!(MEANINGS[i + 1..].iter().all(|b| b.id != a.id), "{}", a.id);
            assert!(
                super::super::registry::by_id(a.id).is_none(),
                "{} is also a function",
                a.id
            );
        }
        for m in MEANINGS {
            assert_eq!(m.symbols.is_empty(), !accepts_constant(m), "{}", m.id);
            for sym in m.symbols {
                assert_eq!(plain_symbol(sym), *sym, "{} {sym}", m.id);
            }
        }
    }

    #[test]
    fn symbols_and_closest() {
        assert_eq!(plain_symbol("k_{\\mathrm{B}}"), "k_B");
        assert_eq!(plain_symbol("\\varepsilon_{0}"), "\\varepsilon_0");
        let ids = |v: Vec<&Meaning>| v.iter().map(|m| m.id).collect::<Vec<_>>();
        assert_eq!(ids(conventional_for("j")), ["imaginary-i"]);
        assert_eq!(ids(conventional_for("q")), ["elementary-charge"]);
        assert_eq!(ids(conventional_for("e")), ["euler-e", "elementary-charge"]);
        assert_eq!(ids(alternatives("e", "euler-e")), ["elementary-charge", "name"]);
        assert_eq!(ids(closest("The Elementary Charge")), ["elementary-charge"]);
        assert_eq!(ids(closest("elemntary-charge")), ["elementary-charge"]);
        assert_eq!(ids(closest("charge")), ["elementary-charge"]);
        assert!(closest("infinity").is_empty());
        assert!(closest("zzz").is_empty());
    }
}
