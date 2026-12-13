// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Intervals and periodic sets: endpoints, merging, windows, minimal periods and orbits (part of `representation/solution-set.ts`).

use super::*;

// ---- intervals ----

pub(super) fn endpoint_key(store: &mut ExpressionStore, e: &Endpoint) -> Res<String> {
    match e {
        Endpoint::Infinity(s) => Ok(if *s < 0 { "-inf".into() } else { "+inf".into() }),
        Endpoint::Value(v) => value_key(store, v),
    }
}

/// Exact order of endpoints (−∞ < every real < +∞).
pub fn compare_endpoints(store: &mut ExpressionStore, a: &Endpoint, b: &Endpoint) -> Res<Ordering> {
    match (a, b) {
        (Endpoint::Value(x), Endpoint::Value(y)) => compare_values(store, x, y),
        _ => {
            let r = |e: &Endpoint| match e {
                Endpoint::Infinity(s) => i32::from(*s) * 2,
                Endpoint::Value(_) => 0,
            };
            Ok(r(a).cmp(&r(b)))
        }
    }
}

pub(super) fn normalize_endpoint(store: &mut ExpressionStore, e: &Endpoint) -> Res<Endpoint> {
    match e {
        Endpoint::Infinity(s) => {
            if *s != 1 && *s != -1 {
                return fail("infinity sign");
            }
            Ok(e.clone())
        }
        // Closed-form endpoints (e.g. ln 2) are allowed; they are ordered by certified enclosures.
        Endpoint::Value(v) => Ok(Endpoint::Value(normalize_value(store, v, EvaluationDomain::Real)?)),
    }
}

pub(super) fn by_lower_end(store: &mut ExpressionStore, a: &Interval, b: &Interval) -> Res<Ordering> {
    let c = compare_endpoints(store, &a.lo, &b.lo)?;
    Ok(c.then(if a.lo_closed == b.lo_closed {
        Ordering::Equal
    } else if a.lo_closed {
        Ordering::Less
    } else {
        Ordering::Greater
    }))
}

/// Validate, sort and merge overlapping or touching intervals.
pub(super) fn normalize_intervals(
    store: &mut ExpressionStore,
    variables: &[String],
    intervals: &[Interval],
    domain: EvaluationDomain,
) -> Res<SolutionSet> {
    if domain != EvaluationDomain::Real {
        return fail("intervals need the real domain");
    }
    let vars = check_variables(variables)?;
    if vars.len() != 1 {
        return fail("intervals describe one variable");
    }
    let mut items = Vec::with_capacity(intervals.len());
    for i in intervals {
        let lo = normalize_endpoint(store, &i.lo)?;
        let hi = normalize_endpoint(store, &i.hi)?;
        let (lo_closed, hi_closed) = (i.lo_closed, i.hi_closed);
        if matches!(lo, Endpoint::Infinity(s) if s != -1 || lo_closed)
            || matches!(hi, Endpoint::Infinity(s) if s != 1 || hi_closed)
        {
            return fail("infinite interval ends are open and outward");
        }
        let c = compare_endpoints(store, &lo, &hi)?;
        if c == Ordering::Greater || (c == Ordering::Equal && !(lo_closed && hi_closed)) {
            return fail("empty or reversed interval");
        }
        items.push(Interval {
            lo,
            hi,
            lo_closed,
            hi_closed,
        });
    }
    js_sort_by(&mut items, |a, b| by_lower_end(store, a, b))?;
    let mut merged: Vec<Interval> = Vec::new();
    for it in items {
        store.ctx.tick(1)?;
        if let Some(last) = merged.last() {
            let c = compare_endpoints(store, &last.hi, &it.lo)?;
            if c == Ordering::Greater || (c == Ordering::Equal && (last.hi_closed || it.lo_closed)) {
                let d = compare_endpoints(store, &it.hi, &last.hi)?;
                let (hi, hi_closed) = match d {
                    Ordering::Greater => (it.hi.clone(), it.hi_closed),
                    Ordering::Less => (last.hi.clone(), last.hi_closed),
                    Ordering::Equal => (last.hi.clone(), last.hi_closed || it.hi_closed),
                };
                let lo = last.lo.clone();
                let lo_closed = last.lo_closed;
                *merged.last_mut().expect("a last interval") = Interval {
                    lo,
                    hi,
                    lo_closed,
                    hi_closed,
                };
                continue;
            }
        }
        merged.push(it);
    }
    Ok(SolutionSet::Intervals {
        variables: vars,
        intervals: merged,
    })
}

