// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The spike's timing protocol (W0A-2 SPIKE1): the first run warms up and gives the output every timed run must
//! repeat, then more warm-up runs, then 21, 11 or 5 timed runs for cases whose first run took under
//! 100 ms, under 1 s, or longer. Reported: median and nearest-rank 95th percentile.

/// Extra warm-up runs and timed runs for a first-run time in milliseconds.
pub fn tier(first_ms: f64) -> (usize, usize) {
    if first_ms < 100.0 {
        (5, 21)
    } else if first_ms < 1000.0 {
        (2, 11)
    } else {
        (1, 5)
    }
}

/// Summary of timed runs.
#[derive(Clone, Debug, PartialEq)]
pub struct Summary {
    /// Number of timed runs.
    pub n: usize,
    /// Median in milliseconds.
    pub median: f64,
    /// Nearest-rank 95th percentile in milliseconds.
    pub p95: f64,
    /// Fastest run.
    pub min: f64,
    /// Slowest run.
    pub max: f64,
}

/// Median (the middle run; `n` is odd) and nearest-rank p95 of the timed runs.
pub fn summarize(times: &[f64]) -> Summary {
    let mut sorted = times.to_vec();
    sorted.sort_by(f64::total_cmp);
    let n = sorted.len();
    let rank = (n * 95).div_ceil(100).max(1);
    Summary {
        n,
        median: sorted[n / 2],
        p95: sorted[rank - 1],
        min: sorted[0],
        max: sorted[n - 1],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiers_and_ranks() {
        assert_eq!(tier(5.0), (5, 21));
        assert_eq!(tier(100.0), (2, 11));
        assert_eq!(tier(2500.0), (1, 5));
        let s = summarize(&[5.0, 1.0, 4.0, 2.0, 3.0]);
        assert_eq!((s.n, s.median, s.p95, s.min, s.max), (5, 3.0, 5.0, 1.0, 5.0));
        let t: Vec<f64> = (1..=21).map(f64::from).collect();
        let s = summarize(&t);
        assert_eq!((s.median, s.p95), (11.0, 20.0));
    }
}
