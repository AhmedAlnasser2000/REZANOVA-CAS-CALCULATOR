// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L3 (PORT3 G3a): towers Q(x)(t_1)…(t_k) of exponential and logarithmic monomials, flat (owner decision,
//! 2026-12-05).
//!
//! The field of height h (TypeScript's numbering: Q is 0, Q(x) is 1, Q(x)(t_1) is 2) has h variables: x innermost and
//! t_{h−1} outermost. An element is a reduced fraction N/D of polynomials over Z ([`crate::zmv`]): coprime, with D's
//! leading coefficient positive in the lexicographic order. The generators of a certified tower are algebraically
//! independent over Q(x), so this form is unique, and equality is equality of the parts. An element of a lower field
//! is embedded by giving it zero exponents in the new outer variables.
//!
//! Each level i (generator t_i, living in height i + 1) has a rule over the field below: t_i′ = rate·t_i for an
//! exponential, t_i′ = η for a logarithm. The derivation of a polynomial is ∂/∂x plus Σ t_i′·∂/∂t_i, so no operation
//! recurses per level. The algorithms that work level by level see an element of height h as a fraction of
//! polynomials in t_{h−1} over the field of height h − 1 ([`Tower::view`]). The vectors print the flat canonical form
//! ([`Tower::text`]): TypeScript's nested text expands shared constants exponentially in the height.
//!
//! Until G3c ports the admission, a tower is built from levels whose certificates TypeScript checked: [`Tower::new`]
//! checks only their shape (each rule has the form its kind requires).

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::integer::{igcd, imul, iquot};
use crate::multivariate::Term;
use crate::rational::Rational;
use crate::zmv::{ZPoly, ZRing, zgcd};

/// A monomial's kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// t = e^a: t′ = a′·t.
    Exponential,
    /// t = log a: t′ = a′/a.
    Logarithmic,
}

/// A reduced fraction over Z of the field's variables (ordered, so that it can key a map).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Element {
    /// The numerator.
    pub num: ZPoly,
    /// The denominator: coprime to the numerator, with a positive leading coefficient.
    pub den: ZPoly,
}

/// One level of the tower: t_i with its argument and rule, both in the field below (height i).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Level {
    /// Exponential or logarithmic.
    pub kind: Kind,
    /// a, with t_i = e^a or log a.
    pub argument: Element,
    /// The rule: the rate a′ (t_i′ = rate·t_i) or η = a′/a (t_i′ = η).
    pub rule: Element,
    /// Whether t_i = log a, whose argument must stay nonzero (false for exponentials, and for levels given by their
    /// integrand, where `argument` is the rule).
    pub logarithm: bool,
}

/// Q(x)(t_1)…(t_k).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tower {
    /// The levels, bottom first: level i is t_{i+1}, over the field of height i + 1.
    pub levels: Vec<Level>,
}

impl Tower {
    /// The tower over Q(x) with these levels (their shapes checked; their certificates are TypeScript's until G3c).
    pub fn new(ctx: &mut Ctx, levels: Vec<Level>) -> Res<Tower> {
        let tower = Tower { levels };
        for (i, level) in tower.levels.iter().enumerate() {
            ctx.tick(1)?;
            let h = i + 1;
            tower.check(ctx, h, &level.argument)?;
            tower.check(ctx, h, &level.rule)?;
        }
        Ok(tower)
    }

    /// The top height: k + 1 for k levels.
    pub fn height(&self) -> usize {
        self.levels.len() + 1
    }

    /// The polynomial ring of height h.
    pub fn ring(&self, h: usize) -> ZRing {
        ZRing::new(h)
    }

    /// The tower with no levels, for the level-free entry points (9A G1). The field operations ([`Tower::make`],
    /// [`Tower::add`], [`Tower::mul`], [`Tower::inverse`], [`Tower::div`], [`Tower::embed`], [`Tower::rational`])
    /// never read the levels, so at any arity k they are the arithmetic of Q(y₁, …, y_k), the flat field of
    /// symbolic constants; [`Tower::check_flat`] checks its elements.
    pub fn flat() -> Tower {
        Tower { levels: Vec::new() }
    }

    /// Checks that an element is canonical in height h.
    pub fn check(&self, ctx: &mut Ctx, h: usize, a: &Element) -> Res<()> {
        demand(h >= 1 && h <= self.height(), Code::DomainMismatch, "tower height")?;
        self.check_flat(ctx, h, a)
    }