// ---- periodic sets ----

pub(super) fn is_full_line(i: &Interval) -> bool {
    i.lo.is_infinite() && i.hi.is_infinite()
}

pub(super) fn floor_of(r: &Rational) -> BigInt {
    if !r.num.is_negative() {
        &r.num / &r.den
    } else {
        -(&(&(&(-&r.num) + &r.den) - &BigInt::ONE) / &r.den)
    }
}

/// ⌊t⌋ of a real closed form, and whether t is exactly that integer.
pub fn floor_exact(store: &mut ExpressionStore, t: ExprId) -> Res<(BigInt, bool)> {
    let mut bits = START_BITS;
    loop {
        store.ctx.tick(1)?;
        let e = enclose(store, t, bits)?;
        if let Enclosed::Undefined(_) = e {
            return fail("floor of an undefined value");
        }
        if let Enclosed::Bounds(e) = e {
            let a = floor_of(&e.lo);
            let b = floor_of(&e.hi);
            if &b - &a <= BigInt::ONE {
                // At most one integer m with lo ≤ m ≤ hi: the exact sign of t − m decides.
                let m = b;
                let mr = rational(&mut store.ctx, m.clone(), BigInt::ONE)?;
                let inside = r_compare(&mut store.ctx, &e.lo, &mr)? != Ordering::Greater;
                if !inside {
                    return Ok((a, false));
                }
                let mi = store.integer(m.clone())?;
                let d = store.sub(t, mi)?;
                let sign = real_sign(store, d)?;
                return Ok(match sign {
                    0 => (m, true),
                    s if s > 0 => (m, false),
                    _ => (&m - &BigInt::ONE, false),
                });
            }
        }
        bits *= 2;
    }
}

/// v − k·P in the window: (−P/2, P/2] for points, [−P/2, P/2) for the left end of an interval.
pub(super) fn into_window(
    store: &mut ExpressionStore,
    v: ExprId,
    p: ExprId,
    interval_end: bool,
) -> Res<(ExprId, BigInt)> {
    let h = rational(&mut store.ctx, BigInt::ONE, BigInt::from(2))?;
    let half = store.number(h)?;
    let t = store.div(v, p)?;
    let k = if interval_end {
        let s = store.add(&[t, half])?;
        floor_exact(store, s)?.0
    } else {
        let s = store.sub(t, half)?;
        let (n, integer) = floor_exact(store, s)?;
        if integer { n } else { &n + &BigInt::ONE }
    };
    if k.is_zero() {
        return Ok((v, k));
    }
    let ki = store.integer(k.clone())?;
    let kp = store.mul(&[ki, p])?;
    let d = store.sub(v, kp)?;
    Ok((expand_constant(store, d)?, k))
}

pub(super) fn expr(store: &mut ExpressionStore, e: &Endpoint) -> Res<ExprId> {
    match e {
        Endpoint::Value(v) => value_expression(store, v),
        Endpoint::Infinity(_) => fail("an infinite end has no value"),
    }
}

pub(super) fn as_value(store: &mut ExpressionStore, id: ExprId, domain: EvaluationDomain) -> Res<PointValue> {
    normalize_value(store, &PointValue::Expression(id), domain)
}

pub(super) fn as_end(store: &mut ExpressionStore, id: ExprId, domain: EvaluationDomain) -> Res<Endpoint> {
    Ok(Endpoint::Value(as_value(store, id, domain)?))
}

pub(super) fn same_end(store: &mut ExpressionStore, a: &Endpoint, b: &Endpoint) -> Res<bool> {
    Ok(compare_endpoints(store, a, b)? == Ordering::Equal)
}

