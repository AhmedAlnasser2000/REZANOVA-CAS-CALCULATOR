//! PORT3 G5a's evidence vectors (`tools/integration-port/vectors-g5a.ts`): for the inputs of the G3 vectors, Rust's
//! evidence printed in `evidence-text.ts`'s canonical text must equal TypeScript's byte for byte (tower terms only;
//! Rust's own certificates are left out on both sides), and each piece of evidence must pass Rust's verifier with
//! every producer forbidden.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::g3a::{from_rules, polynomial};
use super::g3b1::{certified, code, conditions_text, relation};
use super::g3b2b::{elements, polynomials};
use super::g3c::{construction, rebuilt};
use super::{R, ctx, err, q};
use crate::execution::Ctx;
use crate::poly::{Bezout, Division, Poly};
use crate::rational::Rational;
use crate::tower::{Element, Tower};
use crate::tower_admission::{
    Admission, RecursiveAdmission, StructuredAdmission, admit_recursive, admit_structured, verify_recursive_admission,
    verify_structured_admission,
};
use crate::tower_derivative::Derivative;
use crate::tower_field::level_ring;
use crate::tower_poles::{
    ConstantExtraction, FractionValuation, PoleResonance, TowerRoots, Valuation, extract_constant,
    normal_pole_resonance, verify_constant, verify_normal_pole_resonance,
};
use crate::tower_rde::{
    DenominatorBound, PoleKind, PolynomialEquation, RdePair, WeakNormalization, bound_denominator, normalize_rde,
    polynomial_equation, verify_denominator_bound, verify_normalization, verify_polynomial_equation,
};
use crate::tower_rde_check::{verify_degree, verify_homogeneous, verify_limited, verify_parametric, verify_polynomial};
use crate::tower_rde_solve::{
    DegreeBound, Family, Homogeneous, HomogeneousRoute, Limited, Parametric, bound_degree, solve_compact_limited,
    solve_compact_parametric, solve_homogeneous, solve_limited, solve_parametric, solve_polynomial,
};
use crate::tower_relations::{
    Descent, Membership, Resonance, Route, TowerRelations, hyperexponential_resonance, tower_membership,
    tower_relations, verify_membership, verify_resonance, verify_tower_relations,
};
use crate::tower_spde::{CoefficientStep, PolynomialSolution, SpdeStep};

/// The canonical text of evidence over one tower.
pub(super) struct Text<'a> {
    pub(super) c: &'a mut Ctx,
    pub(super) t: &'a Tower,
}

pub(super) fn l(xs: Vec<String>) -> String {
    format!("[{}]", xs.join(" "))
}

pub(super) fn qs(vs: &[Rational]) -> String {
    let s = vs.iter().map(q).collect::<Vec<_>>().join(",");
    if s.is_empty() { String::from("-") } else { s }
}

pub(super) fn opt<T>(x: Option<&T>, f: impl FnOnce(&T) -> R<String>) -> R<String> {
    x.map_or_else(|| Ok(String::from("-")), f)
}

pub(super) fn flag(b: bool) -> String {
    String::from(if b { "1" } else { "0" })
}

