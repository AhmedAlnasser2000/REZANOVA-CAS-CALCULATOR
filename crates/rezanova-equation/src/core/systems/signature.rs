// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2e step 3 (spec §8.6 step 3; decisions 72, 73, 84, 85): a strong Gröbner basis of the module
//! M = {(u, v) ∈ Rᵐ × R : u·g = v} modulo a word prime, by Gao–Volny–Wang (IACR ePrint 2010/641, Figure 3.1) in their
//! g2 order: x^α·Eᵢ is compared by x^α·lm(gᵢ) in grevlex, then by i (Schreyer's order).
//!
//! An element keeps its signature lm(u), its v and lc(u) (`lcu`), with v monic. Its ratio lc(v)/lc(u) = 1/lcu then
//! decides the two cases where signatures coincide:
//! - a J-pair whose two multiples have the same signature exists only when their ratios differ (the u's leading terms
//!   do not cancel);
//! - a principal syzygy v_k·u_j − v_j·u_k whose two leading terms coincide is kept only when they do not cancel.
//!
//! Candidates (the inputs (Eᵢ, gᵢ) and the J-pairs) are taken in increasing signature, one per signature, and skipped
//! when covered (Theorem 2.3(c): some element or syzygy whose signature divides with a smaller multiple of its lm(v)).
//! Otherwise they are reduced regularly: by multiples of smaller signature, and at the top also by a multiple of
//! equal signature whose ratio differs. A result of zero records a syzygy.
//!
//! The run's trace (each candidate reduced, and what it became) is the recipe that `cover.rs` follows over ℚ, where
//! the certificate is decided. Nothing here is trusted: a wrong basis modulo p only makes that check fail.

use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;

use crate::core::algebra::modular::inv_mod;
use crate::core::execution::{Ctx, Res};
use crate::core::systems::groebner::Term;
use crate::core::systems::monomial::{Key, Mono, MonoMap, Packing};

/// A signature t·Eᵢ, with its g2 key t·lm(gᵢ).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Sig {
    /// The multiplier.
    pub t: Mono,
    /// The input's position.
    pub i: u32,
    /// t·lm(gᵢ).
    pub key: Mono,
}

impl Sig {
    /// Eᵢ, for an input with leading monomial `lm`.
    pub fn unit(i: u32, lm: Mono) -> Sig {
        Sig {
            t: Mono::ONE,
            i,
            key: lm,
        }
    }

    /// The g2 order, over the packing's term order.
    pub fn order(&self, k: &Packing, other: &Sig) -> Ordering {
        k.cmp(self.key, other.key).then(self.i.cmp(&other.i))
    }

    /// m·self, or `None` when an exponent overflows.
    pub fn times(&self, k: &Packing, m: Mono) -> Option<Sig> {
        Some(Sig {
            t: k.mul(self.t, m)?,
            i: self.i,
            key: k.mul(self.key, m)?,
        })
    }

    /// Whether self divides `other` (same input, multiplier dividing).
    pub fn divides(&self, k: &Packing, other: &Sig) -> bool {
        self.i == other.i && k.divides(self.t, other.t)
    }
}

/// Where a candidate comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Source {
    /// The input (Eᵢ, gᵢ).
    Input(u32),
    /// t times element `of`.
    Multiple {
        /// The element's position in creation order.
        of: u32,
        /// The multiplier.
        t: Mono,
    },
}

/// What a reduced candidate became.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// A new element.
    Element,
    /// A syzygy (its v reduced to zero).
    Syzygy,
}

/// One step of the recipe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    /// The candidate.
    pub source: Source,
    /// What it became.
    pub outcome: Outcome,
}

/// The leading data of a run: elements' signatures and lm(v)'s, and syzygies' signatures, grouped by input for the
/// cover test. Only the minimal syzygy signatures are kept: a multiple of a known one covers nothing more.
#[derive(Clone, Debug)]
pub struct Leads {
    /// The packing.
    pub k: Packing,
    /// Elements' signatures, in creation order.
    pub sigs: Vec<Sig>,
    /// Elements' lm(v).
    pub lms: Vec<Mono>,
    /// The minimal syzygy signatures' multipliers, by input.
    pub syz: Vec<Vec<Mono>>,
    by_input: Vec<Vec<usize>>,
}