pub(super) fn same_component(store: &mut ExpressionStore, a: &Interval, b: &Interval) -> Res<bool> {
    Ok(a.lo_closed == b.lo_closed
        && a.hi_closed == b.hi_closed
        && same_end(store, &a.lo, &b.lo)?
        && same_end(store, &a.hi, &b.hi)?)
}

pub(super) fn joins(store: &mut ExpressionStore, a: &Interval, b: &Interval) -> Res<bool> {
    let c = compare_endpoints(store, &a.hi, &b.lo)?;
    Ok(c == Ordering::Greater || (c == Ordering::Equal && (a.hi_closed || b.lo_closed)))
}

pub(super) fn interval_union(store: &mut ExpressionStore, a: &Interval, b: &Interval) -> Res<Interval> {
    let d = compare_endpoints(store, &b.hi, &a.hi)?;
    let (hi, hi_closed) = match d {
        Ordering::Greater => (b.hi.clone(), b.hi_closed),
        Ordering::Less => (a.hi.clone(), a.hi_closed),
        Ordering::Equal => (a.hi.clone(), a.hi_closed || b.hi_closed),
    };
    Ok(Interval {
        lo: a.lo.clone(),
        lo_closed: a.lo_closed,
        hi,
        hi_closed,
    })
}

/// Components shifted by `shift` and re-windowed, sorted and merged (also across the window edge).
pub(super) fn windowed(
    store: &mut ExpressionStore,
    components: &[Interval],
    p: ExprId,
    domain: EvaluationDomain,
    shift: Option<ExprId>,
) -> Res<Vec<Interval>> {
    let mut items = Vec::with_capacity(components.len());
    for c in components {
        let lo = match shift {
            None => expr(store, &c.lo)?,
            Some(s) => {
                let x = expr(store, &c.lo)?;
                store.add(&[x, s])?
            }
        };
        let hi = match shift {
            None => expr(store, &c.hi)?,
            Some(s) => {
                let x = expr(store, &c.hi)?;
                store.add(&[x, s])?
            }
        };
        let point = c.lo_closed && c.hi_closed && compare_endpoints(store, &c.lo, &c.hi)? == Ordering::Equal;
        let (w, k) = into_window(store, lo, p, !point)?;
        let hi_shifted = if k.is_zero() {
            hi
        } else {
            let ki = store.integer(k)?;
            let kp = store.mul(&[ki, p])?;
            store.sub(hi, kp)?
        };
        let lo_v = as_end(store, w, domain)?;
        let hi_v = as_end(store, hi_shifted, domain)?;
        items.push(Interval {
            lo: lo_v,
            hi: hi_v,
            lo_closed: c.lo_closed,
            hi_closed: c.hi_closed,
        });
    }
    js_sort_by(&mut items, |a, b| by_lower_end(store, a, b))?;
    let mut merged: Vec<Interval> = Vec::new();
    for it in items {
        store.ctx.tick(1)?;
        if let Some(last) = merged.last().cloned()
            && joins(store, &last, &it)?
        {
            *merged.last_mut().expect("a last interval") = interval_union(store, &last, &it)?;
        } else {
            merged.push(it);
        }
    }
    // Across the edge: the last component reaching the first one's next occurrence.
    while merged.len() > 1 {
        let last = merged[merged.len() - 1].clone();
        let first = merged[0].clone();
        let flo = expr(store, &first.lo)?;
        let nlo = store.add(&[flo, p])?;
        let lo = as_end(store, nlo, domain)?;
        let fhi = expr(store, &first.hi)?;
        let nhi = store.add(&[fhi, p])?;
        let hi = as_end(store, nhi, domain)?;
        let next = Interval {
            lo,
            hi,
            lo_closed: first.lo_closed,
            hi_closed: first.hi_closed,
        };
        if !joins(store, &last, &next)? {
            break;
        }
        merged.pop();
        merged[0] = interval_union(store, &last, &next)?;
        let head = merged.remove(0);
        merged.push(head);
        js_sort_by(&mut merged, |a, b| compare_endpoints(store, &a.lo, &b.lo))?;
    }
    Ok(merged)
}

