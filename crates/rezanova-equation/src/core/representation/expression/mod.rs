// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The hash-consed expression graph of Equation's core (port of `representation/expression.ts`).
//!
//! Every node is interned, so structurally equal expressions are one id and shared subexpressions cost memory once.
//! Builders canonicalize, but only in ways that preserve both value and natural domain:
//! - nested sums and products are flattened and commutative arguments are ordered by store-independent SHA-256
//!   digests;
//! - pure-number arithmetic is folded exactly (rationals, powers of i, special values such as exp(0) and |−3|);
//! - numeric coefficients of identical terms are merged, and integer exponents of identical bases are merged only
//!   when they share a sign, or for any signs when the base is a nonzero constant (so ln 8/ln 2 = 3);
//! - number-only logarithms are canonical: log q = m·log r for rational q > 0 with r > 1 not a perfect power,
//!   log(q^c) = c·log q, exp(c·log q) = q^c and log(exp c) = c for real constants c;
//! - trig: a π-multiple term of a sin/cos/tan argument is reduced by whole periods, the classic special angles
//!   (multiples of π/6 and π/4) are exact, and asin/acos/atan at ±1/2, ±1, 0 are q·π;
//! - a zero coefficient drops a term only when that term is defined everywhere ("total"); otherwise 0·t stays.
//!
//! Nothing cancels: x/x, x⁰, log(eˣ) and √(x²) stay as written. Node creation order is kept exactly as TypeScript's
//! (ids appear in interning keys), and the store owns the execution context, as TypeScript's `store.ctx`.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{igcd, ipow, iroot, perfect_power};
use crate::core::algebra::rational::{Rational, r_add, r_from_integer, r_multiply, r_subtract, rational};
use crate::core::algebraic::root_of::RootOf;
use crate::core::execution::{Code, Ctx, EqError, Res, demand};
use crate::core::insertion::InsertionMap;
use crate::core::representation::digest::sha256;
use crate::core::representation::enclosure::Bounds;
use crate::core::representation::root_identity::RootCatalog;

mod functions;

/// An expression's id in its store.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ExprId(pub u32);

impl std::fmt::Display for ExprId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// The named constants (e is stored as exp(1)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Constant {
    /// π.
    Pi,
    /// The imaginary unit.
    I,
}

impl Constant {
    /// The constant's name in TypeScript (`pi`, `i`).
    pub fn name(self) -> &'static str {
        match self {
            Constant::Pi => "pi",
            Constant::I => "i",
        }
    }
}

/// The functions of the core; `Lambertw` is the principal branch W₀, `Lambertwm1` the real branch W₋₁.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Func {
    /// exp.
    Exp,
    /// The natural logarithm.
    Log,
    /// sin.
    Sin,
    /// cos.
    Cos,
    /// tan.
    Tan,
    /// arcsin.
    Asin,
    /// arccos.
    Acos,
    /// arctan.
    Atan,
    /// The absolute value.
    Abs,
    /// W₀.
    Lambertw,
    /// W₋₁.
    Lambertwm1,
}

/// Every function, in TypeScript's `FUNCTION_NAMES` order.
pub const FUNCTIONS: [Func; 11] = [
    Func::Exp,
    Func::Log,
    Func::Sin,
    Func::Cos,
    Func::Tan,
    Func::Asin,
    Func::Acos,
    Func::Atan,
    Func::Abs,
    Func::Lambertw,
    Func::Lambertwm1,
];

impl Func {
    /// The function's name in TypeScript.
    pub fn name(self) -> &'static str {
        match self {
            Func::Exp => "exp",
            Func::Log => "log",
            Func::Sin => "sin",
            Func::Cos => "cos",
            Func::Tan => "tan",
            Func::Asin => "asin",
            Func::Acos => "acos",
            Func::Atan => "atan",
            Func::Abs => "abs",
            Func::Lambertw => "lambertw",
            Func::Lambertwm1 => "lambertwm1",
        }
    }

    /// The function named `name`.
    pub fn from_name(name: &str) -> Option<Func> {
        FUNCTIONS.into_iter().find(|f| f.name() == name)
    }

    /// Defined, finite and real wherever its argument is (exp, sin, cos, abs).
    fn total(self) -> bool {
        matches!(self, Func::Exp | Func::Sin | Func::Cos | Func::Abs)
    }
}

/// One coordinate's rational bounds in a point's box.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PointBound {
    /// Lower bound.
    pub lo: Rational,
    /// Upper bound.
    pub hi: Rational,
}

/// An expression node.
#[derive(Clone, Debug)]
pub enum Node {
    /// A rational number.
    Number(Rational),
    /// A symbol.
    Symbol(String),
    /// π or i.
    Constant(Constant),
    /// An algebraic number, by its canonical identity.
    Algebraic {
        /// The catalog's representative.
        root: RootOf,
        /// The minimal polynomial.
        poly: Vec<BigInt>,
        /// The catalog index.
        index: usize,
    },
    /// A sum (constant first, then canonical order).
    Add(Vec<ExprId>),
    /// A product (numeric coefficient first, then canonical order).
    Mul(Vec<ExprId>),
    /// A power.
    Pow {
        /// The base.
        base: ExprId,
        /// The exponent.
        exponent: ExprId,
    },
    /// A function application.
    Apply {
        /// The function.
        func: Func,
        /// Its argument.
        arg: ExprId,
    },
    /// The unique real zero of `expr` (in the bound variable [`ISOLATED_VARIABLE`]) with lo < zero < hi, where `expr`
    /// is defined and strictly monotone on [lo, hi] with sign `lo_sign` just above lo. A leaf.
    Isolated {
        /// The function, in the bound variable.
        expr: ExprId,
        /// Lower end.
        lo: Rational,
        /// Upper end.
        hi: Rational,
        /// The sign just above `lo`: 1 or −1.
        lo_sign: i8,
    },
    /// Coordinate `index` of the unique real solution of the square `system` (in the bound variables
    /// `pointVariable(0…n−1)`) in `bounds`. A leaf like `Isolated`.
    IsolatedPoint {
        /// The system, in the bound variables.
        system: Vec<ExprId>,
        /// The box.
        bounds: Vec<PointBound>,
        /// The coordinate.
        index: usize,
    },
}