    /// Checks that an element is canonical with `arity` variables, reading no levels (the flat field of
    /// [`Tower::flat`]; [`Tower::check`] adds the bound by the tower's height).
    pub fn check_flat(&self, ctx: &mut Ctx, arity: usize, a: &Element) -> Res<()> {
        let arity_ok = a
            .num
            .terms()
            .iter()
            .chain(a.den.terms())
            .all(|t| t.powers.len() == arity);
        demand(
            arity_ok && !a.den.is_zero(),
            Code::DomainMismatch,
            "tower element arity",
        )?;
        let canonical = self.make(ctx, arity, a.num.clone(), a.den.clone())?;
        demand(
            canonical == *a,
            Code::VerificationFailed,
            "tower element canonical form",
        )
    }

    /// The reduced fraction n/d.
    pub fn make(&self, ctx: &mut Ctx, h: usize, n: ZPoly, d: ZPoly) -> Res<Element> {
        let r = self.ring(h);
        demand(!d.is_zero(), Code::DivisionByZero, "tower denominator")?;
        if n.is_zero() {
            return Ok(Element { num: n, den: r.one() });
        }
        let g = zgcd(ctx, &r, &n, &d)?;
        let (mut n, mut d) = if g == r.one() {
            (n, d)
        } else {
            (r.exact_divide(ctx, &n, &g)?, r.exact_divide(ctx, &d, &g)?)
        };
        if d.leading().is_negative() {
            n = r.neg(ctx, &n)?;
            d = r.neg(ctx, &d)?;
        }
        Ok(Element { num: n, den: d })
    }

    /// Zero.
    pub fn zero(&self, h: usize) -> Element {
        let r = self.ring(h);
        Element {
            num: r.zero(),
            den: r.one(),
        }
    }

    /// One.
    pub fn one(&self, h: usize) -> Element {
        let r = self.ring(h);
        Element {
            num: r.one(),
            den: r.one(),
        }
    }

    /// The rational q.
    pub fn rational(&self, ctx: &mut Ctx, h: usize, q: &Rational) -> Res<Element> {
        let r = self.ring(h);
        self.make(
            ctx,
            h,
            r.constant(q.numerator().clone()),
            r.constant(q.denominator().clone()),
        )
    }

    /// The generator of height h: x for h = 1, t_{h−1} above, as an element of height h.
    pub fn generator(&self, ctx: &mut Ctx, h: usize) -> Res<Element> {
        let r = self.ring(h);
        let mut powers = vec![0; h];
        powers[0] = 1;
        let num = r.make(
            ctx,
            vec![Term {
                powers,
                coefficient: BigInt::ONE,
            }],
        )?;
        Ok(Element { num, den: r.one() })
    }

    /// Whether a is zero.
    pub fn is_zero(&self, a: &Element) -> bool {
        a.num.is_zero()
    }

    /// An element of height `from` as an element of height `to` ≥ `from`.
    pub fn embed(&self, ctx: &mut Ctx, from: usize, to: usize, a: &Element) -> Res<Element> {
        demand(from <= to, Code::DomainMismatch, "tower embedding")?;
        let lift = |ctx: &mut Ctx, p: &ZPoly| -> Res<ZPoly> {
            let terms = p
                .terms()
                .iter()
                .map(|t| {
                    let mut powers = vec![0; to - from];
                    powers.extend_from_slice(&t.powers);
                    Term {
                        powers,
                        coefficient: t.coefficient.clone(),
                    }
                })
                .collect();
            ZRing::new(to).make(ctx, terms)
        };
        Ok(Element {
            num: lift(ctx, &a.num)?,
            den: lift(ctx, &a.den)?,
        })
    }

    /// a + b.
    pub fn add(&self, ctx: &mut Ctx, h: usize, a: &Element, b: &Element) -> Res<Element> {
        let r = self.ring(h);
        if a.den == b.den {
            let n = r.add(ctx, &a.num, &b.num)?;
            return self.make(ctx, h, n, a.den.clone());
        }
        let x = r.mul(ctx, &a.num, &b.den)?;
        let y = r.mul(ctx, &b.num, &a.den)?;
        let n = r.add(ctx, &x, &y)?;
        let d = r.mul(ctx, &a.den, &b.den)?;
        self.make(ctx, h, n, d)
    }

    /// −a.
    pub fn neg(&self, ctx: &mut Ctx, h: usize, a: &Element) -> Res<Element> {
        Ok(Element {
            num: self.ring(h).neg(ctx, &a.num)?,
            den: a.den.clone(),
        })
    }

