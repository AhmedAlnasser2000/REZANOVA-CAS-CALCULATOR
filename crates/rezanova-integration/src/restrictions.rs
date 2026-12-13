// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (PORT3 G3a): ordered restrictions (port of `core/ordered-restrictions.ts`): the provenance of the conditions
//! an answer carries, as a shared sequence that never has to be expanded.
//!
//! A sequence is a tree of nodes with shared subtrees: empty, one entry (a condition with a relative path), a
//! concatenation, or a path prefix applied to a subtree. Sharing lets a sequence represent exponentially many ordered
//! occurrences (a condition met at every coefficient of every level) in linear size. Expansion is a separate, bounded
//! request ([`materialize`]); checking two sequences is structural ([`verify`]), linear in the visited node pairs.
//! Every walk uses an explicit stack. Rust's `Rc` cannot form a cycle without interior mutability, so TypeScript's
//! cycle checks have nothing to check here, and its saved format (`ordered-restrictions-wire.ts`) is not ported.

use alloc::collections::BTreeMap;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::execution::{Code, Ctx, Res, demand, fail};

/// A restriction entry: a condition with a path relative to where it is attached.
pub trait Restriction: Clone {
    /// The relative path.
    fn path(&self) -> &str;
    /// The entry with another path.
    fn with_path(&self, path: String) -> Self;
}

/// A node of an ordered restriction sequence.
#[derive(Debug, PartialEq, Eq)]
pub enum Node<C> {
    /// No restrictions.
    Empty,
    /// One entry.
    Entry(C),
    /// The parts in order.
    Concat(Vec<Rc<Node<C>>>),
    /// A path prefix applied to every entry of the child.
    Prefix(String, Rc<Node<C>>),
}

/// An ordered restriction sequence (`RestrictionSequence`).
pub type Restrictions<C> = Rc<Node<C>>;

/// The empty sequence.
pub fn empty<C>() -> Restrictions<C> {
    Rc::new(Node::Empty)
}

/// One entry.
pub fn entry<C>(c: C) -> Restrictions<C> {
    Rc::new(Node::Entry(c))
}

/// The parts in order (`concatenateRestrictions`): empty parts dropped, a single part returned as is.
pub fn concatenate<C>(ctx: &mut Ctx, parts: Vec<Restrictions<C>>) -> Res<Restrictions<C>> {
    ctx.allocate(parts.len() as u64 + 3)?;
    let mut retained: Vec<Restrictions<C>> = Vec::with_capacity(parts.len());
    for part in parts {
        ctx.tick(1)?;
        if !matches!(*part, Node::Empty) {
            retained.push(part);
        }
    }
    Ok(match retained.len() {
        0 => empty(),
        1 => retained.pop().unwrap_or_else(empty),
        _ => Rc::new(Node::Concat(retained)),
    })
}

/// A path prefix on every entry of `child` (`prefixRestrictions`); an empty prefix or child is returned as is.
pub fn prefix<C>(ctx: &mut Ctx, prefix: &str, child: Restrictions<C>) -> Res<Restrictions<C>> {
    ctx.allocate(prefix.len() as u64 + 4)?;
    if prefix.is_empty() || matches!(*child, Node::Empty) {
        return Ok(child);
    }
    Ok(Rc::new(Node::Prefix(String::from(prefix), child)))
}

/// Visits the entries in order with their full paths, stopping when `visit` returns `false`.
fn walk<C: Restriction>(
    ctx: &mut Ctx,
    root: &Restrictions<C>,
    mut visit: impl FnMut(&mut Ctx, C) -> Res<bool>,
) -> Res<()> {
    ctx.allocate(3)?;
    let mut pending: Vec<(Restrictions<C>, String)> = vec![(root.clone(), String::new())];
    while let Some((node, path)) = pending.pop() {
        ctx.tick(1)?;
        match &*node {
            Node::Empty => {}
            Node::Entry(c) => {
                let full = alloc::format!("{path}{}", c.path());
                ctx.allocate(full.len() as u64 + 3)?;
                if !visit(ctx, c.with_path(full))? {
                    return Ok(());
                }
            }
            Node::Prefix(p, child) => {
                let full = alloc::format!("{path}{p}");
                ctx.allocate(full.len() as u64 + 3)?;
                pending.push((child.clone(), full));
            }
            Node::Concat(parts) => {
                ctx.allocate(parts.len() as u64 * 3)?;
                for part in parts.iter().rev() {
                    pending.push((part.clone(), path.clone()));
                }
            }
        }
    }
    Ok(())
}

/// The entries in order with their full paths, at most `maximum` of them (`materializeRestrictions`): more is a
/// resource stop, never a decision prerequisite.
pub fn materialize<C: Restriction>(ctx: &mut Ctx, root: &Restrictions<C>, maximum: usize) -> Res<Vec<C>> {
    let mut out = Vec::new();
    let mut exceeded = false;
    walk(ctx, root, |ctx, c| {
        if out.len() >= maximum {
            exceeded = true;
            return Ok(false);
        }
        ctx.allocate(1)?;
        out.push(c);
        Ok(true)
    })?;
    if exceeded {
        // A resource stop, as TypeScript's `ctx.exhaust('restriction expansion')`.
        ctx.allocate(u64::MAX)?;
        return fail(Code::VerificationFailed, "restriction expansion");
    }
    Ok(out)
}