/// The bound variable of isolated zeros (users cannot name it: rows accept Latin letters only).
pub const ISOLATED_VARIABLE: &str = "ξ";

/// The bound variables of isolated points: ξ1, ξ2, …
pub fn point_variable(i: usize) -> String {
    format!("{ISOLATED_VARIABLE}{}", i + 1)
}

#[derive(Clone, Debug)]
struct Entry {
    node: Node,
    digest: String,
    /// Tree size (repeated subtrees counted each time): an exact progress measure.
    size: BigInt,
    height: u32,
    /// Defined, finite and real for every assignment of its symbols, in ℝ and in ℂ.
    total: bool,
    /// A number-only expression that is real by construction (conservative).
    real: bool,
}

/// Largest chunk handed to a single allocation charge.
const ALLOCATION_CHUNK: u64 = 1 << 52;
const MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;

/// A nonnegative count that sizes later work. A count beyond the safe-integer range would need more units than any
/// budget holds, so it is charged as allocation, which stops with the typed allocation stop.
pub fn safe_count(ctx: &mut Ctx, n: &BigInt) -> Res<u64> {
    demand(!n.is_negative(), Code::InvalidInput, "negative count")?;
    if *n <= BigInt::from(MAX_SAFE_INTEGER) {
        return Ok(n.to_i64().unwrap_or(0) as u64);
    }
    let mut left = n.clone();
    let chunk = BigInt::from(ALLOCATION_CHUNK);
    while left.is_positive() {
        let units = if left < chunk {
            left.to_i64().unwrap_or(0) as u64
        } else {
            ALLOCATION_CHUNK
        };
        ctx.allocate(units)?;
        left = &left - &chunk;
    }
    Err(EqError {
        code: Code::InvalidInput,
        reason: "count beyond any budget",
    })
}

/// Whether `name` is a symbol name: a letter, then letters, digits or underscores.
pub fn is_symbol_name(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(c) if c.is_alphabetic() => chars.all(|c| c.is_alphabetic() || c.is_numeric() || c == '_'),
        _ => false,
    }
}

/// A node's children.
pub fn children_of(node: &Node) -> Vec<ExprId> {
    match node {
        Node::Add(args) | Node::Mul(args) => args.clone(),
        Node::Pow { base, exponent } => vec![*base, *exponent],
        Node::Apply { arg, .. } => vec![*arg],
        _ => Vec::new(),
    }
}

fn rat_text(r: &Rational) -> String {
    format!("{}/{}", r.num, r.den)
}

fn is_one(r: &Rational) -> bool {
    r.num.is_one() && r.den.is_one()
}

/// The expression store: interned nodes, the root catalog and the execution context.
#[derive(Debug)]
pub struct ExpressionStore {
    /// The execution context every builder charges.
    pub ctx: Ctx,
    /// Canonical identities of algebraic numbers.
    pub roots: RootCatalog,
    entries: Vec<Entry>,
    intern: BTreeMap<String, ExprId>,
    /// Enclosures by (precision, node): pure facts, kept per store as TypeScript's `ENCLOSURES`.
    pub(crate) enclosures: BTreeMap<(u64, ExprId), Bounds>,
    /// The narrowest interval found per isolated zero (TypeScript's `ISOLATED`).
    pub(crate) isolated: BTreeMap<ExprId, Bounds>,
    /// Per-store memos of pure facts (TypeScript's WeakMap caches keyed by the store).
    pub(crate) memo: Memo,
    /// While positive, the decomposition's cases on two or more letters keep their bounds instead of sign conditions
    /// (W3a: the outer-power step's inner problems, owner's decision of 2026-12-25).
    pub(crate) bounds_only: u32,
}

/// Per-store memos: each maps a node to a fact about its value, which never changes.
#[derive(Debug, Default)]
pub(crate) struct Memo {
    /// `angles.unitPoint`.
    pub(crate) unit_points: BTreeMap<ExprId, Option<crate::core::representation::evaluate::ExactValue>>,
    /// `angles.angleLinearIsZero`.
    pub(crate) angle_zero: BTreeMap<ExprId, Option<bool>>,
    /// `log-zero.algebraicLogIsZero`.
    pub(crate) log_zero: BTreeMap<ExprId, Option<bool>>,
    /// `real-order.realSign` (TypeScript's `SIGNS`).
    pub(crate) signs: BTreeMap<ExprId, i8>,
    /// Certified points' systems and best boxes, by system and box (`krawczyk.ts`'s `SYSTEMS`).
    pub(crate) points: BTreeMap<String, crate::core::numeric::krawczyk::PointEntry>,
}

impl ExpressionStore {
    /// An empty store charging `ctx`.
    pub fn new(ctx: Ctx) -> ExpressionStore {
        ExpressionStore {
            ctx,
            roots: RootCatalog::default(),
            entries: Vec::new(),
            intern: BTreeMap::new(),
            enclosures: BTreeMap::new(),
            isolated: BTreeMap::new(),
            memo: Memo::default(),
            bounds_only: 0,
        }
    }

