//! Readings (visible defaults, shown on Names chips) and diagnostics (problem-checker results), each with fixed
//! rules and one-click fixes. A fix is a set of edits at byte ranges of the user's own LaTeX plus rows to add or
//! remove, so text the fix does not touch stays exactly as written (user decision, 2026-12-03).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::RowInput;
use crate::text::math;

/// Which field of a row a range belongs to (a math row has only `Main`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Field {
    /// The row's LaTeX (a declaration row's main field).
    Main,
    /// A declaration row's `where` field.
    Where,
    /// A `constant` row's meaning field.
    Meaning,
}

/// A place in the problem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Location {
    /// The row, from 0.
    pub row: usize,
    /// The field.
    pub field: Field,
    /// The first byte.
    pub start: usize,
    /// One past the last byte.
    pub end: usize,
}

/// A replacement of one range.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    /// The range replaced.
    pub at: Location,
    /// The new text.
    pub text: String,
}

/// A one-click fix or reading switch.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Fix {
    /// What it does, as shown on its menu line.
    pub title: String,
    /// Replacements in existing rows.
    pub edits: Vec<Edit>,
    /// Rows to add (declarations, or an equation row), after the existing rows.
    pub add_rows: Vec<RowInput>,
    /// Rows to remove.
    pub remove_rows: Vec<usize>,
    /// Where to move the cursor instead, for fixes that only point.
    pub jump: Option<Location>,
}

/// How serious a diagnostic is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// Solving waits until it is fixed.
    Error,
    /// Solving runs; probably not what was meant.
    Warning,
    /// Information only.
    Hint,
}

