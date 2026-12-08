//! The three timed kernels, mirroring `src/lib/symbolic-engine/equation/core/bench/spike1-kernels.ts`: a case is
//! prepared once (inputs parsed into engine values) and then run with a fresh metered context each time, producing
//! the same canonical JSON text as TypeScript.

use std::str::FromStr;

use rezanova_bigint::BigInt;
use rezanova_equation::core::algebra::domain::ZZ;
use rezanova_equation::core::algebra::factor::factor_z;
use rezanova_equation::core::algebra::polynomial::{self as poly};
use rezanova_equation::core::algebra::rational::{Rational, rational};
use rezanova_equation::core::algebraic::root_of::{RealRoot, real_roots_z};
use rezanova_equation::core::cad::recursive::{RPoly, derivative_in, from_terms, resultant};
use rezanova_equation::core::cad::sign::{Value, sign_at_point};
use rezanova_equation::core::execution::{Ctx, EqError, Refinement};
use rezanova_equation::core::systems::groebner::{Order, Poly, Term, basis_json, groebner, normalize};

use crate::json::Json;

/// The distinct real roots of an integer polynomial, ascending, without their multiplicities.
fn real_roots(ctx: &mut Ctx, p: &[BigInt]) -> rezanova_equation::core::execution::Res<Vec<RealRoot>> {
    Ok(real_roots_z(ctx, p)?.into_iter().map(|(r, _)| r).collect())
}

/// A prepared case.
#[derive(Clone, Debug)]
pub enum Prepared {
    /// Factorization over ℚ of an integer polynomial.
    Factor {
        /// Ascending coefficients.
        coefficients: Vec<BigInt>,
    },
    /// CAD projection and exact signs.
    Cad {
        /// Number of variables.
        n: usize,
        /// First projection input.
        f: RPoly,
        /// Second projection input.
        g: RPoly,
        /// The polynomial whose signs are taken.
        h: RPoly,
        /// Univariate polynomials whose first real root gives coordinates 2..n.
        coordinates: Vec<Vec<BigInt>>,
    },
    /// A reduced grevlex Gröbner basis.
    Groebner {
        /// Normalized inputs.
        polys: Vec<Poly>,
    },
}

/// Why a case could not be prepared or run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpikeError {
    /// The case text is malformed.
    Case(String),
    /// The engine failed.
    Engine(EqError),
}

impl From<EqError> for SpikeError {
    fn from(e: EqError) -> SpikeError {
        SpikeError::Engine(e)
    }
}

fn bad(what: &str) -> SpikeError {
    SpikeError::Case(what.to_string())
}

fn big(v: &Json) -> Result<BigInt, SpikeError> {
    BigInt::from_str(v.str().ok_or_else(|| bad("integer text expected"))?).map_err(|_| bad("bad integer"))
}

fn bigs(v: Option<&Json>) -> Result<Vec<BigInt>, SpikeError> {
    v.and_then(Json::arr)
        .ok_or_else(|| bad("integer list expected"))?
        .iter()
        .map(big)
        .collect()
}

fn exponents(t: &Json) -> Result<Vec<u64>, SpikeError> {
    let e = t
        .get("e")
        .and_then(Json::arr)
        .ok_or_else(|| bad("exponents expected"))?;
    e.iter().map(|v| v.uint().ok_or_else(|| bad("exponent"))).collect()
}

fn rpoly(ctx: &mut Ctx, v: Option<&Json>, n: usize) -> Result<RPoly, SpikeError> {
    let mut list = Vec::new();
    for t in v.and_then(Json::arr).ok_or_else(|| bad("terms expected"))? {
        let e = exponents(t)?;
        if e.len() != n {
            return Err(bad("exponent count"));
        }
        let exps = e
            .iter()
            .map(|&x| usize::try_from(x).map_err(|_| bad("exponent")))
            .collect::<Result<_, _>>()?;
        list.push((exps, big(t.get("c").ok_or_else(|| bad("coefficient"))?)?));
    }
    Ok(from_terms(ctx, &list, n)?)
}

fn parse_rational(ctx: &mut Ctx, s: &str) -> Result<Rational, SpikeError> {
    let (n, d) = s.split_once('/').unwrap_or((s, "1"));
    let n = BigInt::from_str(n).map_err(|_| bad("rational numerator"))?;
    let d = BigInt::from_str(d).map_err(|_| bad("rational denominator"))?;
    Ok(rational(ctx, n, d)?)
}

/// The case's id.
pub fn case_id(c: &Json) -> Result<&str, SpikeError> {
    c.get("id").and_then(Json::str).ok_or_else(|| bad("case id"))
}

