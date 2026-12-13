// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The reserved unit formats (units spec §5, §7 and §13): the unit record and the kind table, fixed now so the
//! parser, the surface tree and the contract agree before the units wave fills in the registry and its meaning.
//! Nothing here converts or checks dimensions.
//!
//! - **Unit record** (§5), one per unit: id and display symbol, input aliases, dimension (rational exponents over
//!   the seven SI base dimensions), factor to coherent SI (exact rational, exact with a power of π, or measured with
//!   its standard uncertainty and source), scale (linear, an affine point with its offset, or a logarithmic level or
//!   gain), prefix policy and system.
//! - **Kind table** (§7): kinds only where SI names collide, each with its parent, dimension and coherent units.
//!   Information is a kind of dimension 1, not an eighth dimension.
//! - **Numbers** are exact rationals over [`BigInt`] (our own type, no crate).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

/// An exact rational in lowest terms with a positive denominator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rational {
    num: BigInt,
    den: BigInt,
}

impl Rational {
    /// `num/den` in lowest terms; `None` when `den` is zero.
    pub fn new(num: BigInt, den: BigInt) -> Option<Rational> {
        if den.is_zero() {
            return None;
        }
        let g = num.gcd(&den);
        let (mut num, mut den) = (num.div_exact(&g)?, den.div_exact(&g)?);
        if den.is_negative() {
            (num, den) = (-num, -den);
        }
        Some(Rational { num, den })
    }

    /// An integer.
    pub fn integer(n: i64) -> Rational {
        Rational {
            num: BigInt::from(n),
            den: BigInt::from(1u32),
        }
    }

    /// An exact decimal: an optional sign, digits with an optional fraction, and an optional exponent
    /// (`-1.602176634e-19`).
    pub fn from_decimal(s: &str) -> Option<Rational> {
        let s = s.trim();
        let (mantissa, exp) = match s.find(['e', 'E']) {
            Some(i) => (&s[..i], &s[i + 1..]),
            None => (s, "0"),
        };
        let (negative, mantissa) = match mantissa.strip_prefix('-') {
            Some(m) => (true, m),
            None => (false, mantissa.strip_prefix('+').unwrap_or(mantissa)),
        };
        let (int, frac) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        let all_digits = |t: &str| t.bytes().all(|b| b.is_ascii_digit());
        if int.is_empty() || !all_digits(int) || !all_digits(frac) || mantissa.ends_with('.') {
            return None;
        }
        let (exp_negative, exp_digits) = match exp.strip_prefix('-') {
            Some(e) => (true, e),
            None => (false, exp.strip_prefix('+').unwrap_or(exp)),
        };
        if exp_digits.is_empty() || !all_digits(exp_digits) {
            return None;
        }
        let exp: u64 = exp_digits.parse().ok()?;
        let frac_len = u64::try_from(frac.len()).ok()?;
        let mut num = BigInt::from_str_decimal(&format!("{int}{frac}")).ok()?;
        if negative {
            num = -num;
        }
        let ten = BigInt::from(10u32);
        let (up, down) = if exp_negative {
            (0, exp.checked_add(frac_len)?)
        } else if exp >= frac_len {
            (exp - frac_len, 0)
        } else {
            (0, frac_len - exp)
        };
        Rational::new(num * ten.pow(up), ten.pow(down))
    }

    /// The numerator.
    pub fn num(&self) -> &BigInt {
        &self.num
    }

    /// The denominator (positive).
    pub fn den(&self) -> &BigInt {
        &self.den
    }

    /// Whether it is positive.
    pub fn is_positive(&self) -> bool {
        self.num.is_positive()
    }

    /// `a` or `a/b`.
    pub fn text(&self) -> String {
        if self.den.is_one() {
            self.num.to_string_decimal()
        } else {
            format!("{}/{}", self.num, self.den)
        }
    }
}

/// The seven SI base dimensions, in this order.
pub const BASE_DIMENSIONS: [&str; 7] = [
    "length",
    "mass",
    "time",
    "electric current",
    "temperature",
    "amount",
    "luminous intensity",
];

/// A dimension: rational exponents over [`BASE_DIMENSIONS`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dimension(pub [Rational; 7]);

impl Dimension {
    /// A dimension with integer exponents.
    pub fn of(exps: [i64; 7]) -> Dimension {
        Dimension(exps.map(Rational::integer))
    }
}