    /// The number of nodes.
    pub fn count(&self) -> usize {
        self.entries.len()
    }

    fn entry(&self, id: ExprId) -> &Entry {
        &self.entries[id.0 as usize]
    }

    /// [`Ctx::capped`] for work on the store itself (EQUATION-CHECK1).
    pub fn capped<T>(&mut self, cap: u64, f: impl FnOnce(&mut ExpressionStore) -> Res<T>) -> Res<Option<T>> {
        let outer = self.ctx.open_cap(cap);
        let r = f(self);
        self.ctx.close_cap(outer, r)
    }

    /// A node.
    pub fn node(&self, id: ExprId) -> &Node {
        &self.entry(id).node
    }

    /// A node's SHA-256 digest (store-independent).
    pub fn digest(&self, id: ExprId) -> &str {
        &self.entry(id).digest
    }

    /// A node's tree size.
    pub fn size(&self, id: ExprId) -> &BigInt {
        &self.entry(id).size
    }

    /// A node's height.
    pub fn height(&self, id: ExprId) -> u32 {
        self.entry(id).height
    }

    /// Defined, finite and real for every assignment of its symbols.
    pub fn is_total(&self, id: ExprId) -> bool {
        self.entry(id).total
    }

    /// Number-only and real by construction (conservative: false means unknown).
    pub fn is_real_constant(&self, id: ExprId) -> bool {
        self.entry(id).real
    }

    /// Canonical, store-independent order. Equal digests of distinct nodes would be a SHA-256 collision.
    pub fn compare(&self, a: ExprId, b: ExprId) -> Ordering {
        if a == b {
            return Ordering::Equal;
        }
        let (da, db) = (self.digest(a), self.digest(b));
        assert!(da != db, "expression digest collision");
        da.cmp(db)
    }

    /// Sorts ids in canonical order.
    pub fn sort(&self, ids: &mut [ExprId]) {
        ids.sort_by(|a, b| self.compare(*a, *b));
    }

    fn real_by_construction(&self, node: &Node) -> bool {
        let real = |c: ExprId| self.entry(c).real;
        let positive_number = |c: ExprId| matches!(&self.entry(c).node, Node::Number(v) if v.num.is_positive());
        match node {
            Node::Number(_) => true,
            Node::Symbol(_) => false,
            Node::Constant(c) => *c == Constant::Pi,
            Node::Algebraic { root, .. } => matches!(root, RootOf::Real(_)),
            Node::Isolated { .. } | Node::IsolatedPoint { .. } => true,
            Node::Add(args) | Node::Mul(args) => args.iter().all(|a| real(*a)),
            Node::Pow { base, exponent } => {
                let positive_integer =
                    matches!(&self.entry(*exponent).node, Node::Number(v) if v.den.is_one() && v.num.is_positive());
                // Real and defined: a positive integer power of a real constant, or any real power of a positive one.
                real(*base)
                    && real(*exponent)
                    && (positive_integer || positive_number(*base) || self.is_positive_constant(*base))
            }
            Node::Apply { func, arg } => {
                if !real(*arg) {
                    return false;
                }
                match func {
                    Func::Exp | Func::Sin | Func::Cos | Func::Atan | Func::Abs => true,
                    Func::Log => positive_number(*arg) || self.is_positive_constant(*arg),
                    // Defined for a rational argument in [−1, 1].
                    Func::Asin | Func::Acos => {
                        matches!(&self.entry(*arg).node, Node::Number(v) if v.num.abs() <= v.den)
                    }
                    _ => false,
                }
            }
        }
    }

    /// Positive by construction: π, exp(real), positive numbers, products and powers of these.
    pub(crate) fn is_positive_constant(&self, id: ExprId) -> bool {
        match &self.entry(id).node {
            Node::Number(v) => v.num.is_positive(),
            Node::Constant(c) => *c == Constant::Pi,
            Node::Apply { func: Func::Exp, arg } => self.entry(*arg).real,
            // log q > 0 for a rational q > 1.
            Node::Apply { func: Func::Log, arg } => matches!(self.number_value(*arg), Some(q) if q.num > q.den),
            Node::Apply { .. } => false,
            Node::Mul(args) => args.iter().all(|a| self.is_positive_constant(*a)),
            Node::Pow { base, exponent } => self.is_positive_constant(*base) && self.entry(*exponent).real,
            _ => false,
        }
    }

    /// Never zero wherever defined: nonzero constants, and exp of anything.
    fn known_nonzero(&self, id: ExprId) -> bool {
        match &self.entry(id).node {
            Node::Apply { func: Func::Exp, .. } => true,
            Node::Constant(_) | Node::Algebraic { .. } => true,
            Node::Apply { func: Func::Log, arg } => matches!(self.number_value(*arg), Some(v) if v.num != v.den),
            _ => self.is_positive_constant(id),
        }
    }

    /// The node's value when it is a number.
    pub fn number_value(&self, id: ExprId) -> Option<&Rational> {
        match self.node(id) {
            Node::Number(v) => Some(v),
            _ => None,
        }
    }

    fn number_of(&self, id: ExprId) -> Option<Rational> {
        self.number_value(id).cloned()
    }

