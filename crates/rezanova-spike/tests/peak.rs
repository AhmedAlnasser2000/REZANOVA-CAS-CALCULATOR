//! The counting allocator's peak measurement. Alone in its own test binary: tests in one binary run on parallel
//! threads, and another test's allocations would blur the counts.

use rezanova_spike::{peak_bytes, reset_peak};

#[test]
fn peak_counts_growth_above_the_reset_point() {
    let before = vec![0u8; 1 << 16];
    reset_peak();
    assert_eq!(peak_bytes(), 0);
    let v = vec![1u8; 1 << 20];
    assert!(peak_bytes() >= 1 << 20);
    drop(v);
    let after = peak_bytes();
    assert!(after >= 1 << 20, "the peak survives the release");
    drop(before);
}
