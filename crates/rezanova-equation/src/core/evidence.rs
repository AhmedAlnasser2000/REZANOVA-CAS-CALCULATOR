// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! How far a checker's acceptance goes (EQUATION-CHECK1, `docs/architecture/equation/check1-spec.md` §3). Every checker
//! that accepts an answer says which of the two it is; a refusal is an error of its own: `Code::VerificationFailed` for
//! a contradiction, `Code::NotChecked` where no method applies.

/// What accepting an answer rests on.
#[must_use = "an acceptance is worth only its evidence"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evidence {
    /// Shown by exact steps: every claimed solution is one, and none is missing.
    Proven,
    /// Every part passed an exact test at one or more points inside it, and at least one part has no proof.
    Tested,
}

impl Evidence {
    /// The evidence of an answer resting on both parts.
    pub fn and(self, other: Evidence) -> Evidence {
        match (self, other) {
            (Evidence::Proven, Evidence::Proven) => Evidence::Proven,
            _ => Evidence::Tested,
        }
    }

    /// Proven when `proven` holds, tested otherwise.
    pub fn proven_if(proven: bool) -> Evidence {
        if proven { Evidence::Proven } else { Evidence::Tested }
    }
}

#[cfg(test)]
mod tests {
    use super::Evidence::{Proven, Tested};

    #[test]
    fn one_tested_part_makes_the_whole_tested() {
        assert_eq!(Proven.and(Proven), Proven);
        assert_eq!(Proven.and(Tested), Tested);
        assert_eq!(Tested.and(Proven), Tested);
        assert_eq!(Tested.and(Tested), Tested);
    }
}