    /// a − b.
    pub fn sub(&self, ctx: &mut Ctx, h: usize, a: &Element, b: &Element) -> Res<Element> {
        let nb = self.neg(ctx, h, b)?;
        self.add(ctx, h, a, &nb)
    }

    /// a·b.
    pub fn mul(&self, ctx: &mut Ctx, h: usize, a: &Element, b: &Element) -> Res<Element> {
        let r = self.ring(h);
        let n = r.mul(ctx, &a.num, &b.num)?;
        let d = r.mul(ctx, &a.den, &b.den)?;
        self.make(ctx, h, n, d)
    }

    /// 1/a.
    pub fn inverse(&self, ctx: &mut Ctx, h: usize, a: &Element) -> Res<Element> {
        demand(!a.num.is_zero(), Code::DivisionByZero, "tower inverse")?;
        self.make(ctx, h, a.den.clone(), a.num.clone())
    }

    /// a/b.
    pub fn div(&self, ctx: &mut Ctx, h: usize, a: &Element, b: &Element) -> Res<Element> {
        let inverse = self.inverse(ctx, h, b)?;
        self.mul(ctx, h, a, &inverse)
    }

    /// The element p/1 for a polynomial p of height h.
    fn poly(&self, ctx: &mut Ctx, h: usize, p: ZPoly) -> Res<Element> {
        self.make(ctx, h, p, self.ring(h).one())
    }

    /// ∂p/∂v for variable index v (0 outermost) of a polynomial of height h.
    fn partial(&self, ctx: &mut Ctx, h: usize, p: &ZPoly, v: usize) -> Res<ZPoly> {
        let mut terms = Vec::with_capacity(p.terms().len());
        for t in p.terms() {
            ctx.tick(1)?;
            let e = t.powers[v];
            if e == 0 {
                continue;
            }
            let mut powers = t.powers.clone();
            powers[v] = e - 1;
            terms.push(Term {
                powers,
                coefficient: imul(ctx, &t.coefficient, &BigInt::from(e))?,
            });
        }
        self.ring(h).make(ctx, terms)
    }

    /// t′ for the generator at variable index v of height h (v = h − 1 is x, with x′ = 1), as an element of height h.
    fn generator_derivative(&self, ctx: &mut Ctx, h: usize, v: usize) -> Res<Element> {
        if v == h - 1 {
            return Ok(self.one(h));
        }
        // Variable index v of height h is t_{h−1−v}, whose level index is h − 2 − v and base height h − 1 − v.
        let level = &self.levels[h - 2 - v];
        let base = h - 1 - v;
        let rule = self.embed(ctx, base, h, &level.rule)?;
        match level.kind {
            Kind::Logarithmic => Ok(rule),
            Kind::Exponential => {
                let t = self.generator(ctx, base + 1)?;
                let t = self.embed(ctx, base + 1, h, &t)?;
                self.mul(ctx, h, &rule, &t)
            }
        }
    }

    /// D(p) for a polynomial p of height h: Σ over the variables of ∂p/∂v · v′.
    fn derive_poly(&self, ctx: &mut Ctx, h: usize, p: &ZPoly) -> Res<Element> {
        let mut out = self.zero(h);
        for v in 0..h {
            ctx.tick(1)?;
            let dp = self.partial(ctx, h, p, v)?;
            if dp.is_zero() {
                continue;
            }
            let dv = self.generator_derivative(ctx, h, v)?;
            let term = self.poly(ctx, h, dp)?;
            let term = self.mul(ctx, h, &term, &dv)?;
            out = self.add(ctx, h, &out, &term)?;
        }
        Ok(out)
    }

    /// D(a) for an element of height h: (D(N)·D − N·D(D)) / D².
    pub fn derive(&self, ctx: &mut Ctx, h: usize, a: &Element) -> Res<Element> {
        ctx.producer("derive")?;
        self.quotient_rule(ctx, h, a)
    }

    /// d/dx of an element of Q(x) (height one): x′ = 1 needs no evidence, so this is no producer (PORT4 G15a: the
    /// algebraic proofs differentiate their answers in replay).
    pub fn derive_x(&self, ctx: &mut Ctx, a: &Element) -> Res<Element> {
        demand(self.height() == 1, Code::DomainMismatch, "d/dx on Q(x) alone")?;
        self.quotient_rule(ctx, 1, a)
    }

