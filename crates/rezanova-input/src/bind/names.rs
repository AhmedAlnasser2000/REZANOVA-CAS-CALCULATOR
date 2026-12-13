// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Name keys, and splitting runs of adjacent letters into declared names (spec §5–§6).
//!
//! A name is a sequence of parts: letters and Greek letters, each with its style class (bold, calligraphic and
//! sans-serif names differ from plain ones), the last carrying the primes and subscript. Italic, upright and `\mathit`/`\mathrm` words give the
//! same parts, so `param mass` matches `mass` typed letter by letter and `\mathit{mass}` as one token. A key is the
//! parts joined by spaces. Keys of meanings and built-ins start with `#`, so they never meet a name's.

use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};

use crate::print::print;
use crate::tree::{Atom, Base, Style};

/// The parts an atom contributes to a name, or `None` when it is not a name's symbol (an operator name, a set,
/// another symbol, a meaning token, pre-scripts). The superscript is never part of a name (it is a power).
pub(crate) fn atom_parts(a: &Atom) -> Option<Vec<String>> {
    if a.meaning.is_some() || a.pre_sub.is_some() || a.pre_sup.is_some() {
        return None;
    }
    let class = match a.style {
        Style::Italic | Style::Upright => "",
        Style::Bold => "bf:",
        Style::Calligraphic => "cal:",
        Style::Sans => "sf:",
        Style::Blackboard | Style::Operator => return None,
    };
    let mut parts: Vec<String> = match &a.base {
        Base::Letter(c) => vec![format!("{class}{c}")],
        Base::Greek(g) => vec![format!("{class}\\{g}")],
        Base::Word(w) if w.bytes().all(|b| b.is_ascii_alphabetic()) => {
            w.chars().map(|c| format!("{class}{c}")).collect()
        }
        _ => return None,
    };
    let last = parts.last_mut()?;
    for _ in 0..a.primes {
        last.push('\'');
    }
    if let Some(sub) = &a.sub {
        last.push_str("_{");
        last.push_str(&print(sub));
        last.push('}');
    }
    Some(parts)
}

/// The key of a name's parts.
pub(crate) fn key(parts: &[String]) -> String {
    parts.join(" ")
}

/// A segment of a run: `len` parts from `start`, a declared multi-part name or a single part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Segment {
    pub(crate) start: usize,
    pub(crate) len: usize,
}

/// How a run splits.
pub(crate) enum Split {
    /// One best split: the segments, covering as many parts as possible with declared multi-part names.
    One(Vec<Segment>),
    /// Two or more best splits, each given (spec §5: the reader asks).
    Ambiguous(Vec<Segment>, Vec<Segment>),
}

/// Splits `parts` into declared multi-part names (`names`, each a list of parts) and single parts, preferring the
/// splits that cover the most parts with declared names. `single` says which single parts may stand alone (all,
/// when binding a row; only declared ones, when checking a declaration for collisions); `None` when no split
/// exists. With two or more best splits, the first one found and one that differs from it are both returned.
pub(crate) fn split(parts: &[String], names: &[Vec<String>], single: &dyn Fn(&str) -> bool) -> Option<Split> {
    let n = parts.len();
    // cover[i]: the most parts of parts[i..] covered by declared names (None: no split); count[i]: the number of
    // best splits, saturating at 2; choices[i]: the first segment's lengths among the best splits.
    let mut cover: Vec<Option<usize>> = vec![None; n + 1];
    let mut count = vec![0u8; n + 1];
    let mut choices: Vec<Vec<usize>> = vec![Vec::new(); n + 1];
    cover[n] = Some(0);
    count[n] = 1;
    for i in (0..n).rev() {
        let mut options: Vec<(usize, usize)> = Vec::new();
        if single(&parts[i])
            && let Some(c) = cover[i + 1]
        {
            options.push((1, c));
        }
        for name in names {
            let l = name.len();
            if l >= 2
                && i + l <= n
                && parts[i..i + l] == name[..]
                && let Some(c) = cover[i + l]
            {
                options.push((l, c + l));
            }
        }
        let Some(best) = options.iter().map(|o| o.1).max() else {
            continue;
        };
        cover[i] = Some(best);
        for (l, c) in options {
            if c == best && !choices[i].contains(&l) {
                choices[i].push(l);
                count[i] = (count[i] + count[i + l]).min(2);
            }
        }
    }
    cover[0]?;
    let walk = |mut i: usize, mut out: Vec<Segment>| {
        while i < n {
            let len = choices[i][0];
            out.push(Segment { start: i, len });
            i += len;
        }
        out
    };
    let first = walk(0, Vec::new());
    if count[0] < 2 {
        return Some(Split::One(first));
    }
    // Some position on the first split's path has a second best choice: take it there.
    let mut prefix = Vec::new();
    for seg in &first {
        if let Some(&other) = choices[seg.start].get(1) {
            prefix.push(Segment {
                start: seg.start,
                len: other,
            });
            let second = walk(seg.start + other, prefix);
            return Some(Split::Ambiguous(first, second));
        }
        prefix.push(*seg);
    }
    Some(Split::One(first))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> Vec<String> {
        s.chars().map(String::from).collect()
    }

    fn lens(split: &[Segment]) -> Vec<usize> {
        split.iter().map(|s| s.len).collect()
    }

    #[test]
    fn splits_prefer_declared_names_and_report_ties() {
        let all = |_: &str| true;
        let names = [p("mass"), p("ab"), p("bc")];
        let Some(Split::One(s)) = split(&p("kmass"), &names, &all) else {
            panic!()
        };
        assert_eq!(lens(&s), [1, 4]);
        let Some(Split::One(s)) = split(&p("xy"), &names, &all) else {
            panic!()
        };
        assert_eq!(lens(&s), [1, 1]);
        let Some(Split::Ambiguous(a, b)) = split(&p("abc"), &names, &all) else {
            panic!("abc is ambiguous")
        };
        assert_ne!(lens(&a), lens(&b));
        // Collision check: only declared singles may stand alone.
        let declared = |s: &str| ["m", "a", "s"].contains(&s);
        assert!(split(&p("mass"), &[], &declared).is_some(), "mass splits into m·a·s·s");
        assert!(split(&p("mast"), &[], &declared).is_none(), "t is not declared");
    }
}
