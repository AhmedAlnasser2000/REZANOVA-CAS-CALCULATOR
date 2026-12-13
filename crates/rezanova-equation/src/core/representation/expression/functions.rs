// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Function applications and their canonical folds (part of `representation/expression.ts`).

use super::*;

impl ExpressionStore {
    // ---- functions ----

    /// A function application.
    pub fn apply(&mut self, func: Func, arg: ExprId) -> Res<ExprId> {
        let v = self.number_of(arg);
        if let Some(v) = &v {
            let zero = v.num.is_zero();
            let one = is_one(v);
            if func == Func::Abs {
                let a = if v.num.is_negative() {
                    rational(&mut self.ctx, -&v.num, v.den.clone())?
                } else {
                    v.clone()
                };
                return self.number(a);
            }
            if zero && matches!(func, Func::Exp | Func::Cos) {
                return self.integer(1);
            }
            if zero && matches!(func, Func::Sin | Func::Tan | Func::Asin | Func::Atan) {
                return self.integer(0);
            }
            if one && matches!(func, Func::Log | Func::Acos) {
                return self.integer(0);
            }
        }
        if func == Func::Abs && matches!(self.node(arg), Node::Apply { func: Func::Abs, .. }) {
            return Ok(arg);
        }
        if func == Func::Lambertw && matches!(&v, Some(v) if v.num.is_zero()) {
            return self.integer(0);
        }
        if matches!(func, Func::Lambertw | Func::Lambertwm1) {
            // W(s·e^s) = s for rational s on the matching branch (s ≥ −1 for W₀, s ≤ −1 for W₋₁).
            let (coefficient, rest) = self.split_coefficient(arg)?;
            if let Node::Apply {
                func: Func::Exp,
                arg: inner,
            } = self.node(rest)
                && let Some(s) = self.number_of(*inner)
                && s.num == coefficient.num
                && s.den == coefficient.den
            {
                let sum = &s.num + &s.den;
                let at_least_minus_one = !sum.is_negative();
                let at_most_minus_one = !sum.is_positive();
                if (func == Func::Lambertw && at_least_minus_one) || (func == Func::Lambertwm1 && at_most_minus_one) {
                    return self.number(s);
                }
            }
        }
        if func == Func::Log
            && let Some(folded) = self.fold_log(arg)?
        {
            return Ok(folded);
        }
        if func == Func::Exp
            && let Some(folded) = self.fold_exp(arg)?
        {
            return Ok(folded);
        }
        if let Some(v) = &v
            && matches!(func, Func::Asin | Func::Acos | Func::Atan)
            && let Some(folded) = self.arc_special(func, v)?
        {
            return Ok(folded);
        }
        if matches!(func, Func::Sin | Func::Cos | Func::Tan)
            && let Some(folded) = self.fold_trig(func, arg)?
        {
            return Ok(folded);
        }
        let key = format!("f:{}:{arg}", func.name());
        let text = format!("f|{}|{}", func.name(), self.digest(arg));
        let total = func.total() && self.is_total(arg);
        self.make(key, Node::Apply { func, arg }, &text, &[arg], total)
    }

    /// c when id is c·π (or π itself).
    pub(super) fn pi_coefficient(&mut self, id: ExprId) -> Res<Option<Rational>> {
        match self.node(id) {
            Node::Constant(Constant::Pi) => Ok(Some(rational(&mut self.ctx, BigInt::ONE, BigInt::ONE)?)),
            Node::Mul(args) if args.len() == 2 => {
                let c = self.number_of(args[0]);
                let pi = matches!(self.node(args[1]), Node::Constant(Constant::Pi));
                Ok(if pi { c } else { None })
            }
            _ => Ok(None),
        }
    }

    /// c reduced by whole periods into (−p/2, p/2].
    pub(super) fn reduce_modulo(&mut self, c: &Rational, p: i64) -> Res<Rational> {
        let den = c.den.clone();
        let big_p = &BigInt::from(p) * &den;
        let mut num = ((&c.num % &big_p) + &big_p) % &big_p; // [0, p)
        if &BigInt::from(2) * &num > big_p {
            num = &num - &big_p;
        }
        rational(&mut self.ctx, num, den)
    }