pub(super) fn divisors_descending(n: usize) -> Vec<usize> {
    (2..=n).rev().filter(|m| n.is_multiple_of(*m)).collect()
}

/// The whole period is covered: the set is its range.
pub(super) fn covers_period(store: &mut ExpressionStore, components: &[Interval], p: ExprId) -> Res<bool> {
    if components.len() != 1 {
        return Ok(false);
    }
    let c = &components[0];
    let hi = expr(store, &c.hi)?;
    let lo = expr(store, &c.lo)?;
    let length = store.sub(hi, lo)?;
    let cmp = real_compare(store, length, p)?;
    Ok(cmp > 0 || (cmp == 0 && (c.lo_closed || c.hi_closed)))
}

/// The canonical form of a periodic set: minimal period, components in the window, orbits split.
pub fn normalize_periodic_set(
    store: &mut ExpressionStore,
    set: &PeriodicSet,
    domain: EvaluationDomain,
) -> Res<SolutionSet> {
    let real = EvaluationDomain::Real;
    if domain != real {
        return fail("periodic sets need the real domain");
    }
    let vars = check_variables(&set.variables)?;
    if vars.len() != 1 {
        return fail("periodic sets describe one variable");
    }
    let mut period = normalize_value(store, &set.period, real)?;
    let mut p = value_expression(store, &period)?;
    if real_sign(store, p)? <= 0 {
        return fail("period must be positive");
    }
    let range = match normalize_intervals(store, &vars, std::slice::from_ref(&set.range), real)? {
        SolutionSet::Intervals { intervals, .. } => intervals,
        _ => unreachable!("intervals normalize to intervals"),
    };
    if range.len() != 1 || (!range[0].lo.is_infinite() && !range[0].hi.is_infinite()) {
        return fail("a periodic range is ℝ or a half-line");
    }
    for c in &set.components {
        let lo = normalize_endpoint(store, &c.lo)?;
        let hi = normalize_endpoint(store, &c.hi)?;
        if lo.is_infinite() || hi.is_infinite() {
            return fail("periodic components are bounded");
        }
        let cmp = compare_endpoints(store, &lo, &hi)?;
        if cmp == Ordering::Greater || (cmp == Ordering::Equal && !(c.lo_closed && c.hi_closed)) {
            return fail("empty or reversed periodic component");
        }
    }
    let mut components = windowed(store, &set.components, p, real, None)?;
    if components.is_empty() {
        return finite_set(&vars, Vec::new());
    }
    if covers_period(store, &components, p)? {
        return normalize_set(
            store,
            &SolutionSet::Intervals {
                variables: vars,
                intervals: vec![range[0].clone()],
            },
            real,
        );
    }
    // Minimal period: a translation by P/m that maps the components onto themselves.
    let mut reduced = true;
    while reduced {
        reduced = false;
        for m in divisors_descending(components.len()) {
            let mi = store.integer(m as i64)?;
            let step = store.div(p, mi)?;
            let moved = windowed(store, &components, p, real, Some(step))?;
            if moved.len() != components.len() {
                continue;
            }
            let mut same = true;
            for (c, d) in moved.iter().zip(&components) {
                if !same_component(store, c, d)? {
                    same = false;
                    break;
                }
            }
            if !same {
                continue;
            }
            period = as_value(store, step, real)?;
            p = step;
            components = windowed(store, &components, p, real, None)?;
            reduced = true;
            break;
        }
    }
    let r = range[0].clone();
    if !is_full_line(&r) {
        // A half-line starts (or ends) exactly at a component occurrence, with its closedness.
        let low = !r.lo.is_infinite();
        let (at, closed) = if low {
            (&r.lo, r.lo_closed)
        } else {
            (&r.hi, r.hi_closed)
        };
        let mut ok = false;
        for c in &components {
            let (e, c_closed) = if low {
                (&c.lo, c.lo_closed)
            } else {
                (&c.hi, c.hi_closed)
            };
            if c_closed != closed {
                continue;
            }
            let x = expr(store, at)?;
            let y = expr(store, e)?;
            let d = store.sub(x, y)?;
            let q = store.div(d, p)?;
            if floor_exact(store, q)?.1 {
                ok = true;
                break;
            }
        }
        if !ok {
            return fail("a periodic half-line must start or end at a component occurrence");
        }
    }
    let base = PeriodicSet {
        variables: vars,
        period,
        components,
        range: r,
    };
    if is_full_line(&base.range) {
        let mut points = true;
        for c in &base.components {
            if !same_end(store, &c.lo, &c.hi)? {
                points = false;
                break;
            }
        }
        if points {
            return orbit_decomposition(store, &base);
        }
    }
    Ok(SolutionSet::PeriodicSet(Box::new(base)))
}

