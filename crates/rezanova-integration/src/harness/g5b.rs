//! PORT3 G5b's evidence vectors (`tools/integration-port/vectors-g5b.ts`): for the transcendental decisions of
//! g4b.tsv, Rust's evidence printed in `evidence-text.ts`'s canonical text must equal TypeScript's byte for byte, and the
//! decision and its compact proof must pass Rust's verifiers with every producer forbidden. [`verdicts_g5b`] also checks,
//! on every input of g2b.tsv's logarithmic decisions and g4a.tsv's hyperexponential ones, that Rust's verifiers accept
//! Rust's certificates with producers forbidden (their answers are compared with TypeScript's by G2b's and G4a's
//! vectors).

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::exp::element;
use super::g2b::argument;
use super::g3b1::code;
use super::g4a::rebuilt;
use super::g5a::{Text, checked, l, opt, qs};
use super::{R, ctx, err};
use crate::execution::Ctx;
use crate::first_primitive::FirstPrimitive;
use crate::first_residue::LogTerm;
use crate::hyper_decision::{HyperResult, integrate_hyperexponential, verify_hyperexponential};
use crate::log_admission::build_logarithm;
use crate::log_decision::{log_candidate, verify_log_candidate};
use crate::poly::Poly;
use crate::primitive::FormalDomain;
use crate::rational_function::Fraction;
use crate::tower::{Element, Tower};
use crate::tower_decision::{DecisionKind, LevelDecision, Stage, TranscendentalDecision, integrate_transcendental};
use crate::tower_decision_check::{
    PrimitiveDerivative, compact_elementary, compact_negative, verify_compact_elementary,
    verify_transcendental_decision,
};
use crate::tower_field::{from_level, level_field};
use crate::tower_level::{LaurentReduction, Level, PolynomialReduction};
use crate::tower_relations::{qx, to_qx};

/// The canonical text of a decision's evidence over one tower.
struct Decision<'a, 'b> {
    x: Text<'a>,
    field: Level<'b>,
}

