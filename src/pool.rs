//! Core connection pool implementation.

use crate::config::PoolConfig;
use crate::health::{AlwaysHealthy, HealthChecker, HealthStatus};
use crate::manager::{ConnectionManager, DefaultConnectionManager};
use crate::stats::PoolStats;

/// A tracked connection with metadata.
#[derive(Debug, Clone)]
struct PooledConnection<T> {
    conn: T,
    #[allow(dead_code)]
    created_at_secs: u64,
    last_used_secs: u64,
}

/// A generic connection pool.
///
/// Manages a pool of `T` connections with configurable min/max sizes,
/// idle timeout, and health checking.
#[derive(Debug)]
pub struct Pool<T> {
    config: PoolConfig,
    idle: Vec<PooledConnection<T>>,
    in_use: usize,
    stats: PoolStats,
    current_time_secs: u64,
    #[allow(dead_code)]
    next_conn_id: u64,
}

impl<T: Default> Pool<T> {
    /// Create a new pool with the given configuration.
    pub fn new(config: PoolConfig) -> Self {
        Self {
            config,
            idle: Vec::new(),
            in_use: 0,
            stats: PoolStats::new(),
            current_time_secs: 0,
            next_conn_id: 0,
        }
    }

    /// Initialize the pool by creating `min_connections` idle connections.
    pub fn initialize(&mut self) {
        let mgr = DefaultConnectionManager::<T>::new();
        for _ in 0..self.config.min_connections {
            let conn = mgr.create();
            self.stats.created += 1;
            self.idle.push(PooledConnection {
                conn,
                created_at_secs: self.current_time_secs,
                last_used_secs: self.current_time_secs,
            });
        }
    }

    /// Acquire a connection from the pool.
    ///
    /// Returns `Some(T)` if a connection is available, `None` if the pool
    /// is exhausted (all connections in use and at max capacity).
    pub fn acquire(&mut self) -> Option<T> {
        // Evict idle-expired connections first
        self.evict_idle();

        if let Some(pooled) = self.idle.pop() {
            self.in_use += 1;
            self.stats.acquired += 1;
            Some(pooled.conn)
        } else if self.total() < self.config.max_connections {
            // Create a new connection
            let mgr = DefaultConnectionManager::<T>::new();
            let conn = mgr.create();
            self.stats.created += 1;
            self.in_use += 1;
            self.stats.acquired += 1;
            Some(conn)
        } else {
            self.stats.exhausted += 1;
            None
        }
    }

    /// Release a connection back to the pool.
    pub fn release(&mut self, conn: T) {
        if self.in_use == 0 {
            return;
        }
        self.in_use -= 1;
        self.stats.released += 1;
        self.idle.push(PooledConnection {
            conn,
            created_at_secs: self.current_time_secs,
            last_used_secs: self.current_time_secs,
        });
    }

    /// Discard a connection (not returned to pool).
    pub fn discard(&mut self) {
        if self.in_use > 0 {
            self.in_use -= 1;
            self.stats.destroyed += 1;
        }
    }

    /// Number of idle connections.
    pub fn idle_count(&self) -> usize {
        self.idle.len()
    }

    /// Number of connections currently in use.
    pub fn in_use_count(&self) -> usize {
        self.in_use
    }

    /// Total connections (idle + in use).
    pub fn total(&self) -> usize {
        self.idle.len() + self.in_use
    }

    /// Get a reference to pool stats.
    pub fn stats(&self) -> &PoolStats {
        &self.stats
    }

    /// Advance the internal clock by `secs` seconds.
    pub fn advance_time(&mut self, secs: u64) {
        self.current_time_secs += secs;
    }

    /// Set the internal clock.
    pub fn set_time(&mut self, secs: u64) {
        self.current_time_secs = secs;
    }

    /// Evict idle connections that have exceeded the idle timeout.
    pub fn evict_idle(&mut self) {
        let cutoff = self
            .current_time_secs
            .saturating_sub(self.config.idle_timeout_secs);
        let before = self.idle.len();
        self.idle.retain(|c| c.last_used_secs >= cutoff);
        let evicted = before - self.idle.len();
        self.stats.idle_evicted += evicted as u64;
        self.stats.destroyed += evicted as u64;
    }

    /// Run a health check sweep on all idle connections.
    pub fn health_check(&mut self)
    where
        T: Clone,
    {
        let checker = AlwaysHealthy;
        let before = self.idle.len();
        self.idle
            .retain(|c| checker.check(&c.conn) == HealthStatus::Healthy);
        let evicted = before - self.idle.len();
        self.stats.health_evicted += evicted as u64;
        self.stats.destroyed += evicted as u64;
    }

    /// Ensure minimum connections are maintained.
    pub fn maintain_min(&mut self) {
        let mgr = DefaultConnectionManager::<T>::new();
        while self.idle.len() < self.config.min_connections
            && self.total() < self.config.max_connections
        {
            let conn = mgr.create();
            self.stats.created += 1;
            self.idle.push(PooledConnection {
                conn,
                created_at_secs: self.current_time_secs,
                last_used_secs: self.current_time_secs,
            });
        }
    }

    /// Reset the pool, clearing all connections.
    pub fn reset(&mut self) {
        self.idle.clear();
        self.in_use = 0;
    }

