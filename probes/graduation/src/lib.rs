//! Zero-dependency TV `72 h` soak and `W1`-`W5` graduation benchmark harness.

#![forbid(unsafe_code)]

pub mod tv_soak;
pub mod w1_w5;

/// Computes the nearest-rank percentile in microseconds over a sorted slice.
#[must_use]
pub fn percentile_us(sorted: &[u64], pct: usize) -> u64 {
    let rank = (sorted.len() as u128 * pct.min(100) as u128).div_ceil(100) as usize;
    sorted.get(rank.saturating_sub(1)).copied().unwrap_or(0)
}

/// Reads current process `VmRSS` in bytes from `/proc/self/status` when available.
#[must_use]
pub fn read_proc_vm_rss_bytes() -> Option<u64> {
    let raw = std::fs::read_to_string("/proc/self/status").ok()?;
    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            let kb_str = rest.split_whitespace().next()?;
            let kb = kb_str.parse::<u64>().ok()?;
            return Some(kb.saturating_mul(1024));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::percentile_us;

    #[test]
    fn percentile_uses_one_based_ranks() {
        let samples: Vec<u64> = (1..=100).collect();
        assert_eq!(percentile_us(&samples, 50), 50);
        assert_eq!(percentile_us(&samples, 95), 95);
        assert_eq!(percentile_us(&samples[..99], 50), 50);
    }

    #[test]
    fn percentile_handles_empty_input_and_endpoints() {
        assert_eq!(percentile_us(&[], 50), 0);
        assert_eq!(percentile_us(&[7], 99), 7);
        assert_eq!(percentile_us(&[3, 7], 0), 3);
        assert_eq!(percentile_us(&[3, 7], 100), 7);
        assert_eq!(percentile_us(&[3, 7], usize::MAX), 7);
    }

    #[test]
    fn percentile_p99_excludes_one_outlier_in_a_hundred() {
        let mut samples = [1; 100];
        samples[99] = 40_000;
        let p99 = percentile_us(&samples, 99);
        assert_eq!(p99, 1);
        assert!(p99 < super::tv_soak::BUDGET_120HZ_US);
    }
}