impl Decision<'_, '_> {
    fn level_el(&mut self, f: &Fraction<Element>) -> R<String> {
        let v = from_level(self.x.c, &self.field, f).map_err(err)?;
        self.x.el(&v)
    }
    fn level_els(&mut self, p: &Poly<Fraction<Element>>) -> R<String> {
        let mut out = Vec::with_capacity(p.coefficients().len());
        for c in p.coefficients() {
            out.push(self.level_el(c)?);
        }
        Ok(l(out))
    }
    fn term(&mut self, t: &LogTerm<Element>) -> R<String> {
        Ok(l(alloc::vec![
            qs(t.modulus.coefficients()),
            qs(t.weight.coefficients()),
            self.level_els(&t.argument)?,
            self.level_el(&t.norm)?,
        ]))
    }
    fn terms(&mut self, ts: &[LogTerm<Element>]) -> R<String> {
        let mut out = Vec::with_capacity(ts.len());
        for t in ts {
            out.push(self.term(t)?);
        }
        Ok(l(out))
    }
    fn primitive(&mut self, p: &FirstPrimitive<Element>) -> R<String> {
        Ok(l(alloc::vec![self.level_el(&p.field_part)?, self.terms(&p.terms)?]))
    }
    fn primitive_derivative(&mut self, d: &PrimitiveDerivative) -> R<String> {
        let mut terms = Vec::with_capacity(d.terms.len());
        for t in &d.terms {
            terms.push(l(alloc::vec![
                self.x.ders(&t.coefficients)?,
                self.level_els(&t.certificate.log_derivative)?,
                self.level_el(&t.certificate.trace)?,
            ]));
        }
        Ok(l(alloc::vec![
            self.x.der(&d.field)?,
            l(terms),
            self.x.el(&d.derivative)?
        ]))
    }
    fn nested(&mut self, p: &Poly<Poly<Element>>) -> R<String> {
        let mut out = Vec::with_capacity(p.coefficients().len());
        for c in p.coefficients() {
            out.push(self.x.poly(c)?);
        }
        Ok(l(out))
    }
    fn residue(&mut self, d: &LevelDecision) -> R<String> {
        let Some(r) = &d.residue else {
            return Ok(String::from("-"));
        };
        let mut descent = Vec::with_capacity(r.descent.len());
        for e in &r.descent {
            descent.push(self.x.constant(e)?);
        }
        let chain = match (&d.evidence.chain, r.residue.nonconstant) {
            (Some(c), Some(_)) => {
                let mut steps = Vec::with_capacity(c.chain.len());
                for s in &c.chain {
                    let principal = opt(s.principal.as_ref(), |p| self.x.poly(p))?;
                    steps.push(l(alloc::vec![
                        self.nested(&s.quotient)?,
                        self.nested(&s.next)?,
                        principal
                    ]));
                }
                l(alloc::vec![
                    self.x.ders(&c.coefficients)?,
                    self.x.el(&c.scalar)?,
                    l(steps)
                ])
            }
            _ => String::from("-"),
        };
        Ok(l(alloc::vec![
            self.x.els(r.residue.monic.coefficients())?,
            r.residue.nonconstant.map_or(String::from("-"), |i| i.to_string()),
            l(descent),
            self.terms(&r.residue.terms)?,
            chain,
        ]))
    }
    fn polynomial(&mut self, p: &PolynomialReduction) -> R<String> {
        let mut steps = Vec::with_capacity(p.steps.len());
        for s in &p.steps {
            steps.push(l(alloc::vec![
                s.degree.to_string(),
                self.x.el(&s.leading)?,
                self.x.limited(&s.limited)?,
                opt(s.correction.as_ref(), |c| self.x.el(c))?,
                opt(s.derivative.as_ref(), |d| self.x.der(d))?,
            ]));
        }
        Ok(l(alloc::vec![
            l(steps),
            self.x.el(&p.field_part)?,
            opt(p.remainder.as_ref(), |r| self.x.el(r))?,
            p.failure.map_or(String::from("-"), |i| i.to_string()),
        ]))
    }
    fn laurent(&mut self, p: &LaurentReduction) -> R<String> {
        let mut steps = Vec::with_capacity(p.steps.len());
        for s in &p.steps {
            steps.push(l(alloc::vec![
                s.power.to_string(),
                self.x.el(&s.coefficient)?,
                self.x.parametric(&s.rde)?,
                opt(s.correction.as_ref(), |c| self.x.el(c))?,
                opt(s.derivative.as_ref(), |d| self.x.der(d))?,
            ]));
        }
        Ok(l(alloc::vec![
            l(p.powers.iter().map(ToString::to_string).collect()),
            l(steps),
            self.x.el(&p.field_part)?,
            self.x.el(&p.remainder)?,
            p.failure.map_or(String::from("-"), |i| i.to_string()),
        ]))
    }
    fn level(&mut self, d: &LevelDecision) -> R<String> {
        let stage = match d.stage {
            Stage::Rational => "rational",
            Stage::Logarithmic => "logarithmic",
            Stage::Exponential => "exponential",
        };
        let kind = match d.kind {
            DecisionKind::Elementary => "elementary",
            DecisionKind::NonElementary => "non-elementary",
        };
        let hermite = match (&d.hermite, &d.evidence.hermite) {
            (Some(h), Some(der)) => l(alloc::vec![
                self.level_el(&h.field_part)?,
                self.x.der(der)?,
                self.level_el(&h.laurent)?,
                self.level_el(&h.residual)?,
            ]),
            _ => String::from("-"),
        };
        let remainder = match (&d.remainder, &d.evidence.logarithms) {
            (Some(r), Some(ld)) => l(alloc::vec![
                self.primitive(&r.logarithms)?,
                self.primitive_derivative(ld)?,
                self.x.el(&r.value)?,
            ]),
            _ => String::from("-"),
        };
        let obstruction = d.obstruction.as_ref().map_or(String::from("-"), |o| {
            let index = o.index.map_or(String::from("-"), |i| i.to_string());
            format!("{}@{index}@{}", o.kind.name(), o.level)
        });
        Ok(l(alloc::vec![
            String::from(stage),
            String::from(kind),
            self.x.el(&d.input)?,
            hermite,
            self.residue(d)?,
            remainder,
            opt(d.polynomial.as_ref(), |p| self.polynomial(p))?,
            opt(d.laurent.as_ref(), |p| self.laurent(p))?,
            opt(d.embedding.as_ref(), |p| self.primitive(p))?,
            opt(d.primitive.as_ref(), |p| self.primitive(p))?,
            opt(d.evidence.primitive.as_ref(), |p| self.primitive_derivative(p))?,
            obstruction,
        ]))
    }
}

