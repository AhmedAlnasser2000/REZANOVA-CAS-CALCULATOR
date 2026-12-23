// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! After how many steps an equation repeats (EQUATION-CHECK1, `docs/architecture/equation/check1-spec.md` §6 Part 7).
//! An answer {c + k·T : k ∈ ℤ} is right for every k when the rows hold at c, c + T, …, c + (m − 1)·T, each put back
//! exactly, and every row has the period m·T.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{igcd, imul, iquot};
use crate::core::execution::Res;
use crate::core::generators::lattice::polynomial_coefficients;
use crate::core::generators::lattice::replace_subexpressions;
use crate::core::representation::angles::expand_deep;
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};

/// The most members put back for one family.
const MOST_STEPS: i64 = 48;

/// The least m ≤ 48 with f(x + m·step) = f(x) for every x and every f of `rows`, over ℝ or ℂ, shown by structure: x
/// occurs only in e^u, b^u (a number b > 0), sin u, cos u and tan u with u = a·x + b, and a·m·step is a whole multiple of the function's
/// period (2πi, 2π, 2π, π). `None` when that is not shown.
pub fn steps_to_repeat(store: &mut ExpressionStore, rows: &[ExprId], x: &str, step: ExprId) -> Res<Option<i64>> {
    let mut m = BigInt::ONE;
    for &f in rows {
        let mut kernels: BTreeMap<ExprId, ExprId> = BTreeMap::new();
        for n in store.postorder(&[f])? {
            store.ctx.tick(1)?;
            let (func, arg, base) = match store.node(n).clone() {
                Node::Apply {
                    func: func @ (Func::Exp | Func::Sin | Func::Cos | Func::Tan),
                    arg,
                } => (func, arg, None),
                // bᵘ = e^(u·ln b)
                Node::Pow { base, exponent } if store.number_value(base).is_some_and(|b| b.num.is_positive()) => {
                    (Func::Exp, exponent, Some(base))
                }
                _ => continue,
            };
            if !depends(store, arg, x)? {
                continue;
            }
            let Some(mut slope) = slope_of(store, arg, x)? else {
                continue;
            };
            if let Some(b) = base {
                let l = store.log(b)?;
                slope = store.mul(&[slope, l])?;
            }
            let Some(q) = turns(store, func, slope, step)? else {
                return Ok(None);
            };
            // lcm of the denominators.
            let ctx = &mut store.ctx;
            let g = igcd(ctx, &m, &q)?;
            let p = imul(ctx, &m, &q)?;
            m = iquot(ctx, &p, &g)?;
            let name = format!("ω{}", kernels.len());
            kernels.insert(n, store.symbol(&name)?);
        }
        let rest = replace_subexpressions(store, f, &kernels)?;
        if depends(store, rest, x)? {
            return Ok(None);
        }
    }
    Ok(m.to_i64().filter(|m| *m <= MOST_STEPS))
}

fn depends(store: &mut ExpressionStore, e: ExprId, x: &str) -> Res<bool> {
    Ok(store.free_symbols(&[e])?.iter().any(|s| s == x))
}

/// a in u = a·x + b with number-only a and b.
pub fn slope_of(store: &mut ExpressionStore, u: ExprId, x: &str) -> Res<Option<ExprId>> {
    let Some(c) = polynomial_coefficients(store, u, x)? else {
        return Ok(None);
    };
    if c.len() != 2 || !store.free_symbols(&c)?.is_empty() {
        return Ok(None);
    }
    Ok(Some(c[1]))
}

/// The denominator of slope·step over the period of `func`, when that quotient is shown to be rational.
fn turns(store: &mut ExpressionStore, func: Func, slope: ExprId, step: ExprId) -> Res<Option<BigInt>> {
    let mut parts = vec![slope, step];
    if func == Func::Exp {
        // 1/(2πi) = −i/(2π).
        let i = store.constant("i")?;
        parts.push(store.neg(i)?);
    }
    let shift = store.mul(&parts)?;
    let shift = expand_deep(store, shift)?;
    let mut period = store.constant("pi")?;
    if func != Func::Tan {
        let two = store.integer(2)?;
        period = store.mul(&[two, period])?;
    }
    let q = store.div(shift, period)?;
    if let Some(q) = store.number_value(q) {
        return Ok(Some(q.den.clone()));
    }
    let q = expand_deep(store, q)?;
    Ok(store.number_value(q).map(|q| q.den.clone()))
}

#[cfg(test)]
mod tests {
    use super::steps_to_repeat;
    use crate::core::test_support::{read, store};

    fn steps(row: &str, step: &str) -> Option<i64> {
        let mut s = store();
        let (f, t) = (read(&mut s, row), read(&mut s, step));
        steps_to_repeat(&mut s, &[f], "x", t).unwrap()
    }

    #[test]
    fn rows_repeat_after_whole_periods() {
        const TWO_PI: &str = r#"["Multiply",2,"Pi"]"#;
        const TURN: &str = r#"["Multiply",2,"Pi","ImaginaryUnit"]"#;
        assert_eq!(steps(r#"["Subtract",["Sin","x"],["Rational",1,2]]"#, TWO_PI), Some(1));
        // sin²x repeats with π, but the kernel sin x only with 2π.
        assert_eq!(steps(r#"["Power",["Sin","x"],2]"#, "\"Pi\""), Some(2));
        assert_eq!(
            steps(r#"["Subtract",["Tan",["Multiply",3,"x"]],1]"#, r#"["Divide","Pi",3]"#),
            Some(1)
        );
        assert_eq!(
            steps(
                r#"["Subtract",["Sin",["Multiply",2,"x"]],["Cos",["Divide","x",3]]]"#,
                TWO_PI
            ),
            Some(3)
        );
        assert_eq!(steps(r#"["Add",["Exp","x"],3]"#, TURN), Some(1));
        assert_eq!(
            steps(r#"["Add",["Exp",["Divide","x",2]],["Exp","x"],-6]"#, TURN),
            Some(2)
        );
        assert_eq!(
            steps(
                r#"["Subtract",["Power",9,"x"],27]"#,
                r#"["Divide",["Multiply","Pi","ImaginaryUnit"],["Ln",3]]"#
            ),
            Some(1)
        );
        assert_eq!(
            steps(r#"["Add",["Exp",["Multiply","ImaginaryUnit","x"]],1]"#, TWO_PI),
            Some(1)
        );
    }

    #[test]
    fn rows_that_do_not_repeat_are_not_said_to() {
        // x outside a function, a real exponential along ℝ, x² inside, and a period that is no rational multiple.
        for (row, step) in [
            (r#"["Multiply","x",["Sin","x"]]"#, r#"["Multiply",2,"Pi"]"#),
            (r#"["Subtract",["Exp","x"],1]"#, r#"["Multiply",2,"Pi"]"#),
            (r#"["Sin",["Power","x",2]]"#, r#"["Multiply",2,"Pi"]"#),
            (r#"["Sin","x"]"#, "2"),
            (r#"["Sin",["Multiply",["Sqrt",2],"x"]]"#, r#"["Multiply",2,"Pi"]"#),
            (r#"["Ln","x"]"#, r#"["Multiply",2,"Pi"]"#),
        ] {
            assert_eq!(steps(row, step), None, "{row}");
        }
    }
}
