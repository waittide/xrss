use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// Custom epoch: 2025-01-01T00:00:00Z in milliseconds.
const EPOCH_MS: i64 = 1_735_689_600_000;
const SEQ_BITS: u32 = 12;
const SEQ_MASK: i64 = (1 << SEQ_BITS) - 1;

static LAST_STATE: AtomicI64 = AtomicI64::new(0);

/// Generates a monotonically increasing positive 53-bit integer ID.
///
/// Fits safely in JavaScript `Number.MAX_SAFE_INTEGER` (2^53 - 1) while remaining
/// natively compatible with Miniflux (`int64`), Fever, and Google Reader item IDs
/// across SQLite, PostgreSQL, and MySQL without dialect-specific sequences.
pub fn next_id() -> i64 {
    loop {
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(EPOCH_MS)
            .saturating_sub(EPOCH_MS)
            .max(1);

        let prev = LAST_STATE.load(Ordering::Relaxed);
        let prev_ms = prev >> SEQ_BITS;
        let next = if now_ms > prev_ms {
            now_ms << SEQ_BITS
        } else {
            let next_seq = (prev & SEQ_MASK) + 1;
            if next_seq <= SEQ_MASK {
                (prev_ms << SEQ_BITS) | next_seq
            } else {
                (prev_ms + 1) << SEQ_BITS
            }
        };

        if LAST_STATE
            .compare_exchange_weak(prev, next, Ordering::SeqCst, Ordering::Relaxed)
            .is_ok()
        {
            return next;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::next_id;

    #[test]
    fn generates_strictly_increasing_js_safe_ids() {
        let mut prev = 0_i64;
        for _ in 0..5_000 {
            let id = next_id();
            assert!(id > prev);
            assert!(id < (1_i64 << 53));
            prev = id;
        }
    }
}