/// A unit's factor to coherent SI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Factor {
    /// Exact: inch 0.0254 m, eV 1.602176634 × 10⁻¹⁹ J.
    Exact(Rational),
    /// Exact with a power of π: degree π/180, revolution 2π, rpm 2π/60 rad/s.
    ExactWithPi {
        /// The rational coefficient.
        coefficient: Rational,
        /// The power of π.
        pi_power: Rational,
    },
    /// Measured: the value, its standard uncertainty, and its source, stamped so replay never changes
    /// (`CODATA-2022`).
    Measured {
        /// The value.
        value: Rational,
        /// The standard uncertainty.
        uncertainty: Rational,
        /// The source.
        source: String,
    },
}

/// Power or field quantities, for logarithmic levels (power: 10·log₁₀; field: 20·log₁₀).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogQuantity {
    /// Power levels (dBm, dBW).
    Power,
    /// Field levels (dBV, dB SPL).
    Field,
}

/// The step of a logarithmic unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogStep {
    /// The decibel.
    Decibel,
    /// The bel (10 dB).
    Bel,
    /// The neper (20/ln 10 dB, exactly).
    Neper,
}

/// How values in a unit map to coherent SI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Scale {
    /// SI value = factor × value.
    Linear,
    /// A point on an affine scale: SI value = factor × (value + offset) (°C: offset 5463/20; °F: 45967/100).
    AffinePoint {
        /// The offset, in this unit.
        offset: Rational,
    },
    /// A logarithmic level (a point): its reference in coherent SI and its quantity (dBm: 1/1000 W, power).
    LogLevel {
        /// The reference.
        reference: Rational,
        /// Power or field.
        quantity: LogQuantity,
        /// The step.
        step: LogStep,
    },
    /// A logarithmic gain (a difference of levels: dB, B, Np); a bare one never guesses power or field.
    LogGain {
        /// The step.
        step: LogStep,
    },
}

/// Which prefixes a unit takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrefixPolicy {
    /// All 24 SI prefixes.
    Si,
    /// None (min, h, d, °, ′, ″, customary and imperial units, °C and °F).
    NoPrefixes,
    /// The binary IEC prefixes (Ki, Mi, …).
    Binary,
}

/// The unit's system.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System {
    /// SI.
    Si,
    /// Accepted for use with SI.
    Accepted,
    /// US customary.
    UsCustomary,
    /// Imperial.
    Imperial,
    /// CGS mechanical.
    CgsMechanical,
    /// Data units.
    Data,
}

/// One unit of the registry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitRecord {
    /// The id, as stored in unit tokens.
    pub id: String,
    /// The canonical display symbol (LaTeX).
    pub symbol: String,
    /// Input aliases for completion (l for L).
    pub aliases: Vec<String>,
    /// The dimension.
    pub dimension: Dimension,
    /// The factor to coherent SI.
    pub factor: Factor,
    /// The scale.
    pub scale: Scale,
    /// The prefix policy.
    pub prefixes: PrefixPolicy,
    /// The system.
    pub system: System,
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

impl UnitRecord {
    /// Checks the format's invariants, or gives the first one broken.
    pub fn check(&self) -> Result<(), String> {
        if !valid_id(&self.id) {
            return Err(format!("{:?} is not a valid unit id", self.id));
        }
        if self.symbol.trim().is_empty() {
            return Err(format!("{}: empty symbol", self.id));
        }
        if let Some(a) = self.aliases.iter().find(|a| !valid_id(a) || **a == self.id) {
            return Err(format!("{}: bad alias {a:?}", self.id));
        }
        let positive = match &self.factor {
            Factor::Exact(f) => f.is_positive(),
            Factor::ExactWithPi { coefficient, .. } => coefficient.is_positive(),
            Factor::Measured {
                value,
                uncertainty,
                source,
            } => value.is_positive() && !uncertainty.num().is_negative() && !source.trim().is_empty(),
        };
        if !positive {
            return Err(format!(
                "{}: the factor must be positive (and a measured one sourced)",
                self.id
            ));
        }
        match &self.scale {
            Scale::Linear => Ok(()),
            Scale::AffinePoint { .. } | Scale::LogLevel { .. } | Scale::LogGain { .. }
                if self.prefixes != PrefixPolicy::NoPrefixes =>
            {
                Err(format!("{}: points and logarithmic units take no prefixes", self.id))
            }
            Scale::LogLevel { reference, .. } if !reference.is_positive() => {
                Err(format!("{}: a level's reference must be positive", self.id))
            }
            _ => Ok(()),
        }
    }
}