    /// sin(qπ) for q ∈ (−1, 1] at the classic special angles (multiples of π/6 and π/4); None elsewhere.
    pub(super) fn sin_special(&mut self, q: &Rational) -> Res<Option<ExprId>> {
        let negative = q.num.is_negative();
        let mut a = rational(&mut self.ctx, q.num.abs(), q.den.clone())?;
        if &BigInt::from(2) * &a.num > a.den {
            a = rational(&mut self.ctx, &a.den - &a.num, a.den.clone())?; // sin(π − x) = sin x
        }
        let key = rat_text(&a);
        let half_value = rational(&mut self.ctx, BigInt::ONE, BigInt::from(2))?;
        let half = self.number(half_value)?;
        let value = match key.as_str() {
            "0/1" => Some(self.integer(0)?),
            "1/6" => Some(half),
            "1/4" => {
                let two = self.integer(2)?;
                let r = self.sqrt(two)?;
                Some(self.mul(&[half, r])?)
            }
            "1/3" => {
                let three = self.integer(3)?;
                let r = self.sqrt(three)?;
                Some(self.mul(&[half, r])?)
            }
            "1/2" => Some(self.integer(1)?),
            _ => None,
        };
        match value {
            Some(v) if negative => Ok(Some(self.neg(v)?)),
            other => Ok(other),
        }
    }