/// Point families split canonically into maximal orbits: residues r + j·P/m (j = 0…m−1) all present form one family of
/// period P/m, largest m first.
pub(super) fn orbit_decomposition(store: &mut ExpressionStore, set: &PeriodicSet) -> Res<SolutionSet> {
    let real = EvaluationDomain::Real;
    let p = value_expression(store, &set.period)?;
    let mut remaining = set.components.clone();
    let mut families: InsertionMap<String, (PointValue, Vec<Interval>)> = InsertionMap::new();
    let mut m = remaining.len();
    while m >= 2 {
        let mut i = 0;
        while i < remaining.len() {
            store.ctx.tick(1)?;
            let r = remaining[i].clone();
            let mi = store.integer(m as i64)?;
            let step = store.div(p, mi)?;
            let mut orbit: Vec<usize> = Vec::new();
            for j in 0..m {
                let lo = expr(store, &r.lo)?;
                let ji = store.integer(j as i64)?;
                let js = store.mul(&[ji, step])?;
                let x = store.add(&[lo, js])?;
                let (shifted, _) = into_window(store, x, p, false)?;
                let mut at = None;
                for (k, c) in remaining.iter().enumerate() {
                    let v = as_end(store, shifted, real)?;
                    if compare_endpoints(store, &c.lo, &v)? == Ordering::Equal {
                        at = Some(k);
                        break;
                    }
                }
                let Some(at) = at else { break };
                orbit.push(at);
            }
            if orbit.len() != m {
                i += 1;
                continue;
            }
            let lo = expr(store, &r.lo)?;
            let (w, _) = into_window(store, lo, step, false)?;
            let residue = as_end(store, w, real)?;
            let sv = as_value(store, step, real)?;
            let key = value_key(store, &sv)?;
            let mut family = match families.get(&key) {
                Some(f) => f.clone(),
                None => (as_value(store, step, real)?, Vec::new()),
            };
            family.1.push(Interval {
                lo: residue.clone(),
                hi: residue,
                lo_closed: true,
                hi_closed: true,
            });
            families.insert(key, family);
            remaining = remaining
                .into_iter()
                .enumerate()
                .filter(|(k, _)| !orbit.contains(k))
                .map(|(_, c)| c)
                .collect();
            i = 0;
        }
        m -= 1;
    }
    let mut sets = Vec::new();
    for (_, (period, points)) in families.into_entries() {
        let fp = value_expression(store, &period)?;
        let components = windowed(store, &points, fp, real, None)?;
        sets.push(SolutionSet::PeriodicSet(Box::new(PeriodicSet {
            variables: set.variables.clone(),
            period,
            components,
            range: set.range.clone(),
        })));
    }
    if !remaining.is_empty() {
        sets.push(SolutionSet::PeriodicSet(Box::new(PeriodicSet {
            components: remaining,
            ..set.clone()
        })));
    }
    if sets.len() == 1 {
        return Ok(sets.remove(0));
    }
    let mut by_key: InsertionMap<String, SolutionSet> = InsertionMap::new();
    for s in sets {
        let k = set_key(store, &s)?;
        by_key.insert(k, s);
    }
    union_set(by_sorted_key(by_key))
}

