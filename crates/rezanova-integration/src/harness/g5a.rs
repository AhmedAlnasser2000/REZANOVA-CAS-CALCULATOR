// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G5a's evidence vectors (`tools/integration-port/vectors-g5a.ts`): for the inputs of the G3 vectors, Rust's
//! evidence tree (G5c: the proof tree, [`crate::proof::encode`]) printed in `evidence-text.ts`'s canonical text must
//! equal TypeScript's byte for byte (tower terms; Rust's own certificates print `*` on both sides), and each piece of
//! evidence must pass Rust's verifier with every producer forbidden.

use alloc::boxed::Box;
use alloc::format;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;

use super::g3a::{from_rules, polynomial};
use super::g3b1::{certified, code};
use super::g3b2b::{elements, polynomials};
use super::g3c::{construction, rebuilt};
use super::{R, ctx, err, q};
use crate::execution::{Ctx, Res};
use crate::poly::Poly;
use crate::proof::decode;
use crate::proof::decode_rde::Dec;
use crate::proof::encode::{self, N};
use crate::proof::encode_rde::Enc;
use crate::proof::tree::{self, Node, TREE_BOUNDS};
use crate::tower::{Element, Tower};
use crate::tower_admission::{
    Admission, admit_recursive, admit_structured, verify_recursive_admission, verify_structured_admission,
};
use crate::tower_field::level_ring;
use crate::tower_poles::{extract_constant, normal_pole_resonance, verify_constant, verify_normal_pole_resonance};
use crate::tower_rde::{
    bound_denominator, normalize_rde, polynomial_equation, verify_denominator_bound, verify_normalization,
    verify_polynomial_equation,
};
use crate::tower_rde_check::{verify_degree, verify_homogeneous, verify_limited, verify_parametric, verify_polynomial};
use crate::tower_rde_solve::{
    bound_degree, solve_compact_limited, solve_compact_parametric, solve_homogeneous, solve_limited, solve_parametric,
    solve_polynomial,
};
use crate::tower_relations::{
    hyperexponential_resonance, tower_membership, tower_relations, verify_membership, verify_resonance,
    verify_tower_relations,
};

/// A proof tree's parity text: `[…]` lists, `-` for nothing, flat elements, and `*` for Rust's own certificates
/// (TypeScript prints `*` there).
pub(super) fn show(c: &mut Ctx, root: &Node) -> R<String> {
    // An explicit walk: (node, children printed).
    let mut out = String::new();
    let mut stack: Vec<Option<&Node>> = alloc::vec![Some(root)];
    while let Some(item) = stack.pop() {
        let Some(node) = item else {
            out.push(']');
            continue;
        };
        if !out.is_empty() && !out.ends_with('[') {
            out.push(' ');
        }
        match node {
            Node::Null => out.push('-'),
            Node::Int(n) => out.push_str(&n.to_string_decimal()),
            Node::Rational(v) => out.push_str(&q(v)),
            Node::Text(t) => out.push_str(t),
            Node::Poly(arity, terms) => out.push_str(&format!("<poly {arity}:{}>", terms.len())),
            Node::Element(_, e) => out.push_str(&EMPTY.text(c, e).map_err(err)?),
            Node::Own(_) => out.push('*'),
            Node::List(xs) => {
                out.push('[');
                stack.push(None);
                for x in xs.iter().rev() {
                    stack.push(Some(x));
                }
            }
        }
    }
    Ok(out)
}

/// The tower printing elements: their text does not depend on the tower.
const EMPTY: Tower = Tower { levels: Vec::new() };

/// The kind the parity round trips write.
const PARITY: u64 = 99;

