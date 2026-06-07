//! # connection-pool-rs
//!
//! A generic connection pool with health checks, idle timeout, and
//! min/max connection management. Pure Rust, no external dependencies.
//!
//! ## Quick Start
//!
//! ```
//! use connection_pool_rs::{Pool, PoolConfig};
//!
//! let config = PoolConfig::builder()
//!     .max_connections(10)
//!     .min_connections(2)
//!     .idle_timeout_secs(300)
//!     .build()
//!     .unwrap();
//!
//! let mut pool: Pool<i32> = Pool::new(config);
//! pool.initialize();
//!
//! let conn = pool.acquire();
//! assert!(conn.is_some());
//! pool.release(conn.unwrap());
//! ```

pub mod config;
pub mod health;
pub mod manager;
pub mod pool;
pub mod stats;

pub use config::PoolConfig;
pub use health::{HealthChecker, HealthStatus};
pub use manager::ConnectionManager;
pub use pool::Pool;
pub use stats::PoolStats;