/// The binder's rules. Readings are visible defaults; the others are diagnostics.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rule {
    /// e, i, π, ℏ or a plain log read by their default meaning (spec §15).
    DefaultMeaning,
    /// Adjacent undeclared letters read as a product (spec §6).
    AdjacentLetters,
    /// An undeclared letter before brackets read as a product (spec §6).
    LetterBeforeBrackets,
    /// A weak built-in's letter typed by hand, read as a product (spec §6).
    WeakBuiltin,
    /// An upright word read as one name (spec §12: `\mathrm{Heat}`).
    UprightWord,
    /// An italic multi-letter subscript read as a label (spec §8: v_max).
    SubscriptLabel,
    /// A one-letter subscript read as part of a name (spec §8: x_n).
    IndexedName,
    /// A row the reader could not read (part 4a's typed errors).
    Unreadable,
    /// A name declared twice.
    Redeclared,
    /// A multi-letter name that splits into other declared names.
    NameCollision,
    /// A declaration hiding a constant or built-in.
    Shadowing,
    /// A `let` whose value refers to itself.
    RecursiveLet,
    /// A guard comparing names instead of a name with a constant.
    GuardNotConstant,
    /// A declaration used nowhere.
    Unused,
    /// Adjacent letters that split into declared names in two ways.
    AmbiguousSplit,
    /// An italic multi-letter subscript whose letters are declared names.
    AmbiguousSubscript,
    /// An operator name the registry does not know.
    UnknownFunction,
    /// A meaning stored in a token that the registry does not know.
    UnknownMeaning,
    /// A function applied to the wrong number of arguments.
    WrongArity,
    /// A function written without its arguments.
    MissingArgument,
    /// A bare ℕ, which is never stored (ℕ₀ or ℕ≥1).
    BareNaturals,
    /// A function's derivative inferred from primes or dots, with its independent variable (spec §7).
    Derivative,
    /// An italic dy/dx read as a derivative (spec §7).
    Leibniz,
    /// Italic differentials read as a differential form (spec §7, §9).
    DifferentialForm,
    /// sin⁻¹ read as arcsin (spec §8).
    InverseFunction,
    /// A built-in's superscript read as its parameter, not a derivative (Lₙ^{(α)}, spec §8).
    ParameterSlot,
    /// A sequence inferred from an operation in a subscript or a Σ/∏ index (spec §7).
    Sequence,
    /// ∂ before a name read as a boundary (∂Ω, spec §7).
    Boundary,
    /// Primes or dots on a declared variable.
    PrimeOnVariable,
    /// A sequence used without an index.
    SequenceConflict,
    /// An operation in a subscript where no sequence can be inferred (the index or the base is declared otherwise).
    SubscriptOperation,
    /// A derivative whose orders do not add up (∂²u/∂x).
    DerivativeOrder,
    /// An italic dy/dx with d used elsewhere in the problem.
    LeibnizAmbiguous,
    /// A differential form with a term that has no differential.
    DifferentialFormShape,
    /// A power on a declared function: (f(x))² or f(f(x))? (spec §8).
    FunctionPower,
    /// A function without brackets whose argument spans several letters: sin x y.
    TwoReadings,
    /// A slash fraction followed by adjacent items: 1/2x.
    SlashJuxtaposition,
    /// Two superscripts on one base, in pasted LaTeX: 2^3^2.
    DoubleScript,
    /// Two indices without a comma on a declared matrix: A_{ij}.
    MatrixIndexComma,
    /// A constant index below the sequence's index set: F₋₁ with ℕ₀.
    InitialValueDomain,
    /// A sequence with no initial values (the answer will contain free constants).
    NoInitialValues,
    /// A fractional derivative without its convention: D^α y(t) (spec §9).
    FractionalConvention,
    /// A script a function has no slot for (\sin_2), or a subscript on brackets.
    NoSuchSlot,
    /// A bare number in a trigonometric argument, read in radians (spec §15).
    Radians,
    /// ° on a power: (x²)° or x^{2°}?
    DegreeOnPower,
    /// ° covering only part of a sum inside a trigonometric argument: sin(x + 5°).
    PartialDegrees,
    /// A slash fraction before °: 1/2°.
    SlashDegree,
    /// ° on an inverse trigonometric result: (arcsin x)°.
    DegreeOnInverse,
    /// A bracket never closed (pasted text).
    Unclosed,
    /// A bracket closed by an invisible fence: `\\left( … \\right.`.
    InvisibleFence,
    /// Absolute-value bars that pair two ways: |a|b|c|.
    AmbiguousBars,
    /// An empty template slot.
    EmptySlot,
    /// An operator with a term missing: x + = 3.
    DanglingOperator,
    /// A relation chain pointing both ways: 1 < x > 2.
    RelationBothWays,
    /// A comma between digits outside a list: x = 1,5.
    DecimalComma,
    /// A LaTeX command or environment the input language does not read.
    UnknownCommand,
    /// Text outside a subscript in a math row.
    TextInMath,
    /// Spacing and display commands, which reading ignores.
    FormattingOnly,
    /// Names that differ only in case: x and X.
    CaseOnly,
    /// Names that differ only by a look-alike glyph: φ and ϕ.
    LookAlike,
    /// i as a Σ or ∏ index while i is also the imaginary unit.
    IndexI,
    /// One letter with two meanings in the problem, one chosen in a token.
    TwoMeanings,
    /// A math row identical to an earlier one.
    DuplicateRow,
    /// A math row repeating a declaration's guard or `where` relation.
    RepeatedGuard,
    /// A bound variable (Σ, ∫, lim, ∀) that is also a name elsewhere.
    BoundAndFree,
    /// A blackboard letter that is not a known number set.
    UnknownSet,
    /// A symbol that cannot be a name or an operand here.
    NotAName,
    /// A Σ, ∏, lim or quantifier whose variable cannot be read.
    BadLocal,
    /// An integral without its d⟨variable⟩ (two for ∬, three for ∭).
    MissingDifferential,
    /// A script holding only a sign or star, or a relation without its left side, where it means nothing.
    LoneScript,
    /// A declared constant's meaning, on each occurrence, with its switches (a reading; W0A-8).
    DeclaredMeaning,
    /// A `constant` row whose meaning is not a constant: infinity, a number set or a plain name (W0A-8).
    NotAConstant,
    /// A `constant` row repeating another with the same name and meaning (W0A-8).
    DuplicateConstant,
    /// One constant written under two names: two `constant` rows, a row and a token, or a row and a default
    /// (`constant j: imaginary-i` with a plain i) (W0A-8).
    ConstantTwoNames,
    /// e declared as something else, raised to a power whose exponent holds a letter: e^{eV/(kT)} (W0A-8).
    EPower,
    /// A `constant` row giving e, i or π another meaning (a quiet note; W0A-8).
    ConstantShadows,
    /// A `constant` row whose name is not one of the constant's conventional symbols (a quiet note; W0A-8).
    UnusualSymbol,
    /// A unit annotation, unit token or uncertainty token: units are read from U1 on, so nothing can be solved with
    /// one yet (W0B-1 WIRING1; a unit is never dropped silently).
    UnitsNotYet,
}