    /// Get the pool configuration.
    pub fn config(&self) -> &PoolConfig {
        &self.config
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::PoolConfig;

    fn test_config() -> PoolConfig {
        PoolConfig::builder()
            .max_connections(5)
            .min_connections(2)
            .idle_timeout_secs(60)
            .build()
            .unwrap()
    }

    #[test]
    fn initialize_creates_min_connections() {
        let mut pool: Pool<i32> = Pool::new(test_config());
        pool.initialize();
        assert_eq!(pool.idle_count(), 2);
    }

    #[test]
    fn acquire_from_idle() {
        let mut pool: Pool<i32> = Pool::new(test_config());
        pool.initialize();
        let conn = pool.acquire();
        assert!(conn.is_some());
        assert_eq!(pool.idle_count(), 1);
        assert_eq!(pool.in_use_count(), 1);
    }

    #[test]
    fn release_returns_to_idle() {
        let mut pool: Pool<i32> = Pool::new(test_config());
        pool.initialize();
        let conn = pool.acquire().unwrap();
        assert_eq!(pool.in_use_count(), 1);
        pool.release(conn);
        assert_eq!(pool.idle_count(), 2);
        assert_eq!(pool.in_use_count(), 0);
    }

    #[test]
    fn max_connections_enforced() {
        let mut pool: Pool<i32> = Pool::new(test_config());
        pool.initialize();
        // Acquire all 5
        let mut conns = Vec::new();
        for _ in 0..5 {
            conns.push(pool.acquire().unwrap());
        }
        // 6th should fail
        assert!(pool.acquire().is_none());
        assert_eq!(pool.stats().exhausted, 1);
    }

    #[test]
    fn creates_new_when_idle_empty() {
        let config = PoolConfig::builder()
            .max_connections(10)
            .min_connections(0)
            .idle_timeout_secs(60)
            .build()
            .unwrap();
        let mut pool: Pool<i32> = Pool::new(config);
        pool.initialize();
        assert_eq!(pool.idle_count(), 0);
        let conn = pool.acquire();
        assert!(conn.is_some());
        assert_eq!(pool.stats().created, 1);
    }

    #[test]
    fn idle_eviction() {
        let config = PoolConfig::builder()
            .max_connections(10)
            .min_connections(0)
            .idle_timeout_secs(60)
            .build()
            .unwrap();
        let mut pool: Pool<i32> = Pool::new(config);
        pool.initialize();
        // Create and release a connection
        let conn = pool.acquire().unwrap();
        pool.release(conn);
        assert_eq!(pool.idle_count(), 1);
        // Advance past idle timeout
        pool.advance_time(61);
        pool.evict_idle();
        assert_eq!(pool.idle_count(), 0);
        assert_eq!(pool.stats().idle_evicted, 1);
    }

    #[test]
    fn idle_not_evicted_before_timeout() {
        let mut pool: Pool<i32> = Pool::new(test_config());
        pool.initialize();
        pool.advance_time(30); // less than 60
        pool.evict_idle();
        assert_eq!(pool.idle_count(), 2);
    }

    #[test]
    fn stats_tracking() {
        let mut pool: Pool<i32> = Pool::new(test_config());
        pool.initialize();
        let _ = pool.acquire();
        assert_eq!(pool.stats().acquired, 1);
    }

    #[test]
    fn release_stats() {
        let mut pool: Pool<i32> = Pool::new(test_config());
        pool.initialize();
        let conn = pool.acquire().unwrap();
        pool.release(conn);
        assert_eq!(pool.stats().released, 1);
    }

    #[test]
    fn maintain_min() {
        let mut pool: Pool<i32> = Pool::new(test_config());
        pool.initialize();
        assert_eq!(pool.idle_count(), 2);
        // Evict all by advancing time
        pool.advance_time(61);
        pool.evict_idle();
        assert_eq!(pool.idle_count(), 0);
        // Maintain should recreate
        pool.maintain_min();
        assert_eq!(pool.idle_count(), 2);
    }

    #[test]
    fn discard_connection() {
        let mut pool: Pool<i32> = Pool::new(test_config());
        pool.initialize();
        let _ = pool.acquire();
        pool.discard();
        assert_eq!(pool.in_use_count(), 0);
        assert_eq!(pool.stats().destroyed, 1);
    }

    #[test]
    fn reset_clears_all() {
        let mut pool: Pool<i32> = Pool::new(test_config());
        pool.initialize();
        let _ = pool.acquire();
        pool.reset();
        assert_eq!(pool.idle_count(), 0);
        assert_eq!(pool.in_use_count(), 0);
    }

    #[test]
    fn total_count() {
        let mut pool: Pool<i32> = Pool::new(test_config());
        pool.initialize();
        let _ = pool.acquire();
        assert_eq!(pool.total(), 2); // 1 idle + 1 in use
    }

    #[test]
    fn config_accessor() {
        let pool: Pool<i32> = Pool::new(test_config());
        assert_eq!(pool.config().max_connections, 5);
    }

    #[test]
    fn full_acquire_release_cycle() {
        let mut pool: Pool<i32> = Pool::new(test_config());
        pool.initialize();
        let mut conns = Vec::new();
        for _ in 0..5 {
            conns.push(pool.acquire().unwrap());
        }
        assert_eq!(pool.total(), 5);
        for c in conns {
            pool.release(c);
        }
        assert_eq!(pool.idle_count(), 5);
        assert_eq!(pool.in_use_count(), 0);
    }

    #[test]
    fn health_check_with_healthy() {
        let mut pool: Pool<i32> = Pool::new(test_config());
        pool.initialize();
        pool.health_check();
        assert_eq!(pool.idle_count(), 2); // all healthy
    }
}