impl Text<'_> {
    pub(super) fn el(&mut self, e: &Element) -> R<String> {
        self.t.text(self.c, e).map_err(err)
    }
    pub(super) fn els(&mut self, es: &[Element]) -> R<String> {
        let mut out = Vec::with_capacity(es.len());
        for e in es {
            out.push(self.el(e)?);
        }
        Ok(l(out))
    }
    pub(super) fn poly(&mut self, p: &Poly<Element>) -> R<String> {
        self.els(p.coefficients())
    }
    pub(super) fn div(&mut self, d: &Division<Element>) -> R<String> {
        Ok(l(alloc::vec![self.poly(&d.quotient)?, self.poly(&d.remainder)?]))
    }
    pub(super) fn divs(&mut self, ds: &[Division<Element>]) -> R<String> {
        let mut out = Vec::with_capacity(ds.len());
        for d in ds {
            out.push(self.div(d)?);
        }
        Ok(l(out))
    }
    pub(super) fn bez(&mut self, b: &Bezout<Element>) -> R<String> {
        Ok(l(alloc::vec![self.poly(&b.gcd)?, self.poly(&b.s)?, self.poly(&b.t)?]))
    }
    pub(super) fn der(&mut self, d: &Derivative) -> R<String> {
        Ok(l(alloc::vec![self.el(&d.input)?, self.el(&d.derivative)?]))
    }
    pub(super) fn ders(&mut self, ds: &[Derivative]) -> R<String> {
        let mut out = Vec::with_capacity(ds.len());
        for d in ds {
            out.push(self.der(d)?);
        }
        Ok(l(out))
    }
    pub(super) fn val(&mut self, v: &Valuation) -> R<String> {
        let order = v.order.map_or(String::from("-"), |o| o.to_string());
        Ok(l(alloc::vec![order, self.poly(&v.unit)?, self.divs(&v.divisions)?]))
    }
    pub(super) fn fval(&mut self, f: &FractionValuation) -> R<String> {
        let order = f.order.map_or(String::from("-"), |o| o.to_string());
        Ok(l(alloc::vec![
            order,
            self.val(&f.numerator)?,
            self.val(&f.denominator)?
        ]))
    }
    pub(super) fn roots(r: &TowerRoots) -> String {
        match &r.roots {
            None => String::from("all"),
            Some(rs) => l(rs.iter().map(ToString::to_string).collect()),
        }
    }
    pub(super) fn pole(&mut self, r: &PoleResonance) -> R<String> {
        Ok(l(alloc::vec![
            self.fval(&r.valuation)?,
            self.der(&r.derivative)?,
            self.bez(&r.normal)?,
            self.bez(&r.inverse)?,
            self.div(&r.residue)?,
            self.div(&r.derivative_remainder)?,
            self.els(&r.indicial)?,
            Self::roots(&r.roots),
            r.positive.as_ref().map_or(String::from("-"), ToString::to_string),
        ]))
    }
    pub(super) fn constant(&mut self, e: &ConstantExtraction) -> R<String> {
        Ok(l(alloc::vec![self.divs(&e.divisions)?, q(&e.constant)]))
    }
    pub(super) fn conditions(&mut self, cs: &crate::conditions::Conditions) -> R<String> {
        conditions_text(self.c, self.t, cs)
    }
    pub(super) fn descent(&mut self, d: &Descent) -> R<String> {
        let mut factors = Vec::with_capacity(d.factors.len());
        for f in &d.factors {
            factors.push(l(alloc::vec![
                self.poly(&f.polynomial)?,
                self.der(&f.derivative)?,
                self.bez(&f.normal)?,
                self.el(&f.log_derivative)?,
            ]));
        }
        let mut quotients = Vec::with_capacity(d.quotients.len());
        for p in &d.quotients {
            quotients.push(self.poly(p)?);
        }
        Ok(l(alloc::vec![
            l(factors),
            self.poly(&d.denominator)?,
            l(quotients),
            self.divs(&d.divisions)?,
            self.els(&d.lower)?,
        ]))
    }
    pub(super) fn relations(&mut self, r: &TowerRelations) -> R<String> {
        let mut levels = Vec::with_capacity(r.levels.len());
        for level in &r.levels {
            let route = match &level.route {
                Route::Rational(_) => String::from("rational"),
                Route::Recursive(d) => self.descent(d)?,
            };
            levels.push(l(alloc::vec![
                self.els(&level.inputs)?,
                self.ders(&level.factors)?,
                l(level.basis.iter().map(relation).collect()),
                self.conditions(&level.conditions)?,
                route,
            ]));
        }
        Ok(l(levels))
    }
    pub(super) fn membership(&mut self, m: &Membership) -> R<String> {
        Ok(l(alloc::vec![
            self.relations(&m.relations)?,
            m.witness.as_ref().map_or(String::from("-"), relation),
            flag(m.radical),
            flag(m.actual),
        ]))
    }
    pub(super) fn resonance(&mut self, r: &Resonance) -> R<String> {
        let relations = match &r.relations {
            None => String::from("ratio"),
            Some(rel) => self.relations(rel)?,
        };
        Ok(l(alloc::vec![
            relations,
            r.exponent.as_ref().map_or(String::from("-"), q),
            r.witness.as_ref().map_or(String::from("-"), relation),
            flag(r.actual),
        ]))
    }
    pub(super) fn normalization(&mut self, n: &WeakNormalization) -> R<String> {
        let mut poles = Vec::with_capacity(n.poles.len());
        for p in &n.poles {
            let resonance = opt(p.resonance.as_ref(), |r| self.pole(r))?;
            poles.push(l(alloc::vec![
                self.poly(&p.factor)?,
                self.fval(&p.valuation)?,
                resonance
            ]));
        }
        Ok(l(alloc::vec![
            l(poles),
            self.el(&n.gauge)?,
            self.der(&n.derivative)?,
            self.el(&n.coefficient)?,
            self.els(&n.forcing)?,
        ]))
    }
    pub(super) fn denominator(&mut self, d: &DenominatorBound) -> R<String> {
        let mut poles = Vec::with_capacity(d.poles.len());
        for p in &d.poles {
            let mut forcing = Vec::with_capacity(p.forcing.len());
            for f in &p.forcing {
                forcing.push(self.fval(f)?);
            }
            let normal = match &p.normal {
                None => String::from("-"),
                Some((der, bez)) => l(alloc::vec![self.der(der)?, self.bez(bez)?]),
            };
            poles.push(l(alloc::vec![
                self.poly(&p.factor)?,
                String::from(if p.kind == PoleKind::Normal { "n" } else { "s" }),
                self.fval(&p.coefficient)?,
                l(forcing),
                normal,
                opt(p.residue.as_ref(), |r| self.pole(r))?,
                opt(p.special.as_ref(), |r| self.resonance(r))?,
                p.bound.to_string(),
            ]));
        }
        Ok(l(alloc::vec![l(poles), self.poly(&d.denominator)?]))
    }
    pub(super) fn equation(&mut self, e: &PolynomialEquation) -> R<String> {
        let mut c = Vec::with_capacity(e.c.len());
        for p in &e.c {
            c.push(self.poly(p)?);
        }
        Ok(l(alloc::vec![
            self.poly(&e.common)?,
            self.divs(&e.quotients)?,
            self.der(&e.derivative)?,
            self.poly(&e.a)?,
            self.poly(&e.b)?,
            l(c),
        ]))
    }
    pub(super) fn pair(&mut self, p: &RdePair) -> R<String> {
        Ok(l(alloc::vec![
            qs(&p.coefficients),
            self.el(&p.value)?,
            self.el(&p.derivative)?
        ]))
    }
    pub(super) fn pairs(&mut self, ps: &[RdePair]) -> R<String> {
        let mut out = Vec::with_capacity(ps.len());
        for p in ps {
            out.push(self.pair(p)?);
        }
        Ok(l(out))
    }
    pub(super) fn family(&mut self, f: Option<&Family>) -> R<String> {
        opt(f, |g| {
            Ok(l(alloc::vec![self.pair(&g.particular)?, self.pairs(&g.directions)?]))
        })
    }
    pub(super) fn spde(&mut self, s: &SpdeStep) -> R<String> {
        let mut forcing = Vec::with_capacity(s.forcing.len());
        for d in &s.forcing {
            forcing.push(self.div(d)?);
        }
        Ok(l(alloc::vec![
            self.bez(&s.gcd)?,
            self.div(&s.a)?,
            self.div(&s.b)?,
            l(forcing),
            opt(s.inverse.as_ref(), |b| self.bez(b))?,
            self.divs(&s.residues)?,
            self.divs(&s.quotients)?,
            self.ders(&s.derivatives)?,
            opt(s.derivative_a.as_ref(), |d| self.der(d))?,
        ]))
    }
    pub(super) fn step(&mut self, s: &CoefficientStep) -> R<String> {
        Ok(match s {
            CoefficientStep::Truncate { degree, .. } => l(alloc::vec![String::from("truncate"), degree.to_string()]),
            CoefficientStep::Dominant {
                degree,
                corrections,
                derivatives,
            } => l(alloc::vec![
                String::from("dominant"),
                degree.to_string(),
                self.els(corrections)?,
                self.ders(derivatives)?,
            ]),
            CoefficientStep::Parent {
                degree,
                parent,
                derivatives,
            } => l(alloc::vec![
                String::from("parent"),
                degree.to_string(),
                self.homogeneous(parent)?,
                self.ders(derivatives)?,
            ]),
        })
    }
    pub(super) fn solution(&mut self, p: &PolynomialSolution) -> R<String> {
        let mut spde = Vec::with_capacity(p.spde.len());
        for s in &p.spde {
            spde.push(self.spde(s)?);
        }
        let mut steps = Vec::with_capacity(p.coefficients.len());
        for s in &p.coefficients {
            steps.push(self.step(s)?);
        }
        let mut basis = Vec::with_capacity(p.basis.len());
        for m in &p.basis {
            basis.push(l(alloc::vec![qs(&m.coefficients), self.el(&m.value)?]));
        }
        Ok(l(alloc::vec![l(spde), l(steps), l(basis)]))
    }
    pub(super) fn degree(&mut self, d: &DegreeBound) -> R<String> {
        Ok(l(alloc::vec![
            d.baseline.to_string(),
            d.bound.to_string(),
            opt(d.membership.as_ref(), |m| self.membership(m))?,
            opt(d.limited.as_deref(), |x| self.limited(x))?,
            opt(d.hyper.as_ref(), |r| self.resonance(r))?,
        ]))
    }
    pub(super) fn homogeneous(&mut self, h: &Homogeneous) -> R<String> {
        let route = match &h.route {
            HomogeneousRoute::Rational(_) => String::from("rational"),
            HomogeneousRoute::Recursive(red) => l(alloc::vec![
                self.normalization(&red.normalization)?,
                self.denominator(&red.denominator)?,
                self.equation(&red.equation)?,
                self.solution(&red.polynomial)?,
            ]),
        };
        let degree = opt(h.degree.as_ref(), |d| self.degree(d))?;
        Ok(l(alloc::vec![route, degree, self.pairs(&h.basis)?]))
    }
    pub(super) fn parametric(&mut self, p: &Parametric) -> R<String> {
        Ok(l(alloc::vec![
            self.homogeneous(&p.homogeneous)?,
            self.family(p.family.as_ref())?,
            self.conditions(&p.conditions)?,
        ]))
    }
    pub(super) fn limited(&mut self, x: &Limited) -> R<String> {
        let mut normalized = Vec::with_capacity(x.normalized.len());
        for (e, p) in &x.normalized {
            normalized.push(l(alloc::vec![self.constant(e)?, self.pair(p)?]));
        }
        Ok(l(alloc::vec![
            self.parametric(&x.rde)?,
            l(normalized),
            self.family(x.family.as_ref())?,
            self.conditions(&x.conditions)?,
        ]))
    }
    pub(super) fn recursive_admission(&mut self, e: &RecursiveAdmission) -> R<String> {
        Ok(l(alloc::vec![
            opt(e.derivative.as_ref(), |d| self.der(d))?,
            self.el(&e.rate)?,
            opt(e.primitive.as_deref(), |x| self.limited(x))?,
            opt(e.hyperexponential.as_ref(), |m| self.membership(m))?,
            flag(e.admitted),
            self.conditions(&e.conditions)?,
        ]))
    }
    pub(super) fn structured_admission(&mut self, e: &StructuredAdmission) -> R<String> {
        Ok(l(alloc::vec![
            self.der(&e.derivative)?,
            self.el(&e.rate)?,
            e.particular.as_ref().map_or(String::from("-"), |p| qs(p)),
            opt(e.additive.as_ref(), |d| self.der(d))?,
            opt(e.membership.as_ref(), |m| self.membership(m))?,
            flag(e.admitted),
            self.conditions(&e.conditions)?,
        ]))
    }
}

