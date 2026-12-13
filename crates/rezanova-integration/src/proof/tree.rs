// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The tree format of Rust's tower, logarithmic and hyperexponential proofs (PORT3 G5c; owner decision, 2026-12-08).
//!
//! A proof's evidence is a tree of typed pieces: lists, and atoms (nothing, an integer, a rational, text, a
//! multivariate polynomial over Q, a tower element in canonical form). Each evidence type converts itself to a tree and
//! back ([`crate::proof::evidence`]); the same trees, printed as text, are the parity vectors' evidence, so one reader
//! serves proofs and the comparison with TypeScript on tampered evidence.
//!
//! **The bytes,** after the header (`RZNI`, version 1, the kind): a count, then the distinct subtrees in post-order of
//! first occurrence, each a tag and its payload (a list's children by the indices of earlier nodes); the root is the
//! last node. Equal subtrees are stored once, so a proof is as large as its distinct pieces and one tree has exactly one
//! encoding. The reader keeps shared nodes shared, checks the bounds (bytes, distinct nodes, nesting), every atom's
//! canonical form and every index, and a decoded tree must re-encode to its own bytes.

use alloc::collections::BTreeMap;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::RationalField;
use crate::multivariate::{MvRing, Term};
use crate::rational::Rational;
use crate::tower::{Element, Tower};
use crate::zmv::ZRing;

use super::wire::{Bounds, Reader, Writer};
use super::{MAGIC, VERSION};

/// A piece of a proof's evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Node {
    /// Nothing (`-`).
    Null,
    /// An integer.
    Int(BigInt),
    /// A rational.
    Rational(Rational),
    /// Text: a tag or a condition's path.
    Text(String),
    /// A multivariate polynomial over Q with `arity` variables, its terms highest first.
    Poly(usize, Vec<Term<Rational>>),
    /// A tower element of height `arity`, canonical.
    Element(usize, Element),
    /// A list.
    List(Vec<Rc<Node>>),
    /// Rust's own certificates within a piece of evidence (printed `*` in the parity vectors, where TypeScript has its
    /// own evidence instead).
    Own(Rc<Node>),
}

/// The bounds of a tree proof: 16 MiB, a million distinct nodes, nesting 4096.
pub const TREE_BOUNDS: Bounds = Bounds {
    bytes: 16 * 1024 * 1024,
    nodes: 1_000_000,
    depth: 4096,
};

const NULL: u8 = 0;
const INT: u8 = 1;
const RATIONAL: u8 = 2;
const TEXT: u8 = 3;
const POLY: u8 = 4;
const ELEMENT: u8 = 5;
const LIST: u8 = 6;
const OWN: u8 = 7;

/// A node's own bytes, its children given by their indices.
fn own_bytes(node: &Node, children: &[u64]) -> Vec<u8> {
    let mut w = Writer::default();
    match node {
        Node::Null => w.raw(&[NULL]),
        Node::Int(n) => {
            w.raw(&[INT]);
            w.integer(n);
        }
        Node::Rational(q) => {
            w.raw(&[RATIONAL]);
            w.rational(q);
        }
        Node::Text(t) => {
            w.raw(&[TEXT]);
            w.text(t);
        }
        Node::Poly(arity, terms) => {
            w.raw(&[POLY]);
            w.varint(*arity as u64);
            w.varint(terms.len() as u64);
            for t in terms {
                for &p in &t.powers {
                    w.varint(p);
                }
                w.rational(&t.coefficient);
            }
        }
        Node::Element(arity, e) => {
            w.raw(&[ELEMENT]);
            w.varint(*arity as u64);
            for p in [&e.num, &e.den] {
                w.varint(p.terms().len() as u64);
                for t in p.terms() {
                    for &x in &t.powers {
                        w.varint(x);
                    }
                    w.integer(&t.coefficient);
                }
            }
        }
        Node::List(_) => {
            w.raw(&[LIST]);
            w.varint(children.len() as u64);
            for &c in children {
                w.varint(c);
            }
        }
        Node::Own(_) => {
            w.raw(&[OWN]);
            w.varint(children.first().copied().unwrap_or(0));
        }
    }
    w.bytes
}