    fn quotient_rule(&self, ctx: &mut Ctx, h: usize, a: &Element) -> Res<Element> {
        let dn = self.derive_poly(ctx, h, &a.num)?;
        if a.den == self.ring(h).one() {
            return Ok(dn);
        }
        let dd = self.derive_poly(ctx, h, &a.den)?;
        let (n, d) = (self.poly(ctx, h, a.num.clone())?, self.poly(ctx, h, a.den.clone())?);
        let left = self.mul(ctx, h, &dn, &d)?;
        let right = self.mul(ctx, h, &n, &dd)?;
        let top = self.sub(ctx, h, &left, &right)?;
        let square = self.mul(ctx, h, &d, &d)?;
        self.div(ctx, h, &top, &square)
    }

    /// An element of height h ≥ 2 as TypeScript sees it level by level: a fraction of polynomials in t_{h−1} over the
    /// field of height h − 1, the denominator monic, both lowest coefficient first.
    pub fn view(&self, ctx: &mut Ctx, h: usize, a: &Element) -> Res<(Vec<Element>, Vec<Element>)> {
        demand(h >= 1, Code::DomainMismatch, "tower view height")?;
        let r = self.ring(h);
        let (nc, dc) = (r.coefficients(ctx, &a.num)?, r.coefficients(ctx, &a.den)?);
        let lead = dc.last().cloned().unwrap_or_else(|| ZRing::new(h - 1).one());
        let convert = |ctx: &mut Ctx, cs: Vec<ZPoly>| -> Res<Vec<Element>> {
            let mut out = Vec::with_capacity(cs.len());
            for c in cs {
                out.push(if h == 1 {
                    self.make_rational(ctx, c, lead.clone())?
                } else {
                    self.make(ctx, h - 1, c, lead.clone())?
                });
            }
            Ok(out)
        };
        let n = convert(ctx, nc)?;
        let d = convert(ctx, dc)?;
        Ok((n, d))
    }

    /// A rational c/lead for constant polynomials of arity 0, held as an element with empty powers.
    fn make_rational(&self, ctx: &mut Ctx, c: ZPoly, lead: ZPoly) -> Res<Element> {
        let r = ZRing::new(0);
        let (cn, ln) = (c.leading(), lead.leading());
        if cn.is_zero() {
            return Ok(Element {
                num: r.zero(),
                den: r.one(),
            });
        }
        let g = igcd(ctx, &cn, &ln)?;
        let (mut n, mut d) = (iquot(ctx, &cn, &g)?, iquot(ctx, &ln, &g)?);
        if d.is_negative() {
            n = crate::integer::ineg(ctx, &n)?;
            d = crate::integer::ineg(ctx, &d)?;
        }
        Ok(Element {
            num: r.constant(n),
            den: r.constant(d),
        })
    }

    /// The element of height h whose view is (n, d): Σ n_i t^i / Σ d_j t^j.
    pub fn from_view(&self, ctx: &mut Ctx, h: usize, n: &[Element], d: &[Element]) -> Res<Element> {
        let side = |ctx: &mut Ctx, cs: &[Element]| -> Res<Element> {
            let mut acc = self.zero(h);
            for (i, c) in cs.iter().enumerate() {
                ctx.tick(1)?;
                let lifted = self.embed(ctx, h - 1, h, c)?;
                let power = self.monomial(ctx, h, i as u64)?;
                let term = self.mul(ctx, h, &lifted, &power)?;
                acc = self.add(ctx, h, &acc, &term)?;
            }
            Ok(acc)
        };
        let (top, bottom) = (side(ctx, n)?, side(ctx, d)?);
        self.div(ctx, h, &top, &bottom)
    }

    /// t_{h−1}^i (x^i for h = 1) as an element of height h.
    fn monomial(&self, ctx: &mut Ctx, h: usize, i: u64) -> Res<Element> {
        let mut powers = vec![0; h];
        powers[0] = i;
        let num = self.ring(h).make(
            ctx,
            vec![Term {
                powers,
                coefficient: BigInt::ONE,
            }],
        )?;
        Ok(Element {
            num,
            den: self.ring(h).one(),
        })
    }