impl Rule {
    /// A stable id.
    pub fn id(self) -> &'static str {
        match self {
            Rule::DefaultMeaning => "default-meaning",
            Rule::AdjacentLetters => "adjacent-letters",
            Rule::LetterBeforeBrackets => "letter-before-brackets",
            Rule::WeakBuiltin => "weak-builtin",
            Rule::UprightWord => "upright-word",
            Rule::SubscriptLabel => "subscript-label",
            Rule::IndexedName => "indexed-name",
            Rule::Unreadable => "unreadable",
            Rule::Redeclared => "redeclared",
            Rule::NameCollision => "name-collision",
            Rule::Shadowing => "shadowing",
            Rule::RecursiveLet => "recursive-let",
            Rule::GuardNotConstant => "guard-not-constant",
            Rule::Unused => "unused",
            Rule::AmbiguousSplit => "ambiguous-split",
            Rule::AmbiguousSubscript => "ambiguous-subscript",
            Rule::UnknownFunction => "unknown-function",
            Rule::UnknownMeaning => "unknown-meaning",
            Rule::WrongArity => "wrong-arity",
            Rule::MissingArgument => "missing-argument",
            Rule::BareNaturals => "bare-naturals",
            Rule::Derivative => "derivative",
            Rule::Leibniz => "leibniz",
            Rule::DifferentialForm => "differential-form",
            Rule::InverseFunction => "inverse-function",
            Rule::ParameterSlot => "parameter-slot",
            Rule::Sequence => "sequence",
            Rule::Boundary => "boundary",
            Rule::PrimeOnVariable => "prime-on-variable",
            Rule::SequenceConflict => "sequence-conflict",
            Rule::SubscriptOperation => "subscript-operation",
            Rule::DerivativeOrder => "derivative-order",
            Rule::LeibnizAmbiguous => "leibniz-ambiguous",
            Rule::DifferentialFormShape => "differential-form-shape",
            Rule::FunctionPower => "function-power",
            Rule::TwoReadings => "two-readings",
            Rule::SlashJuxtaposition => "slash-juxtaposition",
            Rule::DoubleScript => "double-script",
            Rule::MatrixIndexComma => "matrix-index-comma",
            Rule::InitialValueDomain => "initial-value-domain",
            Rule::NoInitialValues => "no-initial-values",
            Rule::FractionalConvention => "fractional-convention",
            Rule::NoSuchSlot => "no-such-slot",
            Rule::Radians => "radians",
            Rule::DegreeOnPower => "degree-on-power",
            Rule::PartialDegrees => "partial-degrees",
            Rule::SlashDegree => "slash-degree",
            Rule::DegreeOnInverse => "degree-on-inverse",
            Rule::Unclosed => "unclosed",
            Rule::InvisibleFence => "invisible-fence",
            Rule::AmbiguousBars => "ambiguous-bars",
            Rule::EmptySlot => "empty-slot",
            Rule::DanglingOperator => "dangling-operator",
            Rule::RelationBothWays => "relation-both-ways",
            Rule::DecimalComma => "decimal-comma",
            Rule::UnknownCommand => "unknown-command",
            Rule::TextInMath => "text-in-math",
            Rule::FormattingOnly => "formatting-only",
            Rule::CaseOnly => "case-only",
            Rule::LookAlike => "look-alike",
            Rule::IndexI => "index-i",
            Rule::TwoMeanings => "two-meanings",
            Rule::DuplicateRow => "duplicate-row",
            Rule::RepeatedGuard => "repeated-guard",
            Rule::BoundAndFree => "bound-and-free",
            Rule::UnknownSet => "unknown-set",
            Rule::NotAName => "not-a-name",
            Rule::BadLocal => "bad-local",
            Rule::MissingDifferential => "missing-differential",
            Rule::LoneScript => "lone-script",
            Rule::DeclaredMeaning => "declared-meaning",
            Rule::NotAConstant => "not-a-constant",
            Rule::DuplicateConstant => "duplicate-constant",
            Rule::ConstantTwoNames => "constant-two-names",
            Rule::EPower => "e-power",
            Rule::ConstantShadows => "constant-shadows",
            Rule::UnusualSymbol => "unusual-symbol",
            Rule::UnitsNotYet => "units-not-yet",
        }
    }

    /// The level of a diagnostic of this rule.
    pub fn level(self) -> Level {
        match self {
            Rule::Shadowing
            | Rule::Unused
            | Rule::InvisibleFence
            | Rule::RelationBothWays
            | Rule::CaseOnly
            | Rule::LookAlike
            | Rule::DuplicateRow
            | Rule::BoundAndFree
            | Rule::DuplicateConstant
            | Rule::ConstantTwoNames
            | Rule::EPower => Level::Warning,
            Rule::NoInitialValues
            | Rule::PartialDegrees
            | Rule::SlashDegree
            | Rule::DegreeOnInverse
            | Rule::FormattingOnly
            | Rule::IndexI
            | Rule::TwoMeanings
            | Rule::RepeatedGuard
            | Rule::ConstantShadows
            | Rule::UnusualSymbol => Level::Hint,
            _ => Level::Error,
        }
    }
}

