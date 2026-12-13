// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The built-in function registry (spec §8). Each entry says how it is written, whether it binds by itself (strong)
//! or only from a meaning token, a declaration or a switch (weak), its arity, and what its pre-subscript,
//! subscript and superscript slots mean. Its id is also the meaning id a palette template stores in the token
//! (`\htmlData{sym=bessel-j}{J_{\nu}}`).

/// How a built-in is written when typed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Written {
    /// An operator name: `\sin`, or `\operatorname{lb}` (the word).
    Word(&'static str),
    /// A Greek letter by its command name, bound only before brackets (Γ, ζ).
    Greek(&'static str),
    /// A Latin letter (weak built-ins, and ₚF_q).
    Letter(char),
    /// Only from a meaning token (Airy Ai and Bi, written as two letters).
    TokenOnly,
}

/// Whether it binds by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strength {
    /// Binds wherever it is written.
    Strong,
    /// Binds only from a meaning token, a declaration or a switch; typed by hand it follows the defaults.
    Weak,
}

/// What a script slot means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    /// A logarithm's base.
    Base,
    /// Lambert W's branch.
    Branch,
    /// An order (Bessel ν, polylogarithm s, Legendre m).
    Order,
    /// A degree (Legendre, Hermite, Laguerre, Chebyshev n).
    Degree,
    /// A parameter (Laguerre's α).
    Parameter,
    /// A count of parameters (ₚF_q's p and q).
    Count,
}

/// Script slots: pre-subscript, subscript and superscript.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slots {
    /// The pre-subscript.
    pub pre_sub: Option<Slot>,
    /// The subscript.
    pub sub: Option<Slot>,
    /// The superscript (other than a power).
    pub sup: Option<Slot>,
}

const NONE: Slots = Slots {
    pre_sub: None,
    sub: None,
    sup: None,
};
const fn sub(s: Slot) -> Slots {
    Slots {
        pre_sub: None,
        sub: Some(s),
        sup: None,
    }
}

/// A built-in function.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Builtin {
    /// The id, also its meaning id.
    pub id: &'static str,
    /// How it is typed.
    pub written: Written,
    /// Strong or weak.
    pub strength: Strength,
    /// The number of arguments in brackets (0 for a value such as harmonic numbers Hₙ; [`ANY`] for max, min, gcd
    /// and lcm).
    pub arity: u8,
    /// Its script slots.
    pub slots: Slots,
    /// Its name.
    pub name: &'static str,
}

/// The arity of a function of any number of arguments (max, min, gcd, lcm).
pub const ANY: u8 = u8::MAX;

const fn many(id: &'static str, w: &'static str, name: &'static str) -> Builtin {
    Builtin {
        arity: ANY,
        ..word(id, w, name)
    }
}

const fn word(id: &'static str, w: &'static str, name: &'static str) -> Builtin {
    Builtin {
        id,
        written: Written::Word(w),
        strength: Strength::Strong,
        arity: 1,
        slots: NONE,
        name,
    }
}

const fn weak(id: &'static str, c: char, arity: u8, slots: Slots, name: &'static str) -> Builtin {
    Builtin {
        id,
        written: Written::Letter(c),
        strength: Strength::Weak,
        arity,
        slots,
        name,
    }
}