/// An exponent overflowed its field of the packing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Overflow;

/// A candidate: its signature, the leading monomial of its v before reduction, and its source, with the order's
/// keys of the signature and of lm(v) (so that the queue orders candidates without the packing).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cand {
    /// Signature.
    pub sig: Sig,
    /// lm(v).
    pub lmv: Mono,
    /// Source.
    pub source: Source,
    /// The key of the signature's g2 monomial.
    pub skey: Key,
    /// The key of lm(v).
    pub lkey: Key,
}

impl Cand {
    /// A candidate, with its keys under `k`'s order.
    pub fn new(k: &Packing, sig: Sig, lmv: Mono, source: Source) -> Cand {
        Cand {
            sig,
            lmv,
            source,
            skey: k.key(sig.key),
            lkey: k.key(lmv),
        }
    }
}

impl Ord for Cand {
    fn cmp(&self, other: &Self) -> Ordering {
        self.skey
            .cmp(&other.skey)
            .then(self.sig.i.cmp(&other.sig.i))
            .then(self.lkey.cmp(&other.lkey))
            .then(self.source.cmp(&other.source))
    }
}

impl PartialOrd for Cand {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Leads {
    /// Empty leading data for `m` inputs.
    pub fn new(k: Packing, m: usize) -> Leads {
        Leads {
            k,
            sigs: Vec::new(),
            lms: Vec::new(),
            syz: vec![Vec::new(); m],
            by_input: vec![Vec::new(); m],
        }
    }

    /// Records an element.
    pub fn add_element(&mut self, sig: Sig, lm: Mono) {
        self.by_input[sig.i as usize].push(self.sigs.len());
        self.sigs.push(sig);
        self.lms.push(lm);
    }

    /// Records a syzygy's signature, unless a known one divides it; known ones it divides are dropped. The count of
    /// comparisons is returned for the work meter.
    pub fn add_syzygy(&mut self, sig: Sig) -> u64 {
        let k = self.k;
        let list = &mut self.syz[sig.i as usize];
        let work = list.len() as u64 + 1;
        if list.iter().any(|&z| k.divides(z, sig.t)) {
            return work;
        }
        list.retain(|&z| !k.divides(sig.t, z));
        list.push(sig.t);
        work
    }

    /// The number of minimal syzygy signatures.
    pub fn syzygies(&self) -> usize {
        self.syz.iter().map(Vec::len).sum()
    }

    /// Theorem 2.3(c): a syzygy's signature divides `sig`, or an element's signature divides it with quotient t and
    /// t·lm(v) below `lmv`. The count of comparisons is returned for the work meter.
    pub fn covered(&self, sig: &Sig, lmv: Mono) -> (bool, u64) {
        let i = sig.i as usize;
        let mut work = 0u64;
        for &z in &self.syz[i] {
            work += 1;
            if self.k.divides(z, sig.t) {
                return (true, work);
            }
        }
        for &j in &self.by_input[i] {
            work += 1;
            let s = &self.sigs[j];
            if !self.k.divides(s.t, sig.t) {
                continue;
            }
            let t = self.k.quotient(sig.t, s.t);
            if self
                .k
                .mul(t, self.lms[j])
                .is_some_and(|m| self.k.cmp(m, lmv) == Ordering::Less)
            {
                return (true, work);
            }
        }
        (false, work)
    }

    /// The J-pair of elements j and k (`same`: their ratios are equal), or `None` when there is none. `Err(Overflow)` when an
    /// exponent overflows.
    pub fn jpair(&self, j: usize, k: usize, same: bool) -> Result<Option<Cand>, Overflow> {
        let p = &self.k;
        let t = p.lcm(self.lms[j], self.lms[k]);
        let (tj, tk) = (p.quotient(t, self.lms[j]), p.quotient(t, self.lms[k]));
        let sj = self.sigs[j].times(p, tj).ok_or(Overflow)?;
        let sk = self.sigs[k].times(p, tk).ok_or(Overflow)?;
        let (sig, of, m) = match sj.order(p, &sk) {
            Ordering::Greater => (sj, j, tj),
            Ordering::Less => (sk, k, tk),
            Ordering::Equal if same => return Ok(None),
            Ordering::Equal => {
                let (of, m) = if j < k { (j, tj) } else { (k, tk) };
                (sj, of, m)
            }
        };
        Ok(Some(Cand::new(p, sig, t, Source::Multiple { of: of as u32, t: m })))
    }