    fn make(&mut self, key: String, node: Node, digest_text: &str, children: &[ExprId], total: bool) -> Res<ExprId> {
        self.ctx.tick(1)?;
        if let Some(&existing) = self.intern.get(&key) {
            return Ok(existing);
        }
        self.ctx.allocate(4 + children.len() as u64)?;
        let mut size = BigInt::ONE;
        let mut height = 0;
        for c in children {
            let e = self.entry(*c);
            size = &size + &e.size;
            height = height.max(e.height);
        }
        let id = ExprId(self.entries.len() as u32);
        let real = self.real_by_construction(&node);
        // A number-only expression that is real by construction is defined, hence total.
        let digest = sha256(&mut self.ctx, digest_text)?;
        self.entries.push(Entry {
            node,
            digest,
            size,
            height: height + 1,
            total: total || real,
            real,
        });
        self.intern.insert(key, id);
        Ok(id)
    }

    // ---- leaves ----

    /// A rational number.
    pub fn number(&mut self, value: Rational) -> Res<ExprId> {
        let text = rat_text(&value);
        self.make(
            format!("n:{text}"),
            Node::Number(value),
            &format!("n|{text}"),
            &[],
            true,
        )
    }

    /// An integer.
    pub fn integer(&mut self, value: impl Into<BigInt>) -> Res<ExprId> {
        let v = rational(&mut self.ctx, value.into(), BigInt::ONE)?;
        self.number(v)
    }

    /// numerator/denominator.
    pub fn fraction(&mut self, numerator: impl Into<BigInt>, denominator: impl Into<BigInt>) -> Res<ExprId> {
        let v = rational(&mut self.ctx, numerator.into(), denominator.into())?;
        self.number(v)
    }

    /// A symbol.
    pub fn symbol(&mut self, name: &str) -> Res<ExprId> {
        demand(is_symbol_name(name), Code::InvalidInput, "invalid symbol name")?;
        let units = (name.chars().count() as u64).div_ceil(16);
        self.ctx.charge_units(units, units)?;
        self.make(
            format!("s:{name}"),
            Node::Symbol(name.to_string()),
            &format!("s|{name}"),
            &[],
            true,
        )
    }

    /// π, i or e (stored as exp(1)).
    pub fn constant(&mut self, name: &str) -> Res<ExprId> {
        match name {
            "e" => {
                let one = self.integer(1)?;
                self.exp(one)
            }
            "pi" => self.make("c:pi".into(), Node::Constant(Constant::Pi), "c|pi", &[], true),
            "i" => self.make("c:i".into(), Node::Constant(Constant::I), "c|i", &[], false),
            _ => Err(EqError {
                code: Code::InvalidInput,
                reason: "unknown constant",
            }),
        }
    }

    /// π.
    pub fn pi(&mut self) -> Res<ExprId> {
        self.constant("pi")
    }

    /// i.
    pub fn imaginary_unit(&mut self) -> Res<ExprId> {
        self.constant("i")
    }

    /// An algebraic number, stored by canonical identity; rational roots become numbers.
    pub fn algebraic(&mut self, root: &RootOf) -> Res<ExprId> {
        let canonical = self.roots.canonical(&mut self.ctx, root)?;
        let c = &canonical.poly;
        if c.len() == 2 {
            let v = rational(&mut self.ctx, -&c[0], c[1].clone())?;
            return self.number(v);
        }
        let real = matches!(canonical.root, RootOf::Real(_));
        let key = format!("r:{}", canonical.key);
        let text = format!("r|{}", canonical.key);
        self.make(
            key,
            Node::Algebraic {
                root: canonical.root,
                poly: canonical.poly,
                index: canonical.index,
            },
            &text,
            &[],
            real,
        )
    }

    /// An isolated real zero of `f` in `variable`. The certificate is checked by its producers and verifiers, not
    /// here; the same zero from any variable name is one node.
    pub fn isolated(&mut self, f: ExprId, variable: &str, lo: Rational, hi: Rational, lo_sign: i8) -> Res<ExprId> {
        demand(
            &lo.num * &hi.den < &hi.num * &lo.den,
            Code::InvalidInput,
            "an isolating interval needs lo < hi",
        )?;
        let expr = if variable == ISOLATED_VARIABLE {
            f
        } else {
            let xi = self.symbol(ISOLATED_VARIABLE)?;
            let mut map = BTreeMap::new();
            map.insert(variable.to_string(), xi);
            self.substitute(f, &map)?
        };
        let free = self.free_symbols(&[expr])?;
        demand(
            free.iter().all(|s| s == ISOLATED_VARIABLE),
            Code::InvalidInput,
            "an isolated zero has one variable",
        )?;
        let text = format!("{}|{}|{}|{lo_sign}", self.digest(expr), rat_text(&lo), rat_text(&hi));
        self.make(
            format!("i:{text}"),
            Node::Isolated { expr, lo, hi, lo_sign },
            &format!("i|{text}"),
            &[],
            true,
        )
    }