/// The canonical bytes of a proof of `kind` whose evidence is `root`.
pub fn encode(ctx: &mut Ctx, kind: u64, root: &Rc<Node>) -> Res<Vec<u8>> {
    let mut table: Vec<Vec<u8>> = Vec::new();
    let mut index: BTreeMap<Vec<u8>, u64> = BTreeMap::new();
    let mut memo: BTreeMap<usize, u64> = BTreeMap::new();
    // An explicit post-order: (node, children visited).
    let mut stack: Vec<(Rc<Node>, bool)> = alloc::vec![(root.clone(), false)];
    while let Some((node, visited)) = stack.pop() {
        ctx.tick(1)?;
        let address = Rc::as_ptr(&node) as usize;
        if memo.contains_key(&address) {
            continue;
        }
        let children: &[Rc<Node>] = match &*node {
            Node::List(xs) => xs,
            Node::Own(x) => core::slice::from_ref(x),
            _ => &[],
        };
        if !visited {
            stack.push((node.clone(), true));
            for c in children.iter().rev() {
                stack.push((c.clone(), false));
            }
            continue;
        }
        let ids: Vec<u64> = children
            .iter()
            .map(|c| memo.get(&(Rc::as_ptr(c) as usize)).copied().unwrap_or(u64::MAX))
            .collect();
        let bytes = own_bytes(&node, &ids);
        ctx.allocate(bytes.len() as u64 / 8 + 1)?;
        let id = match index.get(&bytes) {
            Some(&id) => id,
            None => {
                let id = table.len() as u64;
                index.insert(bytes.clone(), id);
                table.push(bytes);
                id
            }
        };
        memo.insert(address, id);
    }
    let root_id = memo.get(&(Rc::as_ptr(root) as usize)).copied().unwrap_or(0);
    demand(
        root_id + 1 == table.len() as u64,
        Code::VerificationFailed,
        "tree root is the last node",
    )?;
    let mut w = Writer::default();
    w.raw(&MAGIC);
    w.varint(VERSION);
    w.varint(kind);
    w.varint(table.len() as u64);
    for bytes in &table {
        w.raw(bytes);
    }
    Ok(w.bytes)
}

/// Reads the terms of a polynomial with `arity` variables.
fn terms<E>(
    ctx: &mut Ctx,
    r: &mut Reader<'_>,
    arity: usize,
    coefficient: impl Fn(&mut Ctx, &mut Reader<'_>) -> Res<E>,
) -> Res<Vec<Term<E>>> {
    let n = r.count(ctx)?;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let mut powers = Vec::with_capacity(arity);
        for _ in 0..arity {
            powers.push(r.varint(ctx)?);
        }
        out.push(Term {
            powers,
            coefficient: coefficient(ctx, r)?,
        });
    }
    Ok(out)
}