    /// The monic GCD of two polynomials in z over the field of height h (lowest coefficient first; empty for two
    /// zeros), as TypeScript's `polynomialGcd`: both are cleared of denominators into Z[z, …] (z outermost), their GCD
    /// is taken there ([`zgcd`]), and the result is made monic in z.
    pub fn poly_gcd(&self, ctx: &mut Ctx, h: usize, a: &[Element], b: &[Element]) -> Res<Vec<Element>> {
        let (ca, cb) = (self.clear(ctx, h, a)?, self.clear(ctx, h, b)?);
        let outer = ZRing::new(h + 1);
        let g = zgcd(ctx, &outer, &ca, &cb)?;
        if g.is_zero() {
            return Ok(Vec::new());
        }
        let cs = outer.coefficients(ctx, &g)?;
        let lead = cs.last().cloned().unwrap_or_else(|| self.ring(h).one());
        let mut out = Vec::with_capacity(cs.len());
        for c in cs {
            out.push(self.make(ctx, h, c, lead.clone())?);
        }
        Ok(out)
    }

    /// Σ c_i z^i times the lcm of the c_i's denominators, in Z[z, …] (z outermost).
    fn clear(&self, ctx: &mut Ctx, h: usize, cs: &[Element]) -> Res<ZPoly> {
        let r = self.ring(h);
        let mut l = r.one();
        for c in cs {
            if c.num.is_zero() {
                continue;
            }
            let g = zgcd(ctx, &r, &l, &c.den)?;
            let reduced = r.exact_divide(ctx, &l, &g)?;
            l = r.mul(ctx, &reduced, &c.den)?;
        }
        let outer = ZRing::new(h + 1);
        let mut acc = outer.zero();
        for (i, c) in cs.iter().enumerate() {
            if c.num.is_zero() {
                continue;
            }
            let q = r.exact_divide(ctx, &l, &c.den)?;
            let n = r.mul(ctx, &c.num, &q)?;
            let lifted = outer.lift(ctx, &n, i as u64)?;
            acc = outer.add(ctx, &acc, &lifted)?;
        }
        Ok(acc)
    }

    /// The canonical text of an element: `<terms>//<terms>`, numerator then denominator, each term `e_1.e_2…:c` with the
    /// exponents outermost first (t_{h−1} … x) and the terms in descending lexicographic order. TypeScript's nested
    /// text expands shared constants (1 at height h prints 2^h times), so the vectors use this flat form: the same
    /// canonical element, linear in its size.
    pub fn text(&self, ctx: &mut Ctx, a: &Element) -> Res<String> {
        let side = |ctx: &mut Ctx, p: &ZPoly| -> Res<String> {
            let mut parts = Vec::with_capacity(p.terms().len());
            for t in p.terms() {
                ctx.tick(1)?;
                let powers: Vec<String> = t.powers.iter().map(|e| format!("{e}")).collect();
                parts.push(format!("{}:{}", powers.join("."), t.coefficient.to_string_decimal()));
            }
            Ok(format!("<{}>", parts.join("|")))
        };
        Ok(format!("{}//{}", side(ctx, &a.num)?, side(ctx, &a.den)?))
    }

    /// Reads [`Tower::text`] for height h (any representative: it is made canonical).
    pub fn parse(&self, ctx: &mut Ctx, h: usize, text: &str) -> Res<Element> {
        let Some((n, d)) = text.split_once("//") else {
            return fail(Code::InvalidInput, "tower element text");
        };
        let side = |ctx: &mut Ctx, s: &str| -> Res<ZPoly> {
            let Some(inner) = s.strip_prefix('<').and_then(|s| s.strip_suffix('>')) else {
                return fail(Code::InvalidInput, "tower polynomial text");
            };
            let mut terms = Vec::new();
            for part in inner.split('|').filter(|p| !p.is_empty()) {
                ctx.tick(1)?;
                let Some((powers, c)) = part.split_once(':') else {
                    return fail(Code::InvalidInput, "tower term text");
                };
                let mut exponents = Vec::with_capacity(h);
                for e in powers.split('.').filter(|e| !e.is_empty()) {
                    let Ok(e) = e.parse::<u64>() else {
                        return fail(Code::InvalidInput, "tower exponent text");
                    };
                    exponents.push(e);
                }
                demand(exponents.len() == h, Code::InvalidInput, "tower term arity")?;
                terms.push(Term {
                    powers: exponents,
                    coefficient: crate::integer::iparse(ctx, c)?,
                });
            }
            self.ring(h).make(ctx, terms)
        };
        let (num, den) = (side(ctx, n)?, side(ctx, d)?);
        self.make(ctx, h, num, den)
    }
}

#[cfg(test)]
mod tests;