    /// Coordinate `index` of the solution of `system` (in `variables`) in `bounds`. The certificate is checked by its
    /// producers and verifiers, not here.
    pub fn isolated_point(
        &mut self,
        system: &[ExprId],
        variables: &[String],
        bounds: &[PointBound],
        index: usize,
    ) -> Res<ExprId> {
        let n = variables.len();
        demand(
            n >= 2 && system.len() == n && bounds.len() == n && index < n,
            Code::InvalidInput,
            "an isolated point needs a square system",
        )?;
        for b in bounds {
            demand(
                &b.lo.num * &b.hi.den < &b.hi.num * &b.lo.den,
                Code::InvalidInput,
                "a point box needs lo < hi",
            )?;
        }
        let mut bound = BTreeMap::new();
        for (i, v) in variables.iter().enumerate() {
            let s = self.symbol(&point_variable(i))?;
            bound.insert(v.clone(), s);
        }
        let mut exprs = Vec::new();
        for f in system {
            exprs.push(self.substitute(*f, &bound)?);
        }
        let names: Vec<String> = (0..n).map(point_variable).collect();
        for e in &exprs {
            let free = self.free_symbols(&[*e])?;
            demand(
                free.iter().all(|s| names.contains(s)),
                Code::InvalidInput,
                "an isolated point has only its own variables",
            )?;
        }
        let digests = exprs
            .iter()
            .map(|e| self.digest(*e).to_string())
            .collect::<Vec<_>>()
            .join(",");
        let boxes = bounds
            .iter()
            .map(|b| format!("{}:{}", rat_text(&b.lo), rat_text(&b.hi)))
            .collect::<Vec<_>>()
            .join(",");
        let text = format!("{digests}|{boxes}|{index}");
        self.make(
            format!("p:{text}"),
            Node::IsolatedPoint {
                system: exprs,
                bounds: bounds.to_vec(),
                index,
            },
            &format!("p|{text}"),
            &[],
            true,
        )
    }

    /// The system of an isolated point, in `variables`.
    pub fn isolated_point_system(&mut self, id: ExprId, variables: &[String]) -> Res<Vec<ExprId>> {
        let Node::IsolatedPoint { system, .. } = self.node(id).clone() else {
            return Err(EqError {
                code: Code::InvalidInput,
                reason: "not an isolated point",
            });
        };
        let mut map = BTreeMap::new();
        for (i, v) in variables.iter().enumerate() {
            let s = self.symbol(v)?;
            map.insert(point_variable(i), s);
        }
        let mut out = Vec::new();
        for e in system {
            out.push(self.substitute(e, &map)?);
        }
        Ok(out)
    }

    /// The function of an isolated zero, in `variable`.
    pub fn isolated_in(&mut self, id: ExprId, variable: &str) -> Res<ExprId> {
        let Node::Isolated { expr, .. } = self.node(id).clone() else {
            return Err(EqError {
                code: Code::InvalidInput,
                reason: "not an isolated zero",
            });
        };
        let s = self.symbol(variable)?;
        let mut map = BTreeMap::new();
        map.insert(ISOLATED_VARIABLE.to_string(), s);
        self.substitute(expr, &map)
    }

    // ---- sums ----

    /// A sum.
    pub fn add(&mut self, args: &[ExprId]) -> Res<ExprId> {
        self.ctx.allocate(args.len() as u64)?;
        let mut flat = Vec::new();
        for a in args {
            match self.node(*a) {
                Node::Add(inner) => flat.extend_from_slice(inner),
                _ => flat.push(*a),
            }
        }
        let mut constant = rational(&mut self.ctx, BigInt::ZERO, BigInt::ONE)?;
        let mut coefficients: InsertionMap<ExprId, Rational> = InsertionMap::new();
        for t in flat {
            self.ctx.tick(1)?;
            if let Some(v) = self.number_of(t) {
                constant = r_add(&mut self.ctx, &constant, &v)?;
                continue;
            }
            let (coefficient, rest) = self.split_coefficient(t)?;
            let merged = match coefficients.get(&rest) {
                Some(prior) => {
                    let prior = prior.clone();
                    r_add(&mut self.ctx, &prior, &coefficient)?
                }
                None => coefficient,
            };
            coefficients.insert(rest, merged);
        }
        let mut terms = Vec::new();
        for (rest, coefficient) in coefficients.into_entries() {
            if coefficient.num.is_zero() && self.is_total(rest) {
                continue;
            }
            terms.push(if is_one(&coefficient) {
                rest
            } else {
                self.scaled(coefficient, rest)?
            });
        }
        if terms.is_empty() {
            return self.number(constant);
        }
        if constant.num.is_zero() && terms.len() == 1 {
            return Ok(terms[0]);
        }
        self.sort(&mut terms);
        if !constant.num.is_zero() {
            let c = self.number(constant)?;
            terms.insert(0, c);
        }
        let key = format!("+:{}", join_ids(&terms));
        let text = format!("+|{}", self.join_digests(&terms));
        let total = terms.iter().all(|t| self.is_total(*t));
        self.make(key, Node::Add(terms.clone()), &text, &terms, total)
    }

    /// a + b.
    pub fn add2(&mut self, a: ExprId, b: ExprId) -> Res<ExprId> {
        self.add(&[a, b])
    }

    /// −a.
    pub fn neg(&mut self, a: ExprId) -> Res<ExprId> {
        let m = self.integer(-1)?;
        self.mul(&[m, a])
    }

    /// a − b.
    pub fn sub(&mut self, a: ExprId, b: ExprId) -> Res<ExprId> {
        let nb = self.neg(b)?;
        self.add(&[a, nb])
    }

    /// The numeric coefficient and the remaining (already canonical) product.
    pub(crate) fn split_coefficient(&mut self, t: ExprId) -> Res<(Rational, ExprId)> {
        if let Node::Mul(args) = self.node(t)
            && let Some(c) = self.number_value(args[0])
        {
            let c = c.clone();
            let rest = args[1..].to_vec();
            let rest = if rest.len() == 1 { rest[0] } else { self.product(&rest)? };
            return Ok((c, rest));
        }
        let one = rational(&mut self.ctx, BigInt::ONE, BigInt::ONE)?;
        Ok((one, t))
    }

