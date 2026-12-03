//! The meaning registry (spec §15; user decision 2026-12-03: the spec's set plus named constants without values).
//! A meaning is stored in its token (`\htmlData{sym=<id>}{…}`). Function meanings are the built-in registry's ids;
//! the entries here are constants, sets and the plain name. Values come with the units wave.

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
    /// The id stored in tokens.
    pub id: &'static str,
    /// What it is.
    pub kind: MeaningKind,
    /// Its name.
    pub name: &'static str,
    /// Its own symbol (LaTeX), used when answers must not print two different objects alike (k_B).
    pub symbol: &'static str,
}

const fn m(id: &'static str, kind: MeaningKind, name: &'static str, symbol: &'static str) -> Meaning {
    Meaning { id, kind, name, symbol }
}

const EXACT: MeaningKind = MeaningKind::PhysicalConstant { exact: true };
const MEASURED: MeaningKind = MeaningKind::PhysicalConstant { exact: false };

/// The registry.
pub const MEANINGS: &[Meaning] = &[
    m("euler-e", MeaningKind::MathConstant, "Euler's number", "\\mathrm{e}"),
    m(
        "imaginary-i",
        MeaningKind::MathConstant,
        "the imaginary unit",
        "\\mathrm{i}",
    ),
    m("pi", MeaningKind::MathConstant, "pi", "\\pi"),
    m("infinity", MeaningKind::MathConstant, "infinity", "\\infty"),
    m("elementary-charge", EXACT, "the elementary charge", "e"),
    m("boltzmann", EXACT, "Boltzmann's constant", "k_{\\mathrm{B}}"),
    m("speed-of-light", EXACT, "the speed of light", "c"),
    m("planck", EXACT, "Planck's constant", "h"),
    m("reduced-planck", EXACT, "the reduced Planck constant", "\\hbar"),
    m("avogadro", EXACT, "Avogadro's constant", "N_{\\mathrm{A}}"),
    m("gas-constant", EXACT, "the molar gas constant", "R"),
    m("faraday", EXACT, "Faraday's constant", "F"),
    m("gravitational", MEASURED, "the gravitational constant", "G"),
    m("electron-mass", MEASURED, "the electron mass", "m_{\\mathrm{e}}"),
    m(
        "vacuum-permittivity",
        MEASURED,
        "the vacuum permittivity",
        "\\varepsilon_{0}",
    ),
    m("vacuum-permeability", MEASURED, "the vacuum permeability", "\\mu_{0}"),
    m("reals", MeaningKind::Set, "the real numbers", "\\mathbb{R}"),
    m("complexes", MeaningKind::Set, "the complex numbers", "\\mathbb{C}"),
    m("rationals", MeaningKind::Set, "the rational numbers", "\\mathbb{Q}"),
    m("integers", MeaningKind::Set, "the integers", "\\mathbb{Z}"),
    m(
        "naturals-0",
        MeaningKind::Set,
        "the natural numbers from 0",
        "\\mathbb{N}_{0}",
    ),
    m(
        "naturals-1",
        MeaningKind::Set,
        "the natural numbers from 1",
        "\\mathbb{N}_{\\ge1}",
    ),
    m("empty-set", MeaningKind::Set, "the empty set", "\\emptyset"),
    m("name", MeaningKind::Name, "a plain name", ""),
];

/// The meaning with this id.
pub fn by_id(id: &str) -> Option<&'static Meaning> {
    MEANINGS.iter().find(|m| m.id == id)
}

/// The alternatives the meaning menu offers for a letter typed by hand, besides its default (spec §15).
pub fn alternatives(letter: char) -> &'static [&'static str] {
    match letter {
        'e' => &["elementary-charge", "name"],
        'i' => &["name"],
        'k' => &["boltzmann"],
        'c' => &["speed-of-light"],
        'h' => &["planck"],
        'G' => &["gravitational"],
        'R' => &["gas-constant"],
        'F' => &["faraday"],
        _ => &[],
    }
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
        for c in ['e', 'i', 'k', 'c', 'h', 'G', 'R', 'F'] {
            assert!(alternatives(c).iter().all(|id| by_id(id).is_some()), "{c}");
        }
    }
}