/// Checks evidence with every producer forbidden: the verifier must accept it.
pub(super) fn checked(check: impl FnOnce(&mut Ctx) -> crate::execution::Res<()>) -> R<()> {
    let mut v = ctx();
    v.forbid_producers();
    check(&mut v).map_err(|e| format!("verifier refused: {}", err(e)))
}

/// One vector's evidence text, its evidence checked.
fn run(c: &mut Ctx, op: &str, f: &[&str]) -> R<String> {
    macro_rules! produce {
        ($e:expr) => {
            match $e {
                Ok(v) => v,
                Err(e) => return Ok(code(e)),
            }
        };
    }
    let h: usize = f[0].parse().map_err(|_| format!("not a height: {}", f[0]))?;
    if op == "pole" || op == "const" {
        let t = if f[1] == "-" {
            Tower { levels: Vec::new() }
        } else {
            from_rules(c, f[1])?
        };
        let a = t.parse(c, h, f[2]).map_err(err)?;
        if op == "const" {
            let e = produce!(extract_constant(c, &t, h, &a));
            checked(|v| verify_constant(v, &t, h, &a, &e))?;
            return Text { c, t: &t }.constant(&e);
        }
        let cs = polynomial(c, &t, h - 1, f[3])?;
        let prime = level_ring(&t, h).map_err(err)?.make(c, cs).map_err(err)?;
        let e = produce!(normal_pole_resonance(c, &t, h, &a, &prime));
        checked(|v| verify_normal_pole_resonance(v, &t, h, &a, &prime, &e))?;
        return Text { c, t: &t }.pole(&e);
    }
    if op == "radm" || op == "sadm" {
        let parent = rebuilt(c, f[1], f[2])?;
        let t = parent.tower().clone();
        let argument = t.parse(c, h, f[5]).map_err(err)?;
        let built = construction(f[4], argument)?;
        if op == "radm" {
            let e = match produce!(admit_recursive(c, &parent, built.clone())) {
                Admission::Admitted(_, e) | Admission::Dependent(e, _) => e,
            };
            checked(|v| verify_recursive_admission(v, &parent, &built, &e))?;
            return Text { c, t: &t }.recursive_admission(&e);
        }
        let e = match produce!(admit_structured(c, &parent, built.clone())) {
            Admission::Admitted(_, e) | Admission::Dependent(e, _) => e,
        };
        checked(|v| verify_structured_admission(v, &parent, &built, &e))?;
        return Text { c, t: &t }.structured_admission(&e);
    }
    let t = certified(c, f[1], f[2], f[3])?;
    let one = |c: &mut Ctx, text: &str| t.parse(c, h, text).map_err(err);
    match op {
        "rel" => {
            let inputs = elements(c, &t, h, f[4])?;
            let e = produce!(tower_relations(c, &t, h, &inputs));
            checked(|v| verify_tower_relations(v, &t, h, &inputs, &e))?;
            Text { c, t: &t }.relations(&e)
        }
        "mem" => {
            let a = one(c, f[4])?;
            let e = produce!(tower_membership(c, &t, h, &a));
            checked(|v| verify_membership(v, &t, h, &a, &e))?;
            Text { c, t: &t }.membership(&e)
        }
        "res" => {
            let alpha = t.parse(c, h - 1, f[4]).map_err(err)?;
            let e = produce!(hyperexponential_resonance(c, &t, h, &alpha));
            checked(|v| verify_resonance(v, &t, h, &alpha, &e))?;
            Text { c, t: &t }.resonance(&e)
        }
        "deg" | "spde" => {
            let below = |c: &mut Ctx, text: &str| -> R<Poly<Element>> {
                let cs = polynomial(c, &t, h - 1, text)?;
                level_ring(&t, h).map_err(err)?.make(c, cs).map_err(err)
            };
            let (a, b) = (below(c, f[4])?, below(c, f[5])?);
            let cs = polynomials(c, &t, h, f[6])?;
            if op == "deg" {
                let e = produce!(bound_degree(c, &t, h, &a, &b, &cs));
                checked(|v| verify_degree(v, &t, h, (&a, &b, &cs), &e))?;
                return Text { c, t: &t }.degree(&e);
            }
            let n: i64 = f[7].parse().map_err(|_| "degree")?;
            let e = produce!(solve_polynomial(c, &t, h, &a, &b, &cs, n));
            checked(|v| verify_polynomial(v, &t, h, (&a, &b, &cs, n), &e))?;
            Text { c, t: &t }.solution(&e)
        }
        "lim" | "clim" => {
            let x = one(c, f[4])?;
            let gens = elements(c, &t, h, f[5])?;
            let e = if op == "lim" {
                (*produce!(solve_limited(c, &t, h, &x, &gens))).clone()
            } else {
                produce!(solve_compact_limited(c, &t, h, &x, &gens))
            };
            checked(|v| verify_limited(v, &t, h, &x, &gens, &e))?;
            Text { c, t: &t }.limited(&e)
        }
        "rde" | "crde" => {
            let (a, b) = (one(c, f[4])?, one(c, f[5])?);
            let forcing = elements(c, &t, h, f[6])?;
            let e = if op == "rde" {
                (*produce!(solve_parametric(c, &t, h, &a, &b, &forcing))).clone()
            } else {
                produce!(solve_compact_parametric(c, &t, h, &a, &b, &forcing))
            };
            checked(|v| verify_parametric(v, &t, h, (&a, &b, &forcing), &e))?;
            Text { c, t: &t }.parametric(&e)
        }
        "hom" => {
            let a = one(c, f[4])?;
            let forcing = elements(c, &t, h, f[5])?;
            let e = produce!(solve_homogeneous(c, &t, h, &a, &forcing));
            checked(|v| verify_homogeneous(v, &t, h, &a, &forcing, &e))?;
            Text { c, t: &t }.homogeneous(&e)
        }
        "norm" | "den" | "eq" => {
            let a = one(c, f[4])?;
            let forcing = elements(c, &t, h, f[5])?;
            match op {
                "norm" => {
                    let e = produce!(normalize_rde(c, &t, h, &a, &forcing));
                    checked(|v| verify_normalization(v, &t, h, &a, &forcing, &e))?;
                    Text { c, t: &t }.normalization(&e)
                }
                "den" => {
                    let e = produce!(bound_denominator(c, &t, h, &a, &forcing));
                    checked(|v| verify_denominator_bound(v, &t, h, &a, &forcing, &e))?;
                    Text { c, t: &t }.denominator(&e)
                }
                _ => {
                    let cs = polynomial(c, &t, h - 1, f[6])?;
                    let u = level_ring(&t, h).map_err(err)?.make(c, cs).map_err(err)?;
                    let e = produce!(polynomial_equation(c, &t, h, &a, &forcing, &u));
                    checked(|v| verify_polynomial_equation(v, &t, h, &a, &forcing, &u, &e))?;
                    Text { c, t: &t }.equation(&e)
                }
            }
        }
        _ => Err(format!("unknown vector operation {op}")),
    }
}

/// Replays `g5a.tsv`: the number of vectors checked, or the first mismatch.
pub fn replay_g5a(text: &str) -> R<usize> {
    let mut checked = 0;
    for (number, line) in text.lines().enumerate() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        let Some(arrow) = fields.iter().position(|f| *f == "=>") else {
            return Err(format!("vector {}: no =>", number + 1));
        };
        let expected = fields[arrow + 1..].join("\t");
        if expected == "stop:ceiling" {
            continue;
        }
        let mut c = ctx();
        let got = run(&mut c, fields[0], &fields[1..arrow])
            .map_err(|e| format!("vector {} ({}): {e}", number + 1, fields[0]))?;
        if got != expected {
            let at = got
                .bytes()
                .zip(expected.bytes())
                .position(|(a, b)| a != b)
                .unwrap_or(got.len().min(expected.len()));
            let from = at.saturating_sub(120);
            return Err(format!(
                "vector {} ({}): evidence differs at byte {at}:\n got …{}\nwant …{}",
                number + 1,
                fields[0],
                got.get(from..(at + 120).min(got.len())).unwrap_or(""),
                expected.get(from..(at + 120).min(expected.len())).unwrap_or("")
            ));
        }
        checked += 1;
    }
    Ok(checked)
}
