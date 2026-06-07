//! Pool statistics.

/// Statistics tracked by a connection pool.
#[derive(Debug, Clone, Default)]
pub struct PoolStats {
    /// Total connections ever created.
    pub created: u64,
    /// Total connections ever destroyed.
    pub destroyed: u64,
    /// Total successful acquires.
    pub acquired: u64,
    /// Total releases.
    pub released: u64,
    /// Times acquire failed due to pool exhaustion.
    pub exhausted: u64,
    /// Connections evicted due to idle timeout.
    pub idle_evicted: u64,
    /// Connections evicted due to health check failure.
    pub health_evicted: u64,
}

impl PoolStats {
    /// Create zeroed stats.
    pub fn new() -> Self {
        Self::default()
    }

    /// Reset all counters.
    pub fn reset(&mut self) {
        *self = Self::new();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_stats_zeroed() {
        let s = PoolStats::new();
        assert_eq!(s.created, 0);
        assert_eq!(s.destroyed, 0);
        assert_eq!(s.acquired, 0);
        assert_eq!(s.released, 0);
        assert_eq!(s.exhausted, 0);
        assert_eq!(s.idle_evicted, 0);
        assert_eq!(s.health_evicted, 0);
    }

    #[test]
    fn reset() {
        let mut s = PoolStats {
            created: 10,
            destroyed: 5,
            ..PoolStats::new()
        };
        s.reset();
        assert_eq!(s.created, 0);
    }
}