/// Whether some entry satisfies `predicate` (`someRestriction`), streaming.
pub fn some<C: Restriction>(ctx: &mut Ctx, root: &Restrictions<C>, mut predicate: impl FnMut(&C) -> bool) -> Res<bool> {
    let mut found = false;
    walk(ctx, root, |_, c| {
        found = predicate(&c);
        Ok(!found)
    })?;
    Ok(found)
}

/// A new sequence with every entry mapped under a path state (`mapRestrictions`): `advance` moves the state through a
/// prefix, `map` maps an entry in its state (and may fail), and shared subtrees are mapped once per state `key`.
pub fn map<A, B, S: Clone>(
    ctx: &mut Ctx,
    root: &Restrictions<A>,
    initial: S,
    key: impl Fn(&S) -> String,
    advance: impl Fn(&S, &str) -> S,
    map: impl Fn(&mut Ctx, &A, &S) -> Res<B>,
) -> Res<Restrictions<B>> {
    enum Work<A, S> {
        Enter(Restrictions<A>, S),
        Leave(Restrictions<A>, S),
    }
    let mut done: BTreeMap<(usize, String), Restrictions<B>> = BTreeMap::new();
    let mut results: Vec<Restrictions<B>> = Vec::new();
    let mut pending = vec![Work::Enter(root.clone(), initial)];
    ctx.allocate(4)?;
    while let Some(work) = pending.pop() {
        ctx.tick(1)?;
        match work {
            Work::Enter(node, state) => {
                let identity = (Rc::as_ptr(&node) as usize, key(&state));
                ctx.allocate(identity.1.len() as u64)?;
                if let Some(known) = done.get(&identity) {
                    results.push(known.clone());
                    continue;
                }
                match &*node {
                    Node::Empty => results.push(empty()),
                    Node::Entry(c) => results.push(entry(map(ctx, c, &state)?)),
                    Node::Prefix(p, child) => {
                        let inner = advance(&state, p);
                        pending.push(Work::Leave(node.clone(), state));
                        pending.push(Work::Enter(child.clone(), inner));
                    }
                    Node::Concat(parts) => {
                        pending.push(Work::Leave(node.clone(), state.clone()));
                        for part in parts.iter().rev() {
                            pending.push(Work::Enter(part.clone(), state.clone()));
                        }
                    }
                }
                if matches!(&*node, Node::Empty | Node::Entry(_)) {
                    let last = results.last().cloned().unwrap_or_else(empty);
                    done.insert(identity, last);
                }
            }
            Work::Leave(node, state) => {
                let identity = (Rc::as_ptr(&node) as usize, key(&state));
                let built = match &*node {
                    Node::Prefix(p, _) => {
                        let child = results.pop().unwrap_or_else(empty);
                        prefix(ctx, p, child)?
                    }
                    Node::Concat(parts) => {
                        let split = results.len() - parts.len();
                        let mapped = results.split_off(split);
                        concatenate(ctx, mapped)?
                    }
                    _ => return fail(Code::VerificationFailed, "restriction mapping"),
                };
                ctx.allocate(2)?;
                done.insert(identity, built.clone());
                results.push(built);
            }
        }
    }
    demand(
        results.len() == 1,
        Code::VerificationFailed,
        "restriction mapping result",
    )?;
    Ok(results.pop().unwrap_or_else(empty))
}

/// Checks two sequences node by node (`verifyOrderedRestrictions`): the same kinds, prefixes and part counts, and
/// `check` on every pair of entries; each pair of shared nodes is compared once.
pub fn verify<C>(
    ctx: &mut Ctx,
    expected: &Restrictions<C>,
    actual: &Restrictions<C>,
    mut check: impl FnMut(&C, &C) -> Res<()>,
) -> Res<()> {
    ctx.allocate(4)?;
    let mut pending = vec![(expected.clone(), actual.clone())];
    let mut seen: BTreeMap<(usize, usize), ()> = BTreeMap::new();
    while let Some((a, b)) = pending.pop() {
        ctx.tick(1)?;
        if seen
            .insert((Rc::as_ptr(&a) as usize, Rc::as_ptr(&b) as usize), ())
            .is_some()
        {
            continue;
        }
        match (&*a, &*b) {
            (Node::Empty, Node::Empty) => {}
            (Node::Entry(x), Node::Entry(y)) => check(x, y)?,
            (Node::Prefix(p, x), Node::Prefix(q, y)) if p == q => pending.push((x.clone(), y.clone())),
            (Node::Concat(xs), Node::Concat(ys)) if xs.len() == ys.len() => {
                ctx.allocate(xs.len() as u64 * 2)?;
                for (x, y) in xs.iter().zip(ys).rev() {
                    pending.push((x.clone(), y.clone()));
                }
            }
            _ => return fail(Code::VerificationFailed, "restriction provenance"),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