    /// c·t for a canonical non-numeric product or factor t.
    fn scaled(&mut self, c: Rational, t: ExprId) -> Res<ExprId> {
        let mut args = vec![self.number(c)?];
        match self.node(t) {
            Node::Mul(inner) => args.extend_from_slice(inner),
            _ => args.push(t),
        }
        self.product(&args)
    }

    /// Interns an already canonical argument list (numeric coefficient first, rest in canonical order).
    fn product(&mut self, args: &[ExprId]) -> Res<ExprId> {
        let zero = matches!(self.number_value(args[0]), Some(c) if c.num.is_zero());
        let total = args.iter().all(|a| self.is_total(*a)) && !zero;
        let key = format!("*:{}", join_ids(args));
        let text = format!("*|{}", self.join_digests(args));
        self.make(key, Node::Mul(args.to_vec()), &text, args, total)
    }

    fn join_digests(&self, ids: &[ExprId]) -> String {
        ids.iter().map(|t| self.digest(*t)).collect::<Vec<_>>().join("|")
    }

    // ---- products ----

    /// A product.
    pub fn mul(&mut self, args: &[ExprId]) -> Res<ExprId> {
        self.ctx.allocate(args.len() as u64)?;
        let mut flat = Vec::new();
        for a in args {
            match self.node(*a) {
                Node::Mul(inner) => flat.extend_from_slice(inner),
                _ => flat.push(*a),
            }
        }
        // exp(a)·exp(b) = exp(a + b): same value, and exp is defined wherever its argument is.
        let is_exp = |s: &ExpressionStore, f: ExprId| matches!(s.node(f), Node::Apply { func: Func::Exp, .. });
        let exps: Vec<ExprId> = flat.iter().copied().filter(|f| is_exp(self, *f)).collect();
        if exps.len() >= 2 {
            let inner: Vec<ExprId> = exps.iter().map(|f| apply_arg(self.node(*f))).collect();
            let sum = self.add(&inner)?;
            let combined = self.exp(sum)?;
            let mut next: Vec<ExprId> = flat.iter().copied().filter(|f| !is_exp(self, *f)).collect();
            match self.node(combined) {
                Node::Mul(c) => next.extend_from_slice(c),
                _ => next.push(combined),
            }
            flat = next;
        }
        let mut coefficient = rational(&mut self.ctx, BigInt::ONE, BigInt::ONE)?;
        let mut i_power = BigInt::ZERO;
        let mut groups: InsertionMap<ExprId, (BigInt, BigInt)> = InsertionMap::new();
        for f in flat {
            self.ctx.tick(1)?;
            if let Some(v) = self.number_of(f) {
                coefficient = r_multiply(&mut self.ctx, &coefficient, &v)?;
                continue;
            }
            let (base, exponent) = self.integer_power(f);
            if matches!(self.node(base), Node::Constant(Constant::I)) {
                i_power = &i_power + &exponent;
                continue;
            }
            let mut g = groups.get(&base).cloned().unwrap_or((BigInt::ZERO, BigInt::ZERO));
            if exponent.is_positive() {
                g.0 = &g.0 + &exponent;
            } else {
                g.1 = &g.1 + &exponent;
            }
            groups.insert(base, g);
        }
        let mut factors = Vec::new();
        let four = BigInt::from(4);
        let residue = ((&i_power % &four) + &four) % &four;
        if residue >= BigInt::from(2) {
            let m = rational(&mut self.ctx, BigInt::from(-1), BigInt::ONE)?;
            coefficient = r_multiply(&mut self.ctx, &coefficient, &m)?;
        }
        if (&residue % &BigInt::from(2)).is_one() {
            factors.push(self.imaginary_unit()?);
        }
        for (base, (positive, negative)) in groups.into_entries() {
            // A base that is never zero has the same domain at every integer exponent: merge across signs.
            let merged = if self.known_nonzero(base) {
                vec![&positive + &negative]
            } else {
                vec![positive, negative]
            };
            for e in merged {
                if e.is_zero() {
                    continue;
                }
                let f = if e.is_one() {
                    base
                } else {
                    let ei = self.integer(e)?;
                    self.pow(base, ei)?
                };
                match self.number_of(f) {
                    Some(v) => coefficient = r_multiply(&mut self.ctx, &coefficient, &v)?,
                    None => factors.push(f),
                }
            }
        }
        if coefficient.num.is_zero() && factors.iter().all(|f| self.is_total(*f)) {
            return self.number(coefficient);
        }
        if factors.is_empty() {
            return self.number(coefficient);
        }
        let unit = is_one(&coefficient);
        if unit && factors.len() == 1 {
            return Ok(factors[0]);
        }
        self.sort(&mut factors);
        if unit {
            self.product(&factors)
        } else {
            let mut args = vec![self.number(coefficient)?];
            args.extend(factors);
            self.product(&args)
        }
    }

    /// a·b.
    pub fn mul2(&mut self, a: ExprId, b: ExprId) -> Res<ExprId> {
        self.mul(&[a, b])
    }

    /// a/b.
    pub fn div(&mut self, a: ExprId, b: ExprId) -> Res<ExprId> {
        let m = self.integer(-1)?;
        let inv = self.pow(b, m)?;
        self.mul(&[a, inv])
    }

    /// f = base^exponent with an integer exponent (1 when f is not an integer power).
    fn integer_power(&self, f: ExprId) -> (ExprId, BigInt) {
        if let Node::Pow { base, exponent } = self.node(f)
            && let Some(e) = self.number_value(*exponent)
            && e.den.is_one()
            && !e.num.is_zero()
        {
            return (*base, e.num.clone());
        }
        (f, BigInt::ONE)
    }

    // ---- powers ----