/// A row of the kind table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KindRecord {
    /// The id, as written in `[kind: …]` with spaces as hyphens.
    pub id: &'static str,
    /// The name, as written in `[kind: …]`.
    pub name: &'static str,
    /// The parent kind's id.
    pub parent: Option<&'static str>,
    /// The dimension's integer exponents over [`BASE_DIMENSIONS`].
    pub dimension: [i8; 7],
    /// The coherent units, as displayed.
    pub units: &'static [&'static str],
}

const ENERGY: [i8; 7] = [2, 1, -2, 0, 0, 0, 0];
const POWER: [i8; 7] = [2, 1, -3, 0, 0, 0, 0];
const PER_TIME: [i8; 7] = [0, 0, -1, 0, 0, 0, 0];
const DOSE: [i8; 7] = [2, 0, -2, 0, 0, 0, 0];
const ONE: [i8; 7] = [0; 7];
const TEMPERATURE: [i8; 7] = [0, 0, 0, 0, 1, 0, 0];

const fn kind(
    id: &'static str,
    name: &'static str,
    parent: Option<&'static str>,
    dimension: [i8; 7],
    units: &'static [&'static str],
) -> KindRecord {
    KindRecord {
        id,
        name,
        parent,
        dimension,
        units,
    }
}

/// The kind table (units spec §7, and §3's temperature difference).
pub const KINDS: &[KindRecord] = &[
    kind("energy", "energy", None, ENERGY, &["J"]),
    kind("work", "work", Some("energy"), ENERGY, &["J"]),
    kind("heat", "heat", Some("energy"), ENERGY, &["J"]),
    kind("torque", "torque", None, ENERGY, &["N·m"]),
    kind("active-power", "active power", None, POWER, &["W"]),
    kind("apparent-power", "apparent power", None, POWER, &["VA"]),
    kind("reactive-power", "reactive power", None, POWER, &["var"]),
    kind("frequency", "frequency", None, PER_TIME, &["Hz"]),
    kind("angular-velocity", "angular velocity", None, PER_TIME, &["rad/s"]),
    kind("activity", "activity", None, PER_TIME, &["Bq"]),
    kind("absorbed-dose", "absorbed dose", None, DOSE, &["Gy"]),
    kind("dose-equivalent", "dose equivalent", None, DOSE, &["Sv"]),
    kind("specific-energy", "specific energy", None, DOSE, &["J/kg"]),
    kind("plane-angle", "plane angle", None, ONE, &["rad"]),
    kind("solid-angle", "solid angle", None, ONE, &["sr"]),
    kind("information", "information", None, ONE, &["bit", "B"]),
    kind("pure-number", "pure number", None, ONE, &["1"]),
    kind(
        "temperature-difference",
        "temperature difference",
        None,
        TEMPERATURE,
        &["K"],
    ),
];