/// A visible default: what was understood, and how to switch it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    /// The rule.
    pub rule: Rule,
    /// Where.
    pub at: Location,
    /// The chip's text.
    pub text: String,
    /// The alternatives, each as a fix.
    pub switches: Vec<Fix>,
}

/// A problem-checker result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    /// The rule.
    pub rule: Rule,
    /// Its level.
    pub level: Level,
    /// Where.
    pub at: Location,
    /// The message.
    pub message: String,
    /// The one-click fixes.
    pub fixes: Vec<Fix>,
}

/// The rows after a fix: edits applied from the end of each field backwards, then rows removed, then rows added.
/// An edit whose range does not fit its field is skipped.
pub fn apply(rows: &[RowInput], fix: &Fix) -> Vec<RowInput> {
    let mut out: Vec<RowInput> = rows.to_vec();
    let mut edits: Vec<&Edit> = fix.edits.iter().collect();
    edits.sort_by_key(|e| core::cmp::Reverse((e.at.row, e.at.field, e.at.start)));
    for e in edits {
        let Some(row) = out.get_mut(e.at.row) else { continue };
        let text: &mut String = match (row, e.at.field) {
            (RowInput::Math(t), _) => t,
            (RowInput::Decl { main, .. }, Field::Main) => main,
            (RowInput::Decl { where_field, .. }, Field::Where) => where_field.get_or_insert_with(String::new),
            (RowInput::Decl { meaning, .. }, Field::Meaning) => meaning.get_or_insert_with(String::new),
        };
        // A range outside the field or inside a character is skipped, never a panic.
        if e.at.start <= e.at.end && text.is_char_boundary(e.at.start) && text.is_char_boundary(e.at.end) {
            text.replace_range(e.at.start..e.at.end, &e.text);
        }
    }
    let mut removed: Vec<usize> = fix.remove_rows.clone();
    removed.sort_unstable();
    for r in removed.into_iter().rev() {
        if r < out.len() {
            out.remove(r);
        }
    }
    out.extend(fix.add_rows.iter().cloned());
    out
}

/// A fix that only moves the cursor.
pub fn jump(title: &str, at: Location) -> Fix {
    Fix {
        title: title.into(),
        jump: Some(at),
        ..Fix::default()
    }
}

/// A fix that adds one declaration row.
pub fn declare(title: &str, keyword: &str, main: &str) -> Fix {
    let row = RowInput::Decl {
        keyword: keyword.into(),
        main: main.into(),
        where_field: None,
        meaning: None,
    };
    Fix {
        title: format!("{title}: adds the row {keyword} {}", math(main)),
        add_rows: alloc::vec![row],
        ..Fix::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn fixes_apply_backwards_and_skip_ranges_that_do_not_fit() {
        let rows = vec![RowInput::Math("xy=2".into()), RowInput::Math("é=1".into())];
        let at = |row, start, end| Location {
            row,
            field: Field::Main,
            start,
            end,
        };
        let fix = Fix {
            edits: vec![
                Edit {
                    at: at(0, 1, 1),
                    text: "\\cdot ".into(),
                },
                Edit {
                    at: at(0, 3, 4),
                    text: "3".into(),
                },
                Edit {
                    at: at(1, 1, 1),
                    text: "!".into(),
                },
                Edit {
                    at: at(1, 0, 99),
                    text: "!".into(),
                },
            ],
            remove_rows: vec![5],
            add_rows: vec![RowInput::Math("z=1".into())],
            ..Fix::default()
        };
        let out = apply(&rows, &fix);
        assert_eq!(
            out,
            [
                RowInput::Math("x\\cdot y=3".into()),
                RowInput::Math("é=1".into()),
                RowInput::Math("z=1".into())
            ]
        );
    }
}