/// Whether a real point lies in a periodic set (exact).
pub fn periodic_contains(store: &mut ExpressionStore, set: &PeriodicSet, v: &PointValue) -> Res<bool> {
    let real = EvaluationDomain::Real;
    let p = value_expression(store, &set.period)?;
    let x = value_expression(store, v)?;
    let r = &set.range;
    if let Endpoint::Value(lo) = &r.lo {
        let c = compare_values(store, v, lo)?;
        if c == Ordering::Less || (c == Ordering::Equal && !r.lo_closed) {
            return Ok(false);
        }
    }
    if let Endpoint::Value(hi) = &r.hi {
        let c = compare_values(store, v, hi)?;
        if c == Ordering::Greater || (c == Ordering::Equal && !r.hi_closed) {
            return Ok(false);
        }
    }
    let (w, _) = into_window(store, x, p, false)?;
    let shifts = [store.sub(w, p)?, w, store.add(&[w, p])?];
    for shift in shifts {
        let at = as_end(store, shift, real)?;
        for c in &set.components {
            let a = compare_endpoints(store, &at, &c.lo)?;
            let b = compare_endpoints(store, &at, &c.hi)?;
            if (a == Ordering::Greater || (a == Ordering::Equal && c.lo_closed))
                && (b == Ordering::Less || (b == Ordering::Equal && c.hi_closed))
            {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// Periodic sets with one range and commensurable periods merge over their common period.
pub(super) fn merge_periodic_sets(
    store: &mut ExpressionStore,
    sets: &[PeriodicSet],
    domain: EvaluationDomain,
) -> Res<Vec<SolutionSet>> {
    let mut groups: InsertionMap<String, Vec<PeriodicSet>> = InsertionMap::new();
    for s in sets {
        let r = &s.range;
        let k = format!(
            "{}{}|{}{}",
            r.lo_closed,
            endpoint_key(store, &r.lo)?,
            endpoint_key(store, &r.hi)?,
            r.hi_closed
        );
        let mut list = groups.get(&k).cloned().unwrap_or_default();
        list.push(s.clone());
        groups.insert(k, list);
    }
    let expand = |store: &mut ExpressionStore, s: &PeriodicSet, times: &BigInt| -> Res<Vec<Interval>> {
        let mut parts = Vec::new();
        let mut j = BigInt::ZERO;
        while &j < times {
            store.ctx.tick(1)?;
            let ji = store.integer(j.clone())?;
            let sp = value_expression(store, &s.period)?;
            let shift = store.mul(&[ji, sp])?;
            for c in &s.components {
                let lo = expr(store, &c.lo)?;
                let lo = store.add(&[lo, shift])?;
                let lo = as_end(store, lo, domain)?;
                let hi = expr(store, &c.hi)?;
                let hi = store.add(&[hi, shift])?;
                let hi = as_end(store, hi, domain)?;
                parts.push(Interval {
                    lo,
                    hi,
                    lo_closed: c.lo_closed,
                    hi_closed: c.hi_closed,
                });
            }
            j = &j + &BigInt::ONE;
        }
        Ok(parts)
    };
    let mut out = Vec::new();
    for (_, group) in groups.into_entries() {
        let mut pending: std::collections::VecDeque<PeriodicSet> = group.into_iter().collect();
        while let Some(mut acc) = pending.pop_front() {
            let mut i = 0;
            while i < pending.len() {
                let x = value_expression(store, &pending[i].period)?;
                let y = value_expression(store, &acc.period)?;
                let q = store.div(x, y)?;
                let Some(ratio) = store.number_value(q).cloned() else {
                    i += 1;
                    continue;
                };
                // Common period L = b·P_acc = a·P_other for ratio a/b.
                let ni = store.integer(ratio.num.clone())?;
                let ap = value_expression(store, &acc.period)?;
                let common = store.mul(&[ni, ap])?;
                let period = as_value(store, common, domain)?;
                let mut components = expand(store, &acc, &ratio.num)?;
                components.extend(expand(store, &pending[i], &ratio.den)?);
                acc = PeriodicSet {
                    period,
                    components,
                    ..acc
                };
                pending.remove(i);
                i = 0;
            }
            match normalize_periodic_set(store, &acc, domain)? {
                SolutionSet::Union(parts) => out.extend(parts),
                SolutionSet::Finite { points, .. } if points.is_empty() => {}
                n => out.push(n),
            }
        }
    }
    Ok(out)
}