/// The kind named in `[kind: …]`, if it is in the table.
pub fn kind_named(name: &str) -> Option<&'static KindRecord> {
    let name = name.trim();
    KINDS.iter().find(|k| k.name == name || k.id == name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;
    use alloc::vec;

    fn r(s: &str) -> Rational {
        Rational::from_decimal(s).unwrap()
    }

    #[test]
    fn exact_decimals() {
        for (s, want) in [
            ("0.0254", "127/5000"),
            ("1.602176634e-19", "801088317/5000000000000000000000000000"),
            ("-1.5", "-3/2"),
            ("+2.50e2", "250"),
            ("101325", "101325"),
            ("4.184", "523/125"),
            ("0.45359237", "45359237/100000000"),
            ("1E+3", "1000"),
            ("12.5e-1", "5/4"),
        ] {
            assert_eq!(r(s).text(), want, "{s}");
        }
        for bad in ["", ".5", "5.", "1e", "1e+", "--1", "1.2.3", "0x10", "1e5.0"] {
            assert!(Rational::from_decimal(bad).is_none(), "{bad}");
        }
        assert!(Rational::new(BigInt::from(1u32), BigInt::from(0u32)).is_none());
        assert_eq!(
            Rational::new(BigInt::from(6i32), BigInt::from(-4i32)).unwrap().text(),
            "-3/2"
        );
    }

    fn unit(
        id: &str,
        dim: [i64; 7],
        factor: Factor,
        scale: Scale,
        prefixes: PrefixPolicy,
        system: System,
    ) -> UnitRecord {
        UnitRecord {
            id: id.into(),
            symbol: format!("\\mathrm{{{id}}}"),
            aliases: vec![],
            dimension: Dimension::of(dim),
            factor,
            scale,
            prefixes,
            system,
        }
    }

    /// Records exercising every field of the format. The units wave fills in the real registry; the measured one
    /// here is a made-up placeholder, not a constant.
    fn samples() -> Vec<UnitRecord> {
        use PrefixPolicy::*;
        let length = [1, 0, 0, 0, 0, 0, 0];
        let mut litre = unit(
            "L",
            [3, 0, 0, 0, 0, 0, 0],
            Factor::Exact(r("0.001")),
            Scale::Linear,
            Si,
            System::Accepted,
        );
        litre.aliases = vec!["l".to_string()];
        vec![
            unit("m", length, Factor::Exact(r("1")), Scale::Linear, Si, System::Si),
            unit(
                "in",
                length,
                Factor::Exact(r("0.0254")),
                Scale::Linear,
                NoPrefixes,
                System::UsCustomary,
            ),
            unit(
                "erg",
                ENERGY.map(i64::from),
                Factor::Exact(r("1e-7")),
                Scale::Linear,
                NoPrefixes,
                System::CgsMechanical,
            ),
            unit(
                "h",
                [0, 0, 1, 0, 0, 0, 0],
                Factor::Exact(r("3600")),
                Scale::Linear,
                NoPrefixes,
                System::Accepted,
            ),
            unit("B", [0; 7], Factor::Exact(r("8")), Scale::Linear, Binary, System::Data),
            litre,
            unit(
                "deg",
                [0; 7],
                Factor::ExactWithPi {
                    coefficient: Rational::new(BigInt::from(1u32), BigInt::from(180u32)).unwrap(),
                    pi_power: r("1"),
                },
                Scale::Linear,
                NoPrefixes,
                System::Accepted,
            ),
            unit(
                "degC",
                TEMPERATURE.map(i64::from),
                Factor::Exact(r("1")),
                Scale::AffinePoint { offset: r("273.15") },
                NoPrefixes,
                System::Si,
            ),
            unit(
                "dBm",
                POWER.map(i64::from),
                Factor::Exact(r("1")),
                Scale::LogLevel {
                    reference: r("0.001"),
                    quantity: LogQuantity::Power,
                    step: LogStep::Decibel,
                },
                NoPrefixes,
                System::Accepted,
            ),
            unit(
                "Np",
                [0; 7],
                Factor::Exact(r("1")),
                Scale::LogGain { step: LogStep::Neper },
                NoPrefixes,
                System::Accepted,
            ),
            unit(
                "sample-measured",
                [0, 1, 0, 0, 0, 0, 0],
                Factor::Measured {
                    value: r("1.5"),
                    uncertainty: r("0.1"),
                    source: "placeholder".into(),
                },
                Scale::Linear,
                NoPrefixes,
                System::Accepted,
            ),
        ]
    }

    #[test]
    fn sample_records_satisfy_the_format() {
        for u in samples() {
            assert_eq!(u.check(), Ok(()), "{}", u.id);
        }
        let s = samples();
        let mut bad = s[7].clone();
        bad.prefixes = PrefixPolicy::Si;
        assert!(bad.check().is_err(), "a prefixed point");
        let mut bad = s[0].clone();
        bad.factor = Factor::Exact(r("-1"));
        assert!(bad.check().is_err(), "a negative factor");
        let mut bad = s[0].clone();
        bad.id = "k m".into();
        assert!(bad.check().is_err(), "a bad id");
        let mut bad = s[10].clone();
        bad.factor = Factor::Measured {
            value: r("1"),
            uncertainty: r("0.1"),
            source: " ".into(),
        };
        assert!(bad.check().is_err(), "an unsourced measured factor");
        assert_eq!(
            Rational::from_decimal("273.15").unwrap().text(),
            "5463/20",
            "°C's offset is the spec's 5463/20"
        );
    }

    #[test]
    fn the_kind_table_is_consistent() {
        for k in KINDS {
            assert_eq!(k.id, k.name.replace(' ', "-"));
            assert_eq!(KINDS.iter().filter(|o| o.id == k.id).count(), 1, "{} twice", k.id);
            if let Some(p) = k.parent {
                let parent = kind_named(p).unwrap_or_else(|| panic!("{}: no parent {p}", k.id));
                assert_eq!(parent.dimension, k.dimension, "{} and its parent", k.id);
                assert!(parent.parent.is_none(), "one level of parents");
            }
            assert!(!k.units.is_empty());
        }
        assert_eq!(kind_named(" active power ").map(|k| k.id), Some("active-power"));
        assert_eq!(kind_named("information").map(|k| k.dimension), Some([0; 7]));
        assert!(kind_named("entropy").is_none());
    }
}