    /// sin/cos/tan: a π-multiple term of the argument is reduced by whole periods (2π, or π for tan), and the
    /// classic special angles are exact. Value- and domain-preserving over ℝ and ℂ.
    pub(super) fn fold_trig(&mut self, func: Func, arg: ExprId) -> Res<Option<ExprId>> {
        let terms = match self.node(arg) {
            Node::Add(args) => args.clone(),
            _ => vec![arg],
        };
        let mut found = None;
        for (j, t) in terms.iter().enumerate() {
            if let Some(c) = self.pi_coefficient(*t)? {
                found = Some((j, c));
                break;
            }
        }
        let Some((j, c)) = found else { return Ok(None) };
        let reduced = self.reduce_modulo(&c, if func == Func::Tan { 1 } else { 2 })?;
        if terms.len() == 1 {
            if func == Func::Sin
                && let Some(v) = self.sin_special(&reduced)?
            {
                return Ok(Some(v));
            }
            if func == Func::Cos {
                let quarter = self.cos_shift(&reduced)?;
                if let Some(v) = self.sin_special(&quarter)? {
                    return Ok(Some(v));
                }
            }
            if func == Func::Tan && &BigInt::from(2) * &reduced.num != reduced.den {
                let s = self.sin_special(&reduced)?;
                let quarter = self.cos_shift(&reduced)?;
                let co = self.sin_special(&quarter)?;
                if let (Some(s), Some(co)) = (s, co) {
                    return Ok(Some(self.div(s, co)?));
                }
            }
        }
        if reduced.num == c.num && reduced.den == c.den {
            return Ok(None);
        }
        let mut parts: Vec<ExprId> = terms
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != j)
            .map(|(_, t)| *t)
            .collect();
        if !reduced.num.is_zero() {
            let rn = self.number(reduced)?;
            let pi = self.pi()?;
            parts.push(self.mul(&[rn, pi])?);
        }
        let inner = if parts.is_empty() {
            self.integer(0)?
        } else {
            self.add(&parts)?
        };
        Ok(Some(self.apply(func, inner)?))
    }

    /// (1/2 − reduced) reduced modulo 2: cos(qπ) = sin((1/2 − q)π).
    pub(super) fn cos_shift(&mut self, reduced: &Rational) -> Res<Rational> {
        let half = rational(&mut self.ctx, BigInt::ONE, BigInt::from(2))?;
        let d = r_subtract(&mut self.ctx, &half, reduced)?;
        self.reduce_modulo(&d, 2)
    }

    /// asin, acos, atan at the rational special values (±1/2, ±1, 0).
    pub(super) fn arc_special(&mut self, func: Func, v: &Rational) -> Res<Option<ExprId>> {
        let key = rat_text(v);
        let hit: Option<(i64, i64)> = match (func, key.as_str()) {
            (Func::Asin, "1/2") => Some((1, 6)),
            (Func::Asin, "-1/2") => Some((-1, 6)),
            (Func::Asin, "1/1") => Some((1, 2)),
            (Func::Asin, "-1/1") => Some((-1, 2)),
            (Func::Acos, "0/1") => Some((1, 2)),
            (Func::Acos, "1/2") => Some((1, 3)),
            (Func::Acos, "-1/2") => Some((2, 3)),
            (Func::Acos, "-1/1") => Some((1, 1)),
            (Func::Atan, "1/1") => Some((1, 4)),
            (Func::Atan, "-1/1") => Some((-1, 4)),
            _ => None,
        };
        let Some((n, d)) = hit else { return Ok(None) };
        let q = rational(&mut self.ctx, BigInt::from(n), BigInt::from(d))?;
        let qn = self.number(q)?;
        let pi = self.pi()?;
        Ok(Some(self.mul(&[qn, pi])?))
    }

    /// Canonical number-only logarithms (value-preserving for positive arguments).
    pub(super) fn fold_log(&mut self, arg: ExprId) -> Res<Option<ExprId>> {
        match self.node(arg).clone() {
            Node::Number(v) if v.num.is_positive() => {
                let (p, q) = (v.num.clone(), v.den.clone());
                if p == q {
                    return Ok(Some(self.integer(0)?));
                }
                if p < q {
                    let inv = rational(&mut self.ctx, q, p)?;
                    let n = self.number(inv)?;
                    let l = self.log(n)?;
                    return Ok(Some(self.neg(l)?));
                }
                // q = r^m with m = gcd of the perfect-power exponents of numerator and denominator.
                let (_, a) = perfect_power(&mut self.ctx, &p)?;
                let m = if q.is_one() {
                    a
                } else {
                    let (_, b) = perfect_power(&mut self.ctx, &q)?;
                    let g = igcd(&mut self.ctx, &BigInt::from(a), &BigInt::from(b))?;
                    g.to_i64().unwrap_or(1) as u64
                };
                if m <= 1 {
                    return Ok(None);
                }
                let rn = iroot(&mut self.ctx, &p, m)?;
                let rd = if q.is_one() {
                    BigInt::ONE
                } else {
                    iroot(&mut self.ctx, &q, m)?
                };
                let r = rational(&mut self.ctx, rn, rd)?;
                let mi = self.integer(m)?;
                let rn = self.number(r)?;
                let l = self.log(rn)?;
                Ok(Some(self.mul(&[mi, l])?))
            }
            // log(q^c) = c·log q for rational q > 0 and real rational c.
            Node::Pow { base, exponent } => {
                if matches!(self.number_value(base), Some(b) if b.num.is_positive())
                    && self.number_value(exponent).is_some()
                {
                    let l = self.log(base)?;
                    return Ok(Some(self.mul(&[exponent, l])?));
                }
                Ok(None)
            }
            // log(exp c) = c for a real constant c.
            Node::Apply {
                func: Func::Exp,
                arg: inner,
            } if self.is_real_constant(inner) => Ok(Some(inner)),
            _ => Ok(None),
        }
    }

    /// exp(c·log A + rest) = A^c·exp(rest) for rational c and a positive constant A; exp(q·π·i + rest): q reduced by
    /// whole turns into (−1, 1], and cos qπ + i·sin qπ at the classic special angles.
    pub(super) fn fold_exp(&mut self, arg: ExprId) -> Res<Option<ExprId>> {
        let terms = match self.node(arg) {
            Node::Add(args) => args.clone(),
            _ => vec![arg],
        };
        let mut kept = Vec::new();
        let mut factors = Vec::new();
        let mut turn: Option<Rational> = None;
        for t in terms {
            let (coefficient, rest) = self.split_coefficient(t)?;
            let r = self.node(rest).clone();
            let positive = matches!(&r, Node::Apply { func: Func::Log, arg: a }
                if matches!(self.number_value(*a), Some(v) if v.num.is_positive()));
            let positive_constant =
                matches!(&r, Node::Apply { func: Func::Log, arg: a } if self.is_positive_constant(*a));
            let is_pi = |s: &ExpressionStore, x: ExprId| matches!(s.node(x), Node::Constant(Constant::Pi));
            let is_i = |s: &ExpressionStore, x: ExprId| matches!(s.node(x), Node::Constant(Constant::I));
            // exp(c·log A) = A^c also for a positive constant A other than a number (π, e^a, …): same value, total.
            if positive || positive_constant {
                let base = match &r {
                    Node::Apply { arg: a, .. } => *a,
                    _ => rest,
                };
                let cn = self.number(coefficient)?;
                factors.push(self.pow(base, cn)?);
            } else if let Node::Mul(args) = &r
                && args.len() == 2
                && is_pi(self, args[0]) != is_pi(self, args[1])
                && args.iter().all(|a| is_pi(self, *a) || is_i(self, *a))
            {
                turn = Some(match turn {
                    Some(prior) => r_add(&mut self.ctx, &prior, &coefficient)?,
                    None => coefficient,
                });
            } else {
                kept.push(t);
            }
        }
        if let Some(turn) = &turn {
            let reduced = self.reduce_modulo(turn, 2)?;
            let rn = self.number(reduced.clone())?;
            let pi = self.pi()?;
            let angle = self.mul(&[rn, pi])?;
            let c = self.cos(angle)?;
            let s = self.sin(angle)?;
            let plain = |st: &ExpressionStore, x: ExprId| {
                !matches!(
                    st.node(x),
                    Node::Apply {
                        func: Func::Sin | Func::Cos,
                        ..
                    }
                )
            };
            let same = reduced.num == turn.num && reduced.den == turn.den;
            if plain(self, c) && plain(self, s) {
                if matches!(self.number_value(s), Some(v) if v.num.is_zero()) {
                    factors.push(c);
                } else {
                    let i = self.imaginary_unit()?;
                    let is = self.mul(&[i, s])?;
                    factors.push(self.add(&[c, is])?);
                }
            } else if !same {
                let i = self.imaginary_unit()?;
                kept.push(self.mul(&[angle, i])?);
            } else {
                let tn = self.number(turn.clone())?;
                let pi = self.pi()?;
                let i = self.imaginary_unit()?;
                kept.push(self.mul(&[tn, pi, i])?);
            }
            if factors.is_empty() {
                if same {
                    return Ok(None);
                }
                let sum = self.add(&kept)?;
                return Ok(Some(self.exp(sum)?));
            }
        }
        if factors.is_empty() {
            return Ok(None);
        }
        let rest = self.add(&kept)?;
        if !matches!(self.number_value(rest), Some(v) if v.num.is_zero()) {
            let e = self.exp(rest)?;
            factors.push(e);
        }
        Ok(Some(self.mul(&factors)?))
    }

    /// exp(a).
    pub fn exp(&mut self, a: ExprId) -> Res<ExprId> {
        self.apply(Func::Exp, a)
    }

    /// log(a).
    pub fn log(&mut self, a: ExprId) -> Res<ExprId> {
        self.apply(Func::Log, a)
    }

    /// log_b(a) = log(a)/log(b).
    pub fn log_base(&mut self, a: ExprId, b: ExprId) -> Res<ExprId> {
        let la = self.log(a)?;
        let lb = self.log(b)?;
        self.div(la, lb)
    }

    /// sin(a).
    pub fn sin(&mut self, a: ExprId) -> Res<ExprId> {
        self.apply(Func::Sin, a)
    }

    /// cos(a).
    pub fn cos(&mut self, a: ExprId) -> Res<ExprId> {
        self.apply(Func::Cos, a)
    }

    /// tan(a).
    pub fn tan(&mut self, a: ExprId) -> Res<ExprId> {
        self.apply(Func::Tan, a)
    }

    /// |a|.
    pub fn abs(&mut self, a: ExprId) -> Res<ExprId> {
        self.apply(Func::Abs, a)
    }
}