    /// base^exponent.
    pub fn pow(&mut self, base: ExprId, exponent: ExprId) -> Res<ExprId> {
        self.ctx.tick(1)?;
        let b = self.node(base).clone();
        let e = self.number_of(exponent);
        let integer_exponent = e.as_ref().filter(|e| e.den.is_one()).map(|e| e.num.clone());
        if matches!(&integer_exponent, Some(n) if n.is_one()) {
            return Ok(base);
        }
        // exp(u)^w = exp(w·u) when w is an integer, or when u is a real number (Log(exp u) = u).
        if let Node::Apply { func: Func::Exp, arg } = b
            && (integer_exponent.is_some() || self.number_value(arg).is_some())
        {
            let m = self.mul(&[exponent, arg])?;
            return self.exp(m);
        }
        if let Some(n) = &integer_exponent {
            if let Node::Number(v) = &b
                && (!v.num.is_zero() || n.is_positive())
            {
                let p = self.rational_power(v, n)?;
                return self.number(p);
            }
            if let Node::Constant(Constant::I) = b {
                let four = BigInt::from(4);
                let r = ((n % &four) + &four) % &four;
                return if r.is_zero() {
                    self.integer(1)
                } else if r.is_one() {
                    Ok(base)
                } else if r == BigInt::from(2) {
                    self.integer(-1)
                } else {
                    self.neg(base)
                };
            }
            // (c·A)ⁿ = cⁿ·Aⁿ for a nonzero number c and integer n: same value, and the same domain.
            if let Node::Mul(args) = &b
                && let Some(c) = self.number_of(args[0])
                && !c.num.is_zero()
                && args.len() > 1
            {
                let rest = if args.len() == 2 {
                    args[1]
                } else {
                    self.product(&args[1..])?
                };
                let p = self.rational_power(&c, n)?;
                let pn = self.number(p)?;
                let pr = self.pow(rest, exponent)?;
                return self.mul(&[pn, pr]);
            }
            // (A·B…)ⁿ = Aⁿ·Bⁿ… for never-zero constant factors (π, i, exp(·), …): same value, defined everywhere.
            if let Node::Mul(args) = &b {
                let mut all = true;
                for a in args {
                    if !(self.known_nonzero(*a) && self.free_symbols(&[*a])?.is_empty()) {
                        all = false;
                        break;
                    }
                }
                if all {
                    let mut powered = Vec::new();
                    for a in args {
                        powered.push(self.pow(*a, exponent)?);
                    }
                    return self.mul(&powered);
                }
            }
            // (xᵃ)ⁿ = x^(a·n) for integers a, n when a > 0, or a < 0 < n, or x is never zero.
            if let Node::Pow {
                base: inner,
                exponent: ie,
            } = b
                && let Some(a) = self.number_of(ie)
                && a.den.is_one()
                && !a.num.is_zero()
                && (a.num.is_positive() || n.is_positive() || self.known_nonzero(inner))
            {
                let product = &a.num * n;
                let ei = self.integer(product)?;
                return self.pow(inner, ei);
            }
        }
        // (c·A)^r = c^r·A^r for a positive number c and rational r: same value and domain.
        if let Some(ev) = &e
            && ev.den > BigInt::ONE
            && let Node::Mul(args) = &b
            && let Some(c) = self.number_value(args[0])
            && c.num.is_positive()
            && args.len() > 1
        {
            let rest = if args.len() == 2 {
                args[1]
            } else {
                self.product(&args[1..])?
            };
            let first = self.pow(args[0], exponent)?;
            let second = self.pow(rest, exponent)?;
            return self.mul(&[first, second]);
        }
        // (A^p)^r = A^(p·r) for a positive constant A, real p and rational r: same value, defined everywhere.
        if let Some(ev) = &e
            && let Node::Pow {
                base: inner,
                exponent: ie,
            } = b
            && self.is_positive_constant(inner)
            && let Some(p) = self.number_of(ie)
        {
            let product = r_multiply(&mut self.ctx, &p, ev)?;
            let pn = self.number(product)?;
            return self.pow(inner, pn);
        }
        // q^(m/k) for a positive rational q that is a perfect k-th power: exact.
        if let Node::Number(v) = &b
            && v.num.is_positive()
            && let Some(ev) = &e
            && ev.den > BigInt::ONE
            && ev.den <= BigInt::from(MAX_SAFE_INTEGER)
        {
            let k = ev.den.to_i64().unwrap_or(0) as u64;
            let rn = iroot(&mut self.ctx, &v.num, k)?;
            let rd = iroot(&mut self.ctx, &v.den, k)?;
            if ipow(&mut self.ctx, &rn, k)? == v.num && ipow(&mut self.ctx, &rd, k)? == v.den {
                let q = rational(&mut self.ctx, rn, rd)?;
                let qn = self.number(q)?;
                let m = rational(&mut self.ctx, ev.num.clone(), BigInt::ONE)?;
                let mn = self.number(m)?;
                return self.pow(qn, mn);
            }
        }
        let positive_base =
            matches!(&b, Node::Number(v) if v.num.is_positive()) || matches!(b, Node::Constant(Constant::Pi));
        let total = (matches!(&integer_exponent, Some(n) if n.is_positive()) && self.is_total(base))
            || (positive_base && self.is_total(exponent));
        let key = format!("^:{base},{exponent}");
        let text = format!("^|{}|{}", self.digest(base), self.digest(exponent));
        self.make(key, Node::Pow { base, exponent }, &text, &[base, exponent], total)
    }

