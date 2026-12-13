// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `Array.prototype.sort` with a comparator, as V8 runs it: the comparator may have effects (it can build expression
//! nodes and charge work), so the calls are made in V8's order. V8 sorts by TimSort; an array shorter than 64 is one
//! run, counted from the start (and reversed when strictly descending), then extended by binary insertion. Longer
//! arrays use the same steps on runs of the minimum length and a stable merge, which gives V8's result for any
//! consistent comparator.

use std::cmp::Ordering;

use crate::core::execution::Res;

/// Sorts `v` in place with a fallible comparator; the first error stops the sort and is returned.
pub fn js_sort_by<T>(v: &mut Vec<T>, mut compare: impl FnMut(&T, &T) -> Res<Ordering>) -> Res<()> {
    let n = v.len();
    if n < 2 {
        return Ok(());
    }
    let min_run = {
        let (mut m, mut r) = (n, 0);
        while m >= 64 {
            r |= m & 1;
            m >>= 1;
        }
        m + r
    };
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut low = 0;
    while low < n {
        let mut len = count_and_make_run(v, low, n, &mut compare)?;
        if len < min_run {
            let forced = min_run.min(n - low);
            binary_insertion_sort(v, low, low + len, low + forced, &mut compare)?;
            len = forced;
        }
        runs.push((low, low + len));
        low += len;
    }
    while runs.len() > 1 {
        let mut next = Vec::with_capacity(runs.len().div_ceil(2));
        let mut i = 0;
        while i + 1 < runs.len() {
            let (a, m) = runs[i];
            let (_, b) = runs[i + 1];
            merge(v, a, m, b, &mut compare)?;
            next.push((a, b));
            i += 2;
        }
        if i < runs.len() {
            next.push(runs[i]);
        }
        runs = next;
    }
    Ok(())
}

fn count_and_make_run<T>(
    v: &mut [T],
    low_arg: usize,
    high: usize,
    compare: &mut impl FnMut(&T, &T) -> Res<Ordering>,
) -> Res<usize> {
    let low = low_arg + 1;
    if low == high {
        return Ok(1);
    }
    let mut run = 2;
    let descending = compare(&v[low], &v[low - 1])? == Ordering::Less;
    let mut previous = low;
    for idx in low + 1..high {
        let order = compare(&v[idx], &v[previous])?;
        if descending {
            if order != Ordering::Less {
                break;
            }
        } else if order == Ordering::Less {
            break;
        }
        previous = idx;
        run += 1;
    }
    if descending {
        v[low_arg..low_arg + run].reverse();
    }
    Ok(run)
}

fn binary_insertion_sort<T>(
    v: &mut [T],
    low: usize,
    start_arg: usize,
    high: usize,
    compare: &mut impl FnMut(&T, &T) -> Res<Ordering>,
) -> Res<()> {
    let mut start = if low == start_arg { start_arg + 1 } else { start_arg };
    while start < high {
        let (mut left, mut right) = (low, start);
        while left < right {
            let mid = left + ((right - left) >> 1);
            if compare(&v[start], &v[mid])? == Ordering::Less {
                right = mid;
            } else {
                left = mid + 1;
            }
        }
        v[left..=start].rotate_right(1);
        start += 1;
    }
    Ok(())
}

/// Stable merge of the sorted ranges [a, m) and [m, b).
fn merge<T>(
    v: &mut Vec<T>,
    a: usize,
    m: usize,
    b: usize,
    compare: &mut impl FnMut(&T, &T) -> Res<Ordering>,
) -> Res<()> {
    let right: Vec<T> = v.drain(m..b).collect();
    let left: Vec<T> = v.drain(a..m).collect();
    let mut out = Vec::with_capacity(b - a);
    let mut li = left.into_iter().peekable();
    let mut ri = right.into_iter().peekable();
    loop {
        match (li.peek(), ri.peek()) {
            (Some(x), Some(y)) => {
                if compare(y, x)? == Ordering::Less {
                    out.push(ri.next().expect("an element"));
                } else {
                    out.push(li.next().expect("an element"));
                }
            }
            (Some(_), None) => out.push(li.next().expect("an element")),
            (None, Some(_)) => out.push(ri.next().expect("an element")),
            (None, None) => break,
        }
    }
    let tail: Vec<T> = v.drain(a..).collect();
    v.extend(out);
    v.extend(tail);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_a_stable_sort_and_v8_call_order() {
        for n in [0usize, 1, 2, 5, 63, 64, 65, 200] {
            let data: Vec<(u32, usize)> = (0..n).map(|i| (((i * 7919) % 13) as u32, i)).collect();
            let mut a = data.clone();
            js_sort_by(&mut a, |x, y| Ok(x.0.cmp(&y.0))).unwrap();
            let mut b = data.clone();
            b.sort_by_key(|x| x.0);
            assert_eq!(a, b, "n = {n}");
        }
        // Call sequences recorded from Node's `Array.prototype.sort`.
        type Case<'a> = (&'a [i32], &'a [(i32, i32)]);
        let cases: [Case; 4] = [
            (&[3, 1, 2], &[(1, 3), (2, 1), (2, 3), (2, 1)]),
            (&[5, 4, 3, 2, 1], &[(4, 5), (3, 4), (2, 3), (1, 2)]),
            (&[1, 2, 3, 4], &[(2, 1), (3, 2), (4, 3)]),
            (
                &[2, 2, 1, 3, 1, 5, 0],
                &[
                    (2, 2),
                    (1, 2),
                    (1, 2),
                    (1, 2),
                    (3, 2),
                    (3, 2),
                    (1, 2),
                    (1, 2),
                    (1, 1),
                    (5, 2),
                    (5, 3),
                    (0, 2),
                    (0, 1),
                    (0, 1),
                ],
            ),
        ];
        for (input, expected) in cases {
            let mut calls = Vec::new();
            let mut v = input.to_vec();
            js_sort_by(&mut v, |x, y| {
                calls.push((*x, *y));
                Ok(x.cmp(y))
            })
            .unwrap();
            assert_eq!(calls, expected.to_vec(), "{input:?}");
        }
    }
}