/// The registry.
pub const BUILTINS: &[Builtin] = &[
    word("sin", "sin", "sine"),
    word("cos", "cos", "cosine"),
    word("tan", "tan", "tangent"),
    word("cot", "cot", "cotangent"),
    word("sec", "sec", "secant"),
    word("csc", "csc", "cosecant"),
    word("arcsin", "arcsin", "inverse sine"),
    word("arccos", "arccos", "inverse cosine"),
    word("arctan", "arctan", "inverse tangent"),
    word("arccot", "arccot", "inverse cotangent"),
    word("arcsec", "arcsec", "inverse secant"),
    word("arccsc", "arccsc", "inverse cosecant"),
    word("sinh", "sinh", "hyperbolic sine"),
    word("cosh", "cosh", "hyperbolic cosine"),
    word("tanh", "tanh", "hyperbolic tangent"),
    word("coth", "coth", "hyperbolic cotangent"),
    word("sech", "sech", "hyperbolic secant"),
    word("csch", "csch", "hyperbolic cosecant"),
    word("arsinh", "arsinh", "inverse hyperbolic sine"),
    word("arcosh", "arcosh", "inverse hyperbolic cosine"),
    word("artanh", "artanh", "inverse hyperbolic tangent"),
    word("exp", "exp", "exponential"),
    word("ln", "ln", "natural logarithm"),
    Builtin {
        id: "log",
        written: Written::Word("log"),
        strength: Strength::Strong,
        arity: 1,
        slots: sub(Slot::Base),
        name: "logarithm",
    },
    word("lg", "lg", "logarithm base 10"),
    word("lb", "lb", "logarithm base 2"),
    word("re", "Re", "real part"),
    word("im", "Im", "imaginary part"),
    word("arg", "arg", "argument"),
    word("conj", "conj", "complex conjugate"),
    word("sgn", "sgn", "sign"),
    word("floor", "floor", "floor"),
    word("ceil", "ceil", "ceiling"),
    word("erf", "erf", "error function"),
    word("erfc", "erfc", "complementary error function"),
    many("max", "max", "maximum"),
    many("min", "min", "minimum"),
    many("gcd", "gcd", "greatest common divisor"),
    many("lcm", "lcm", "least common multiple"),
    word("det", "det", "determinant"),
    Builtin {
        id: "polylog",
        written: Written::Word("Li"),
        strength: Strength::Strong,
        arity: 1,
        slots: sub(Slot::Order),
        name: "polylogarithm",
    },
    Builtin {
        id: "gamma",
        written: Written::Greek("Gamma"),
        strength: Strength::Strong,
        arity: 1,
        slots: NONE,
        name: "gamma function",
    },
    Builtin {
        id: "zeta",
        written: Written::Greek("zeta"),
        strength: Strength::Strong,
        arity: 1,
        slots: NONE,
        name: "Riemann zeta function",
    },
    Builtin {
        id: "hypergeometric",
        written: Written::Letter('F'),
        strength: Strength::Strong,
        arity: 1,
        slots: Slots {
            pre_sub: Some(Slot::Count),
            sub: Some(Slot::Count),
            sup: None,
        },
        name: "generalized hypergeometric function",
    },
    weak("lambert-w", 'W', 1, sub(Slot::Branch), "Lambert W"),
    weak("bessel-j", 'J', 1, sub(Slot::Order), "Bessel J"),
    weak("bessel-y", 'Y', 1, sub(Slot::Order), "Bessel Y"),
    weak("bessel-i", 'I', 1, sub(Slot::Order), "modified Bessel I"),
    weak("bessel-k", 'K', 1, sub(Slot::Order), "modified Bessel K"),
    weak(
        "legendre-p",
        'P',
        1,
        Slots {
            pre_sub: None,
            sub: Some(Slot::Degree),
            sup: Some(Slot::Order),
        },
        "Legendre P",
    ),
    weak("hermite-h", 'H', 1, sub(Slot::Degree), "Hermite H"),
    weak("harmonic", 'H', 0, sub(Slot::Degree), "harmonic number"),
    weak(
        "laguerre-l",
        'L',
        1,
        Slots {
            pre_sub: None,
            sub: Some(Slot::Degree),
            sup: Some(Slot::Parameter),
        },
        "Laguerre L",
    ),
    weak("elliptic-k", 'K', 1, NONE, "complete elliptic integral K"),
    weak("elliptic-e", 'E', 1, NONE, "complete elliptic integral E"),
    weak("bernoulli", 'B', 0, sub(Slot::Degree), "Bernoulli number"),
    weak("chebyshev-t", 'T', 1, sub(Slot::Degree), "Chebyshev T"),
    weak("chebyshev-u", 'U', 1, sub(Slot::Degree), "Chebyshev U"),
    Builtin {
        id: "airy-ai",
        written: Written::TokenOnly,
        strength: Strength::Weak,
        arity: 1,
        slots: NONE,
        name: "Airy Ai",
    },
    Builtin {
        id: "airy-bi",
        written: Written::TokenOnly,
        strength: Strength::Weak,
        arity: 1,
        slots: NONE,
        name: "Airy Bi",
    },
];

/// The built-in with this id.
pub fn by_id(id: &str) -> Option<&'static Builtin> {
    BUILTINS.iter().find(|b| b.id == id)
}

/// The strong built-in written as this operator word.
pub fn by_word(w: &str) -> Option<&'static Builtin> {
    BUILTINS
        .iter()
        .find(|b| matches!(b.written, Written::Word(x) if x == w))
}

/// The inverse of a trigonometric or hyperbolic function, for sin⁻¹ (spec §8).
pub fn inverse(id: &str) -> Option<&'static Builtin> {
    let inv = match id {
        "sin" => "arcsin",
        "cos" => "arccos",
        "tan" => "arctan",
        "cot" => "arccot",
        "sec" => "arcsec",
        "csc" => "arccsc",
        "sinh" => "arsinh",
        "cosh" => "arcosh",
        "tanh" => "artanh",
        _ => return None,
    };
    by_id(inv)
}

/// The weak built-ins written as this letter whose signature matches what is written: a subscript or none, and
/// brackets (an argument) or none. Hₙ alone is the harmonic number and Hₙ(x) Hermite's; K(k) is the elliptic
/// integral and K_ν(x) Bessel's (spec §8).
pub fn matching(c: char, has_sub: bool, has_args: bool) -> impl Iterator<Item = &'static Builtin> {
    weak_letters(c).filter(move |b| b.slots.sub.is_some() == has_sub && (b.arity > 0) == has_args)
}

/// The weak built-ins written as this letter (several when they collide, as Hermite H and harmonic H).
pub fn weak_letters(c: char) -> impl Iterator<Item = &'static Builtin> {
    BUILTINS
        .iter()
        .filter(move |b| b.strength == Strength::Weak && b.written == Written::Letter(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_and_words_are_unique() {
        for (i, b) in BUILTINS.iter().enumerate() {
            assert!(BUILTINS[i + 1..].iter().all(|o| o.id != b.id), "id {}", b.id);
            if let Written::Word(w) = b.written {
                assert!(
                    BUILTINS[i + 1..].iter().all(|o| o.written != Written::Word(w)),
                    "word {w}"
                );
            }
        }
        assert_eq!(weak_letters('H').count(), 2);
        let ids = |c, s, a| matching(c, s, a).map(|b| b.id).collect::<alloc::vec::Vec<_>>();
        assert_eq!(ids('H', true, false), ["harmonic"]);
        assert_eq!(ids('H', true, true), ["hermite-h"]);
        assert_eq!(ids('K', false, true), ["elliptic-k"]);
        assert_eq!(ids('K', true, true), ["bessel-k"]);
        assert_eq!(inverse("sin").map(|b| b.id), Some("arcsin"));
        assert_eq!(by_word("log").map(|b| b.slots.sub), Some(Some(Slot::Base)));
    }
}