    fn rational_power(&mut self, r: &Rational, n: &BigInt) -> Res<Rational> {
        let magnitude = n.abs();
        if r.den.is_one() && (r.num.is_one() || r.num.is_zero()) {
            return Ok(r.clone());
        }
        if r.den.is_one() && r.num == BigInt::from(-1) {
            return if magnitude.is_even() {
                r_from_integer(&mut self.ctx, &BigInt::ONE)
            } else {
                Ok(r.clone())
            };
        }
        // |r| ≥ 2 here, so the result needs more than `magnitude` bits.
        let k = safe_count(&mut self.ctx, &magnitude)?;
        let num = ipow(&mut self.ctx, &r.num, k)?;
        let den = ipow(&mut self.ctx, &r.den, k)?;
        if n.is_negative() {
            rational(&mut self.ctx, den, num)
        } else {
            rational(&mut self.ctx, num, den)
        }
    }

    /// √a.
    pub fn sqrt(&mut self, a: ExprId) -> Res<ExprId> {
        let h = self.fraction(1, 2)?;
        self.pow(a, h)
    }

    /// The `index`-th root of a.
    pub fn root(&mut self, a: ExprId, index: &BigInt) -> Res<ExprId> {
        demand(
            *index >= BigInt::from(2),
            Code::InvalidInput,
            "root index must be an integer ≥ 2",
        )?;
        let r = rational(&mut self.ctx, BigInt::ONE, index.clone())?;
        let rn = self.number(r)?;
        self.pow(a, rn)
    }

    // ---- queries ----

    /// Distinct nodes reachable from `roots`, children before parents (explicit stack).
    pub fn postorder(&mut self, roots: &[ExprId]) -> Res<Vec<ExprId>> {
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        let mut stack: Vec<(ExprId, usize)> = Vec::new();
        for &r in roots {
            if !seen.insert(r) {
                continue;
            }
            stack.push((r, 0));
            while let Some(&(id, next)) = stack.last() {
                self.ctx.tick(1)?;
                let kids = children_of(self.node(id));
                if next < kids.len() {
                    let top = stack.len() - 1;
                    stack[top].1 += 1;
                    let c = kids[next];
                    if seen.insert(c) {
                        stack.push((c, 0));
                    }
                } else {
                    out.push(id);
                    stack.pop();
                }
            }
        }
        Ok(out)
    }

    /// The free symbols of `roots`, sorted.
    pub fn free_symbols(&mut self, roots: &[ExprId]) -> Res<Vec<String>> {
        let mut names = Vec::new();
        for id in self.postorder(roots)? {
            if let Node::Symbol(name) = self.node(id) {
                names.push(name.clone());
            }
        }
        names.sort_by(|a, b| js_compare(a, b));
        Ok(names)
    }

    /// Rebuilds through the canonical builders, so a node maps to a node with the same canonical form; `leaf` maps
    /// every leaf.
    pub fn rebuild(
        &mut self,
        id: ExprId,
        leaf: &mut dyn FnMut(&mut ExpressionStore, ExprId, &Node) -> Res<ExprId>,
    ) -> Res<ExprId> {
        self.rebuild_with(id, &BTreeMap::new(), leaf)
    }

    /// `id` with the given nodes replaced.
    pub fn replace(&mut self, id: ExprId, by: &BTreeMap<ExprId, ExprId>) -> Res<ExprId> {
        self.rebuild_with(id, by, &mut |_, n, _| Ok(n))
    }

    fn rebuild_with(
        &mut self,
        id: ExprId,
        by: &BTreeMap<ExprId, ExprId>,
        leaf: &mut dyn FnMut(&mut ExpressionStore, ExprId, &Node) -> Res<ExprId>,
    ) -> Res<ExprId> {
        let mut mapped: BTreeMap<ExprId, ExprId> = BTreeMap::new();
        for n in self.postorder(&[id])? {
            if let Some(&to) = by.get(&n) {
                mapped.insert(n, to);
                continue;
            }
            let node = self.node(n).clone();
            let m = |c: &ExprId| mapped[c];
            let out = match &node {
                Node::Add(args) => {
                    let args: Vec<ExprId> = args.iter().map(m).collect();
                    self.add(&args)?
                }
                Node::Mul(args) => {
                    let args: Vec<ExprId> = args.iter().map(m).collect();
                    self.mul(&args)?
                }
                Node::Pow { base, exponent } => {
                    let (b, e) = (m(base), m(exponent));
                    self.pow(b, e)?
                }
                Node::Apply { func, arg } => {
                    let a = m(arg);
                    self.apply(*func, a)?
                }
                _ => leaf(self, n, &node)?,
            };
            mapped.insert(n, out);
        }
        Ok(mapped[&id])
    }

    /// Replaces symbols.
    pub fn substitute(&mut self, id: ExprId, replacements: &BTreeMap<String, ExprId>) -> Res<ExprId> {
        self.rebuild(id, &mut |_, n, node| {
            Ok(match node {
                Node::Symbol(name) => replacements.get(name).copied().unwrap_or(n),
                _ => n,
            })
        })
    }
}

fn apply_arg(node: &Node) -> ExprId {
    match node {
        Node::Apply { arg, .. } => *arg,
        _ => unreachable!("an application"),
    }
}

/// Joins ids with commas (TypeScript's `ids.join(',')`).
pub fn join_ids(ids: &[ExprId]) -> String {
    ids.iter().map(|i| i.0.to_string()).collect::<Vec<_>>().join(",")
}

/// JavaScript's default string order: by UTF-16 code units.
pub fn js_compare(a: &str, b: &str) -> Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}

#[cfg(test)]
mod tests;