/// A decision's evidence text, level by level from the top.
fn decision_text(c: &mut Ctx, t: &Tower, d: &TranscendentalDecision) -> R<String> {
    let mut levels = Vec::with_capacity(d.levels.len());
    for level in &d.levels {
        let field = level_field(t, level.height).map_err(err)?;
        let mut x = Decision {
            x: Text { c, t },
            field,
        };
        levels.push(x.level(level)?);
    }
    Ok(l(levels))
}

/// One decision's evidence text, the decision and its compact proof checked.
fn run(c: &mut Ctx, f: &[&str]) -> R<String> {
    if f.len() != 4 {
        return Err(format!("tdec has {} inputs, not 4", f.len()));
    }
    let h: usize = f[0].parse().map_err(|_| "height")?;
    let certified = rebuilt(c, f[1], f[2])?;
    let t = certified.tower().clone();
    let e = t.parse(c, h, f[3]).map_err(err)?;
    let d = match integrate_transcendental(c, &certified, &e) {
        Ok(d) => d,
        Err(e) => return Ok(code(e)),
    };
    checked(|v| verify_transcendental_decision(v, &certified, &e, &d))?;
    if d.top().map_err(err)?.kind == DecisionKind::Elementary {
        let compact = compact_elementary(c, &certified, &d).map_err(err)?;
        checked(|v| verify_compact_elementary(v, &certified, &e, &compact))?;
    } else {
        let compact = compact_negative(c, &certified, &d).map_err(err)?;
        checked(|v| verify_transcendental_decision(v, &certified, &e, &compact))?;
    }
    decision_text(c, &t, &d)
}

/// Replays `g5b.tsv`: the number of vectors checked, or the first mismatch.
pub fn replay_g5b(text: &str) -> R<usize> {
    let mut count = 0;
    for (number, line) in text.lines().enumerate() {
        if line.is_empty() {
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
        let got = run(&mut ctx(), &fields[1..arrow]).map_err(|e| format!("vector {}: {e}", number + 1))?;
        if got != expected {
            let at = got
                .bytes()
                .zip(expected.bytes())
                .position(|(a, b)| a != b)
                .unwrap_or(got.len().min(expected.len()));
            let from = at.saturating_sub(120);
            return Err(format!(
                "vector {}: evidence differs at byte {at}:\n got …{}\nwant …{}",
                number + 1,
                got.get(from..(at + 120).min(got.len())).unwrap_or(""),
                expected.get(from..(at + 120).min(expected.len())).unwrap_or("")
            ));
        }
        count += 1;
    }
    Ok(count)
}

/// Checks Rust's certificates with producers forbidden on every logarithmic decision of `g2b` and hyperexponential
/// decision of `g4a`: the number of decisions checked, or the first refusal.
pub fn verdicts_g5b(g2b: &str, g4a: &str) -> R<usize> {
    let mut count = 0;
    for line in g2b.lines().filter(|l| l.starts_with("logdecide\t")) {
        let f: Vec<&str> = line.split('\t').collect();
        let c = &mut ctx();
        let o = FormalDomain::new("x").map_err(err)?;
        let a = argument(c, &o, f[1])?;
        let Ok(Ok(log)) = build_logarithm(c, &o.fractions, "t", &a) else {
            continue;
        };
        let input = element(c, &o, &log.field, f[2])?;
        let Ok(candidate) = log_candidate(c, &o, &log, &input) else {
            continue;
        };
        checked(|v| verify_log_candidate(v, &log, &input, &candidate)).map_err(|e| format!("logdecide {e}: {line}"))?;
        count += 1;
    }
    for line in g4a.lines().filter(|l| l.starts_with("hypd\t")) {
        let f: Vec<&str> = line.split('\t').collect();
        let c = &mut ctx();
        let t = Tower { levels: Vec::new() };
        let k = qx().map_err(err)?;
        let (b, r) = (t.parse(c, 1, f[1]).map_err(err)?, t.parse(c, 1, f[2]).map_err(err)?);
        let (b, r) = (to_qx(c, &k, &b).map_err(err)?, to_qx(c, &k, &r).map_err(err)?);
        let Ok(HyperResult::Decided(d)) = integrate_hyperexponential(c, &k, &b, &r) else {
            continue;
        };
        checked(|v| verify_hyperexponential(v, &k, &b, &r, &d)).map_err(|e| format!("hypd {e}: {line}"))?;
        count += 1;
    }
    Ok(count)
}