/// G5c's round trip: the evidence's tree, written to bytes and read back, must give the same evidence. Returns the
/// copy read (which the verifiers then check) and the tree's parity text.
pub(super) fn trip<T: PartialEq>(
    c: &mut Ctx,
    e: &T,
    write: impl FnOnce(&mut Enc<'_>) -> Res<N>,
    read: impl FnOnce(&mut Dec<'_>, &N) -> Res<T>,
) -> R<(T, String)> {
    let root = write(&mut Enc::new(c)).map_err(err)?;
    let bytes = tree::encode(c, PARITY, &root).map_err(err)?;
    let back = tree::decode(c, PARITY, &bytes, TREE_BOUNDS).map_err(|e| format!("tree bytes: {}", err(e)))?;
    let copy = read(&mut Dec::new(c), &back).map_err(|e| format!("reading the tree: {}", err(e)))?;
    if copy != *e {
        return Err(String::from("the evidence read back differs"));
    }
    Ok((copy, show(c, &root)?))
}

/// Checks evidence with every producer forbidden: the verifier must accept it.
pub(super) fn checked(check: impl FnOnce(&mut Ctx) -> Res<()>) -> R<()> {
    let mut v = ctx();
    v.forbid_producers();
    check(&mut v).map_err(|e| format!("verifier refused: {}", err(e)))
}

/// A case's evidence as Rust's proof tree, its parity text, and how Rust reads and verifies a tree of its shape with
/// every producer forbidden (G5c's tampered-copy comparison feeds it changed trees).
pub(super) struct Probe {
    /// The evidence tree.
    pub(super) root: N,
    /// Its parity text.
    pub(super) text: String,
    /// Reads a tree and verifies the evidence read.
    pub(super) check: Check,
}

/// Reads a tree and verifies the evidence read.
pub(super) type Check = Box<dyn Fn(&mut Ctx, &N) -> Res<()>>;

/// The probe of evidence `e`: written, read back (equal), and the copy read verified without producers.
pub(super) fn probe<T: PartialEq + 'static>(
    c: &mut Ctx,
    e: &T,
    write: impl FnOnce(&mut Enc<'_>) -> Res<N>,
    read: impl Fn(&mut Dec<'_>, &N) -> Res<T> + 'static,
    verify: impl Fn(&mut Ctx, &T) -> Res<()> + 'static,
) -> R<Probe> {
    let root = write(&mut Enc::new(c)).map_err(err)?;
    let bytes = tree::encode(c, PARITY, &root).map_err(err)?;
    let back = tree::decode(c, PARITY, &bytes, TREE_BOUNDS).map_err(|e| format!("tree bytes: {}", err(e)))?;
    let copy = read(&mut Dec::new(c), &back).map_err(|e| format!("reading the tree: {}", err(e)))?;
    if copy != *e {
        return Err(String::from("the evidence read back differs"));
    }
    checked(|v| verify(v, &copy))?;
    let text = show(c, &root)?;
    let check = Box::new(move |v: &mut Ctx, n: &N| {
        let x = read(&mut Dec::new(v), n)?;
        verify(v, &x)
    });
    Ok(Probe { root, text, check })
}

/// One vector's probe, or the kernel's stop when the producer stops.
pub(super) fn probe_case(c: &mut Ctx, op: &str, f: &[&str]) -> R<Result<Probe, String>> {
    macro_rules! produce {
        ($e:expr) => {
            match $e {
                Ok(v) => v,
                Err(e) => return Ok(Err(code(e))),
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
            return probe(
                c,
                &e,
                |_| Ok(encode::constant(&e)),
                move |d, n| decode::constant(d.ctx, n, h),
                move |v, e| verify_constant(v, &t, h, &a, e),
            )
            .map(Ok);
        }
        let cs = polynomial(c, &t, h - 1, f[3])?;
        let prime = level_ring(&t, h).map_err(err)?.make(c, cs).map_err(err)?;
        let e = produce!(normal_pole_resonance(c, &t, h, &a, &prime));
        return probe(
            c,
            &e,
            |_| Ok(encode::pole(&e)),
            move |d, n| decode::pole(d.ctx, n, h),
            move |v, e| verify_normal_pole_resonance(v, &t, h, &a, &prime, e),
        )
        .map(Ok);
    }
    if op == "radm" || op == "sadm" {
        let parent = rebuilt(c, f[1], f[2])?;
        let t = parent.tower().clone();
        let argument = t.parse(c, h, f[5]).map_err(err)?;
        let built = construction(f[4], argument)?;
        let ph = parent.height();
        let read_built = built.clone();
        if op == "radm" {
            let e = match produce!(admit_recursive(c, &parent, built.clone())) {
                Admission::Admitted(_, e) | Admission::Dependent(e, _) => e,
            };
            return probe(
                c,
                &e,
                |x| x.recursive_admission(&e),
                move |d, n| d.recursive_admission(n, ph, read_built.clone()).map(Rc::new),
                move |v, e| verify_recursive_admission(v, &parent, &built, e),
            )
            .map(Ok);
        }
        let e = match produce!(admit_structured(c, &parent, built.clone())) {
            Admission::Admitted(_, e) | Admission::Dependent(e, _) => e,
        };
        return probe(
            c,
            &e,
            |x| x.structured_admission(&e),
            move |d, n| d.structured_admission(n, ph, read_built.clone()).map(Rc::new),
            move |v, e| verify_structured_admission(v, &parent, &built, e),
        )
        .map(Ok);
    }
    let t = certified(c, f[1], f[2], f[3])?;
    let one = |c: &mut Ctx, text: &str| t.parse(c, h, text).map_err(err);
    match op {
        "rel" => {
            let inputs = elements(c, &t, h, f[4])?;
            let e = produce!(tower_relations(c, &t, h, &inputs));
            probe(
                c,
                &e,
                |x| x.relations(&e),
                move |d, n| d.relations(n, h),
                move |v, e| verify_tower_relations(v, &t, h, &inputs, e),
            )
        }
        "mem" => {
            let a = one(c, f[4])?;
            let e = produce!(tower_membership(c, &t, h, &a));
            probe(
                c,
                &e,
                |x| x.membership(&e),
                move |d, n| d.membership(n, h),
                move |v, e| verify_membership(v, &t, h, &a, e),
            )
        }
        "res" => {
            let alpha = t.parse(c, h - 1, f[4]).map_err(err)?;
            let e = produce!(hyperexponential_resonance(c, &t, h, &alpha));
            probe(
                c,
                &e,
                |x| x.resonance(&e),
                move |d, n| d.resonance(n, h),
                move |v, e| verify_resonance(v, &t, h, &alpha, e),
            )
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
                return probe(
                    c,
                    &e,
                    |x| x.degree(&e),
                    move |d, n| d.degree(n, h).map(Rc::new),
                    move |v, e| verify_degree(v, &t, h, (&a, &b, &cs), e),
                )
                .map(Ok);
            }
            let n: i64 = f[7].parse().map_err(|_| "degree")?;
            let e = produce!(solve_polynomial(c, &t, h, &a, &b, &cs, n));
            probe(
                c,
                &e,
                |x| x.solution(&e),
                move |d, n| d.solution(n, h).map(Rc::new),
                move |v, e| verify_polynomial(v, &t, h, (&a, &b, &cs, n), e),
            )
        }
        "lim" | "clim" => {
            let x = one(c, f[4])?;
            let gens = elements(c, &t, h, f[5])?;
            let e = if op == "lim" {
                (*produce!(solve_limited(c, &t, h, &x, &gens))).clone()
            } else {
                produce!(solve_compact_limited(c, &t, h, &x, &gens))
            };
            probe(
                c,
                &e,
                |w| w.limited(&e),
                move |d, n| Ok((*d.limited(n, h)?).clone()),
                move |v, e| verify_limited(v, &t, h, &x, &gens, e),
            )
        }
        "rde" | "crde" => {
            let (a, b) = (one(c, f[4])?, one(c, f[5])?);
            let forcing = elements(c, &t, h, f[6])?;
            let e = if op == "rde" {
                (*produce!(solve_parametric(c, &t, h, &a, &b, &forcing))).clone()
            } else {
                produce!(solve_compact_parametric(c, &t, h, &a, &b, &forcing))
            };
            probe(
                c,
                &e,
                |x| x.parametric(&e),
                move |d, n| Ok((*d.parametric(n, h)?).clone()),
                move |v, e| verify_parametric(v, &t, h, (&a, &b, &forcing), e),
            )
        }
        "hom" => {
            let a = one(c, f[4])?;
            let forcing = elements(c, &t, h, f[5])?;
            let e = produce!(solve_homogeneous(c, &t, h, &a, &forcing));
            probe(
                c,
                &e,
                |x| x.homogeneous(&e),
                move |d, n| d.homogeneous(n, h),
                move |v, e| verify_homogeneous(v, &t, h, &a, &forcing, e),
            )
        }
        "norm" | "den" | "eq" => {
            let a = one(c, f[4])?;
            let forcing = elements(c, &t, h, f[5])?;
            match op {
                "norm" => {
                    let e = produce!(normalize_rde(c, &t, h, &a, &forcing));
                    probe(
                        c,
                        &e,
                        |x| Ok(x.normalization(&e)),
                        move |d, n| d.normalization(n, h),
                        move |v, e| verify_normalization(v, &t, h, &a, &forcing, e),
                    )
                }
                "den" => {
                    let e = produce!(bound_denominator(c, &t, h, &a, &forcing));
                    probe(
                        c,
                        &e,
                        |x| x.denominator(&e),
                        move |d, n| d.denominator(n, h),
                        move |v, e| verify_denominator_bound(v, &t, h, &a, &forcing, e),
                    )
                }
                _ => {
                    let cs = polynomial(c, &t, h - 1, f[6])?;
                    let u = level_ring(&t, h).map_err(err)?.make(c, cs).map_err(err)?;
                    let e = produce!(polynomial_equation(c, &t, h, &a, &forcing, &u));
                    probe(
                        c,
                        &e,
                        |x| Ok(x.equation(&e)),
                        move |d, n| d.equation(n, h),
                        move |v, e| verify_polynomial_equation(v, &t, h, &a, &forcing, &u, e),
                    )
                }
            }
        }
        _ => Err(format!("unknown vector operation {op}")),
    }
    .map(Ok)
}

/// One vector's evidence text, its evidence written, read back and checked.
fn run(c: &mut Ctx, op: &str, f: &[&str]) -> R<String> {
    Ok(match probe_case(c, op, f)? {
        Ok(p) => p.text,
        Err(code) => code,
    })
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