    /// The signature of the principal syzygy v_k·u_j − v_j·u_k, when it is known from leading data. `Err(Overflow)` when an
    /// exponent overflows.
    pub fn principal(&self, j: usize, k: usize, same: bool) -> Result<Option<Sig>, Overflow> {
        let a = self.sigs[j].times(&self.k, self.lms[k]).ok_or(Overflow)?;
        let b = self.sigs[k].times(&self.k, self.lms[j]).ok_or(Overflow)?;
        Ok(match a.order(&self.k, &b) {
            Ordering::Greater => Some(a),
            Ordering::Less => Some(b),
            Ordering::Equal if same => None,
            Ordering::Equal => Some(a),
        })
    }

    /// Whether every Eᵢ is a multiple of a recorded signature (Theorem 2.3's hypothesis).
    pub fn spans_inputs(&self) -> bool {
        (0..self.by_input.len())
            .all(|i| self.by_input[i].iter().any(|&j| self.sigs[j].t == Mono::ONE) || self.syz[i].contains(&Mono::ONE))
    }
}

/// A sparse polynomial modulo p, terms in decreasing grevlex order, coefficients in [1, p).
pub type ModPoly = Vec<(Mono, u64)>;

/// An element of the basis modulo p.
#[derive(Clone, Debug)]
pub struct ModElement {
    /// Signature.
    pub sig: Sig,
    /// v, monic.
    pub v: ModPoly,
    /// lc(u).
    pub lcu: u64,
}

/// A finished run modulo p.
#[derive(Clone, Debug)]
pub struct ModRun {
    /// The prime.
    pub p: u64,
    /// The elements, in creation order.
    pub elements: Vec<ModElement>,
    /// Their leading data and the syzygies.
    pub leads: Leads,
    /// The recipe.
    pub steps: Vec<Step>,
}

/// Overflow or work: the run gives up.
enum Stop {
    Overflow,
}

/// The signature basis of `inputs` (nonzero, terms decreasing) modulo p, or `None` when an exponent overflows its
/// field.
pub fn signature_basis(ctx: &mut Ctx, k: Packing, inputs: &[ModPoly], p: u64) -> Res<Option<ModRun>> {
    match run(ctx, k, inputs, p)? {
        Ok(r) => Ok(Some(r)),
        Err(Stop::Overflow) => Ok(None),
    }
}

fn run(ctx: &mut Ctx, k: Packing, inputs: &[ModPoly], p: u64) -> Res<Result<ModRun, Stop>> {
    let mut leads = Leads::new(k, inputs.len());
    let mut elements: Vec<ModElement> = Vec::new();
    let mut steps = Vec::new();
    let mut queue: BinaryHeap<Reverse<Cand>> = BinaryHeap::new();
    for (i, g) in inputs.iter().enumerate() {
        queue.push(Reverse(Cand::new(
            &k,
            Sig::unit(i as u32, g[0].0),
            g[0].0,
            Source::Input(i as u32),
        )));
    }
    while let Some(Reverse(c)) = queue.pop() {
        ctx.tick(1)?;
        while queue.peek().is_some_and(|Reverse(d)| d.sig == c.sig) {
            queue.pop();
        }
        let (covered, work) = leads.covered(&c.sig, c.lmv);
        ctx.tick(work)?;
        if covered {
            continue;
        }
        let (v, lcu) = match c.source {
            Source::Input(i) => {
                let g = &inputs[i as usize];
                let inv = inv_mod(g[0].1, p)?;
                (scale(g, inv, p), inv)
            }
            Source::Multiple { of, t } => {
                let e = &elements[of as usize];
                let mut v = Vec::with_capacity(e.v.len());
                for &(m, a) in &e.v {
                    let Some(tm) = k.mul(t, m) else {
                        return Ok(Err(Stop::Overflow));
                    };
                    v.push((tm, a));
                }
                (v, e.lcu)
            }
        };
        ctx.tick(v.len() as u64)?;
        let (v, lcu) = match reduce(ctx, &k, p, &elements, &c.sig, v, lcu)? {
            Ok(x) => x,
            Err(s) => return Ok(Err(s)),
        };
        if v.is_empty() {
            let work = leads.add_syzygy(c.sig);
            ctx.tick(work)?;
            steps.push(Step {
                source: c.source,
                outcome: Outcome::Syzygy,
            });
            continue;
        }
        let inv = inv_mod(v[0].1, p)?;
        let element = ModElement {
            sig: c.sig,
            v: scale(&v, inv, p),
            lcu: lcu * inv % p,
        };
        let idx = elements.len();
        leads.add_element(element.sig, element.v[0].0);
        elements.push(element);
        steps.push(Step {
            source: c.source,
            outcome: Outcome::Element,
        });
        for j in 0..idx {
            ctx.tick(1)?;
            let same = elements[j].lcu == elements[idx].lcu;
            match leads.principal(j, idx, same) {
                Ok(Some(s)) => ctx.tick(leads.add_syzygy(s))?,
                Ok(None) => {}
                Err(Overflow) => return Ok(Err(Stop::Overflow)),
            }
        }
        for j in 0..idx {
            let jp = match leads.jpair(j, idx, elements[j].lcu == elements[idx].lcu) {
                Ok(x) => x,
                Err(Overflow) => return Ok(Err(Stop::Overflow)),
            };
            if let Some(jp) = jp {
                let (covered, work) = leads.covered(&jp.sig, jp.lmv);
                ctx.tick(work)?;
                if !covered {
                    queue.push(Reverse(jp));
                }
            }
        }
    }
    Ok(Ok(ModRun {
        p,
        elements,
        leads,
        steps,
    }))
}

fn scale(v: &[(Mono, u64)], s: u64, p: u64) -> ModPoly {
    v.iter().map(|&(m, a)| (m, a * s % p)).collect()
}

/// A regular reducer of the term c·m of a candidate with signature `sig`: an element j and the multiplier t with
/// t·lm(v_j) = m and t·sig_j below `sig`; at the top, also one of equal signature whose ratio differs (lcu − c·lcu_j
/// stays nonzero). The strict ones are preferred. The flag says whether the reducer has equal signature.
#[allow(clippy::too_many_arguments)]
fn regular_reducer(
    k: &Packing,
    p: u64,
    elements: &[ModElement],
    m: Mono,
    sig: &Sig,
    top: bool,
    lcu: u64,
    c: u64,
) -> Result<Option<(usize, Mono, bool)>, Stop> {
    let mut equal = None;
    for (j, e) in elements.iter().enumerate() {
        let lm = e.v[0].0;
        if !k.divides(lm, m) {
            continue;
        }
        let t = k.quotient(m, lm);
        let s = e.sig.times(k, t).ok_or(Stop::Overflow)?;
        match s.order(k, sig) {
            Ordering::Less => return Ok(Some((j, t, false))),
            Ordering::Equal if top && equal.is_none() && lcu != c * e.lcu % p => equal = Some((j, t, true)),
            _ => {}
        }
    }
    Ok(equal)
}

/// Full regular reduction of (sig, v) with lc(u) = `lcu`; the result and its lc(u).
fn reduce(
    ctx: &mut Ctx,
    k: &Packing,
    p: u64,
    elements: &[ModElement],
    sig: &Sig,
    v: ModPoly,
    mut lcu: u64,
) -> Res<Result<(ModPoly, u64), Stop>> {
    let mut acc: MonoMap<u64> = MonoMap::default();
    let mut heap: BinaryHeap<(Key, Mono)> = BinaryHeap::with_capacity(v.len());
    for (m, c) in v {
        acc.insert(m, c);
        heap.push((k.key(m), m));
    }
    let mut out = Vec::new();
    let mut top = true;
    while let Some((_, m)) = heap.pop() {
        let c = acc.remove(&m).unwrap_or(0);
        if c == 0 {
            continue;
        }
        ctx.tick(elements.len() as u64 / 8 + 1)?;
        let found = match regular_reducer(k, p, elements, m, sig, top, lcu, c) {
            Ok(x) => x,
            Err(s) => return Ok(Err(s)),
        };
        let Some((j, t, equal)) = found else {
            out.push((m, c));
            top = false;
            continue;
        };
        let r = &elements[j];
        ctx.tick(r.v.len() as u64)?;
        for &(mr, a) in &r.v[1..] {
            let Some(mm) = k.mul(t, mr) else {
                return Ok(Err(Stop::Overflow));
            };
            let sub = c * a % p;
            let entry = acc.entry(mm).or_insert_with(|| {
                heap.push((k.key(mm), mm));
                0
            });
            *entry = (*entry + p - sub) % p;
        }
        if equal {
            lcu = (lcu + p - c * r.lcu % p) % p;
        }
    }
    Ok(Ok((out, lcu)))
}

/// An input over ℚ modulo p, or `None` when p divides a denominator or the leading coefficient (p is not permissible),
/// or an exponent does not fit the packing.
pub fn input_mod(ctx: &mut Ctx, k: &Packing, f: &[Term], p: u64) -> Res<Option<ModPoly>> {
    let mut packed = Vec::with_capacity(f.len());
    for t in f {
        let Some(m) = k.pack(&t.e) else {
            return Ok(None);
        };
        packed.push(m);
    }
    // The leading term in the packing's order, whatever order `f` is sorted in.
    let Some(lead) = (0..packed.len()).max_by(|&a, &b| k.cmp(packed[a], packed[b])) else {
        return Ok(None);
    };
    let mut out = Vec::with_capacity(f.len());
    for (idx, t) in f.iter().enumerate() {
        ctx.tick(1 + (t.c.num.bit_len() + t.c.den.bit_len()) / 64)?;
        let den = t.c.den.rem_euclid_u64(p).unwrap_or(0);
        if den == 0 {
            return Ok(None);
        }
        let num = t.c.num.rem_euclid_u64(p).unwrap_or(0) * inv_mod(den, p)? % p;
        if num == 0 {
            if idx == lead {
                return Ok(None);
            }
            continue;
        }
        out.push((packed[idx], num));
    }
    out.sort_by(|a, b| k.cmp(b.0, a.0));
    Ok((!out.is_empty()).then_some(out))
}

/// Full reduction of `v` by `basis` (monic, any order), with no signatures; `None` when an exponent overflows.
pub fn normal_form(ctx: &mut Ctx, k: &Packing, p: u64, basis: &[ModPoly], v: &[(Mono, u64)]) -> Res<Option<ModPoly>> {
    let mut acc: MonoMap<u64> = MonoMap::default();
    let mut heap: BinaryHeap<(Key, Mono)> = BinaryHeap::with_capacity(v.len());
    for &(m, c) in v {
        let e = acc.entry(m).or_insert_with(|| {
            heap.push((k.key(m), m));
            0
        });
        *e = (*e + c) % p;
    }
    let mut out = Vec::new();
    while let Some((_, m)) = heap.pop() {
        let c = acc.remove(&m).unwrap_or(0);
        if c == 0 {
            continue;
        }
        ctx.tick(basis.len() as u64 / 8 + 1)?;
        let Some(r) = basis.iter().find(|r| k.divides(r[0].0, m)) else {
            out.push((m, c));
            continue;
        };
        let t = k.quotient(m, r[0].0);
        ctx.tick(r.len() as u64)?;
        for &(mr, a) in &r[1..] {
            let Some(mm) = k.mul(t, mr) else {
                return Ok(None);
            };
            let sub = c * a % p;
            let e = acc.entry(mm).or_insert_with(|| {
                heap.push((k.key(mm), mm));
                0
            });
            *e = (*e + p - sub) % p;
        }
    }
    Ok(Some(out))
}

/// The reduced Gröbner basis of the run's v's (monic, by decreasing leading monomial); `None` when an exponent
/// overflows.
pub fn reduced_basis(ctx: &mut Ctx, k: &Packing, run: &ModRun) -> Res<Option<Vec<ModPoly>>> {
    let mut order: Vec<usize> = (0..run.elements.len()).collect();
    order.sort_by(|&a, &b| k.cmp(run.elements[a].v[0].0, run.elements[b].v[0].0).then(a.cmp(&b)));
    let mut minimal: Vec<&ModPoly> = Vec::new();
    for &i in &order {
        let lm = run.elements[i].v[0].0;
        ctx.tick(minimal.len() as u64 + 1)?;
        if !minimal.iter().any(|g| k.divides(g[0].0, lm)) {
            minimal.push(&run.elements[i].v);
        }
    }
    let mut reduced = Vec::with_capacity(minimal.len());
    for (i, g) in minimal.iter().enumerate() {
        let others: Vec<ModPoly> = minimal
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .map(|(_, h)| (*h).clone())
            .collect();
        let Some(tail) = normal_form(ctx, k, run.p, &others, &g[1..])? else {
            return Ok(None);
        };
        let mut r = vec![g[0]];
        r.extend(tail);
        reduced.push(r);
    }
    reduced.sort_by(|a, b| k.cmp(b[0].0, a[0].0));
    Ok(Some(reduced))
}

/// The finite normal set of a monomial ideal (by its generators), in the order of `zero_dim::quotient`, or `None` when
/// some variable has no pure power among them. The unit ideal's is empty.
pub fn normal_set(ctx: &mut Ctx, k: &Packing, lms: &[Mono]) -> Res<Option<Vec<Mono>>> {
    if lms.contains(&Mono::ONE) {
        return Ok(Some(Vec::new()));
    }
    for v in 0..k.n {
        if !lms.iter().any(|&m| m.d > 0 && u64::from(m.d) == k.exponent(m, v)) {
            return Ok(None);
        }
    }
    let mut basis = Vec::new();
    let mut seen: MonoMap<()> = MonoMap::default();
    let mut stack = vec![Mono::ONE];
    while let Some(e) = stack.pop() {
        ctx.tick(1)?;
        if seen.contains_key(&e) || lms.iter().any(|&l| k.divides(l, e)) {
            continue;
        }
        seen.insert(e, ());
        for v in 0..k.n {
            // A standard monomial's exponents are below the pure powers, so the product fits.
            stack.push(k.mul(e, k.variable(v)).expect("below a pure power"));
        }
        basis.push(e);
    }
    Ok(Some(basis))
}

/// Sparse columns of the multiplication matrices modulo p: `cols[v][j]` lists (i, c) for NF(xᵥ·bⱼ).
pub type ModColumns = Vec<Vec<Vec<(usize, u64)>>>;

/// The multiplication matrices of a reduced basis over its normal set, or `None` when a normal form leaves it (or an
/// exponent overflows).
pub fn multiplication_columns(
    ctx: &mut Ctx,
    k: &Packing,
    p: u64,
    reduced: &[ModPoly],
    basis: &[Mono],
) -> Res<Option<ModColumns>> {
    let mut index: MonoMap<usize> = MonoMap::default();
    for (i, &b) in basis.iter().enumerate() {
        index.insert(b, i);
    }
    let mut out = Vec::with_capacity(k.n);
    for v in 0..k.n {
        let x = k.variable(v);
        let mut cols = Vec::with_capacity(basis.len());
        for &b in basis {
            ctx.tick(1)?;
            let m = k.mul(b, x).expect("one above a standard monomial");
            if let Some(&i) = index.get(&m) {
                cols.push(vec![(i, 1)]);
                continue;
            }
            let Some(nf) = normal_form(ctx, k, p, reduced, &[(m, 1)])? else {
                return Ok(None);
            };
            let mut col = Vec::with_capacity(nf.len());
            for (t, c) in nf {
                let Some(&i) = index.get(&t) else {
                    return Ok(None);
                };
                col.push((i, c));
            }
            cols.push(col);
        }
        out.push(cols);
    }
    Ok(Some(out))
}

#[cfg(test)]
#[path = "signature_tests.rs"]
pub(crate) mod tests;