/// Decodes a proof of `kind` within `bounds`: its evidence tree, shared nodes kept shared.
pub fn decode(ctx: &mut Ctx, kind: u64, bytes: &[u8], bounds: Bounds) -> Res<Rc<Node>> {
    let mut r = Reader::new(bytes, bounds)?;
    demand(
        r.raw(ctx, MAGIC.len())? == MAGIC,
        Code::InvalidInput,
        "not a Rust Integration proof",
    )?;
    demand(
        r.varint(ctx)? == VERSION,
        Code::InvalidInput,
        "unsupported proof version",
    )?;
    demand(r.varint(ctx)? == kind, Code::InvalidInput, "another proof kind")?;
    let count = r.count(ctx)?;
    demand(
        count >= 1 && count as u64 <= bounds.nodes,
        Code::InvalidInput,
        "proof exceeds its value bound",
    )?;
    let mut nodes: Vec<Rc<Node>> = Vec::with_capacity(count);
    let mut depths: Vec<u32> = Vec::with_capacity(count);
    for _ in 0..count {
        ctx.tick(1)?;
        let tag = r.raw(ctx, 1)?[0];
        let (node, depth) = match tag {
            NULL => (Node::Null, 0),
            INT => (Node::Int(r.integer(ctx)?), 0),
            RATIONAL => (Node::Rational(r.rational(ctx)?), 0),
            TEXT => (Node::Text(r.text(ctx)?), 0),
            POLY => {
                let arity = r.varint(ctx)? as usize;
                demand(arity <= 4096, Code::InvalidInput, "polynomial arity")?;
                let ts = terms(ctx, &mut r, arity, |c, r| r.rational(c))?;
                let p = MvRing::new(RationalField, arity).make(ctx, ts.clone())?;
                demand(
                    p.terms() == ts.as_slice(),
                    Code::InvalidInput,
                    "non-canonical polynomial",
                )?;
                (Node::Poly(arity, ts), 0)
            }
            ELEMENT => {
                let arity = r.varint(ctx)? as usize;
                demand(arity <= 4096, Code::InvalidInput, "element height")?;
                let zr = ZRing::new(arity);
                let nt = terms(ctx, &mut r, arity, |c, r| r.integer(c))?;
                let dt = terms(ctx, &mut r, arity, |c, r| r.integer(c))?;
                let (n, d) = (zr.make(ctx, nt.clone())?, zr.make(ctx, dt.clone())?);
                demand(
                    n.terms() == nt.as_slice() && d.terms() == dt.as_slice(),
                    Code::InvalidInput,
                    "non-canonical element polynomial",
                )?;
                let e = Element { num: n, den: d };
                let canonical = Tower { levels: Vec::new() }.make(ctx, arity, e.num.clone(), e.den.clone())?;
                demand(canonical == e, Code::InvalidInput, "non-canonical tower element")?;
                (Node::Element(arity, e), 0)
            }
            LIST => {
                let n = r.count(ctx)?;
                let (mut xs, mut depth) = (Vec::with_capacity(n), 0u32);
                for _ in 0..n {
                    let i = r.varint(ctx)? as usize;
                    demand(i < nodes.len(), Code::InvalidInput, "tree child index")?;
                    depth = depth.max(depths[i] + 1);
                    xs.push(nodes[i].clone());
                }
                demand(
                    depth <= bounds.depth,
                    Code::InvalidInput,
                    "proof exceeds its depth bound",
                )?;
                (Node::List(xs), depth)
            }
            OWN => {
                let i = r.varint(ctx)? as usize;
                demand(i < nodes.len(), Code::InvalidInput, "tree child index")?;
                let depth = depths[i] + 1;
                demand(
                    depth <= bounds.depth,
                    Code::InvalidInput,
                    "proof exceeds its depth bound",
                )?;
                (Node::Own(nodes[i].clone()), depth)
            }
            _ => return fail(Code::InvalidInput, "tree node tag"),
        };
        ctx.allocate(4)?;
        nodes.push(Rc::new(node));
        depths.push(depth);
    }
    r.finish()?;
    let root = nodes.pop().unwrap_or_else(|| Rc::new(Node::Null));
    demand(
        encode(ctx, kind, &root)? == bytes,
        Code::InvalidInput,
        "non-canonical proof encoding",
    )?;
    Ok(root)
}

/// The kind a proof's header names, read within `bounds` (the rest is read by [`decode`]).
pub fn kind_of(ctx: &mut Ctx, bytes: &[u8], bounds: Bounds) -> Res<u64> {
    let mut r = Reader::new(bytes, bounds)?;
    demand(
        r.raw(ctx, MAGIC.len())? == MAGIC,
        Code::InvalidInput,
        "not a Rust Integration proof",
    )?;
    demand(
        r.varint(ctx)? == VERSION,
        Code::InvalidInput,
        "unsupported proof version",
    )?;
    r.varint(ctx)
}