/// Parses a case into engine values (untimed, as in TypeScript).
pub fn prepare(c: &Json) -> Result<Prepared, SpikeError> {
    let mut setup = Ctx::unbounded();
    match c.get("kernel").and_then(Json::str) {
        Some("factor") => Ok(Prepared::Factor {
            coefficients: bigs(c.get("coefficients"))?,
        }),
        Some("cad") => {
            let n = c.get("n").and_then(Json::uint).ok_or_else(|| bad("n"))? as usize;
            if !(2..=3).contains(&n) {
                return Err(bad("n must be 2 or 3"));
            }
            let f = rpoly(&mut setup, c.get("f"), n)?;
            let g = rpoly(&mut setup, c.get("g"), n)?;
            let h = rpoly(&mut setup, c.get("h"), n)?;
            let list = c
                .get("coordinates")
                .and_then(Json::arr)
                .ok_or_else(|| bad("coordinates"))?;
            let coordinates = list.iter().map(|p| bigs(Some(p))).collect::<Result<Vec<_>, _>>()?;
            if coordinates.len() + 1 < n {
                return Err(bad("too few coordinates"));
            }
            Ok(Prepared::Cad {
                n,
                f,
                g,
                h,
                coordinates,
            })
        }
        Some("groebner") => {
            let mut polys = Vec::new();
            for p in c.get("polys").and_then(Json::arr).ok_or_else(|| bad("polys"))? {
                let mut terms = Vec::new();
                for t in p.arr().ok_or_else(|| bad("terms"))? {
                    let c = parse_rational(&mut setup, t.get("c").and_then(Json::str).ok_or_else(|| bad("c"))?)?;
                    terms.push(Term { e: exponents(t)?, c });
                }
                polys.push(normalize(&mut setup, Order::Grevlex, &terms)?);
            }
            Ok(Prepared::Groebner { polys })
        }
        _ => Err(bad("unknown kernel")),
    }
}

fn strings(v: &[BigInt]) -> String {
    let items: Vec<String> = v.iter().map(|c| format!("\"{c}\"")).collect();
    format!("[{}]", items.join(","))
}

fn value(r: &RealRoot) -> Value {
    if r.is_rational() {
        Value::Rational(r.lo.clone())
    } else {
        Value::Algebraic(r.clone())
    }
}

impl Prepared {
    /// Runs the kernel with a fresh metered context and returns its canonical output.
    pub fn run(&self) -> Result<String, SpikeError> {
        self.run_with(Refinement::default())
    }

    /// [`Prepared::run`] with a chosen interval refinement (W0A-6 SIGNREFINE1: bisection is the baseline).
    pub fn run_with(&self, refinement: Refinement) -> Result<String, SpikeError> {
        let mut ctx = Ctx::unbounded();
        ctx.set_refinement(refinement);
        let ctx = &mut ctx;
        match self {
            Prepared::Factor { coefficients } => {
                let p = poly::make::<ZZ>(ctx, coefficients.clone())?;
                let r = factor_z(ctx, &p)?;
                let factors: Vec<String> = r
                    .factors
                    .iter()
                    .map(|(f, m)| format!("{{\"c\":{},\"m\":{m}}}", strings(f)))
                    .collect();
                Ok(format!(
                    "{{\"unit\":\"{}\",\"factors\":[{}]}}",
                    r.unit.text(),
                    factors.join(",")
                ))
            }
            Prepared::Cad {
                n,
                f,
                g,
                h,
                coordinates,
            } => {
                let n = *n;
                // Projection: the resultant in xₙ, then (for three variables) the discriminant-type resultant in x₂.
                let mut chain = vec![resultant(ctx, f, g, n)?];
                if n == 3 {
                    let d = derivative_in(ctx, &chain[0], 2, 2)?;
                    chain.push(resultant(ctx, &chain[0], &d, 2)?);
                }
                let base: Vec<BigInt> = match &chain[chain.len() - 1] {
                    RPoly::List(c) => c
                        .iter()
                        .map(|v| if let RPoly::Int(x) = v { x.clone() } else { BigInt::ZERO })
                        .collect(),
                    RPoly::Int(_) => return Err(bad("projection did not end at one variable")),
                };
                let base = poly::make::<ZZ>(ctx, base)?;
                let roots = real_roots(ctx, &base)?;
                let mut others = Vec::with_capacity(coordinates.len());
                for p in coordinates {
                    let p = poly::make::<ZZ>(ctx, p.clone())?;
                    others.push(
                        real_roots(ctx, &p)?
                            .into_iter()
                            .next()
                            .ok_or_else(|| bad("coordinate has no real root"))?,
                    );
                }
                let mut signs = Vec::with_capacity(roots.len());
                for a in &roots {
                    let mut point = vec![value(a)];
                    point.extend(others.iter().map(value));
                    signs.push(sign_at_point(ctx, h, n, &point)?);
                }
                let chain_text: Vec<String> = chain.iter().map(RPoly::tree_json).collect();
                let roots_text: Vec<String> = roots
                    .iter()
                    .map(|r| {
                        format!(
                            "{{\"p\":{},\"lo\":\"{}\",\"hi\":\"{}\"}}",
                            strings(&r.poly),
                            r.lo.text(),
                            r.hi.text()
                        )
                    })
                    .collect();
                let signs_text: Vec<String> = signs.iter().map(i32::to_string).collect();
                Ok(format!(
                    "{{\"chain\":[{}],\"roots\":[{}],\"signs\":[{}]}}",
                    chain_text.join(","),
                    roots_text.join(","),
                    signs_text.join(",")
                ))
            }
            Prepared::Groebner { polys } => {
                let basis = groebner(ctx, Order::Grevlex, polys)?;
                Ok(format!("{{\"basis\":{}}}", basis_json(&basis)))
            }
        }
    }
}
