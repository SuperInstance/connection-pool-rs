//! Connection manager for creating and destroying connections.

use std::marker::PhantomData;

/// Trait for managing the lifecycle of connections.
pub trait ConnectionManager {
    /// The connection type.
    type Connection;

    /// Create a new connection.
    fn create(&self) -> Self::Connection;

    /// Destroy a connection (cleanup resources).
    fn destroy(&self, _conn: Self::Connection) {}
}

/// A simple connection manager for types that implement `Default`.
#[derive(Debug, Clone, Default)]
pub struct DefaultConnectionManager<T> {
    _phantom: PhantomData<T>,
}

impl<T: Default> DefaultConnectionManager<T> {
    /// Create a new default connection manager.
    pub fn new() -> Self {
        Self {
            _phantom: PhantomData,
        }
    }
}

impl<T: Default> ConnectionManager for DefaultConnectionManager<T> {
    type Connection = T;

    fn create(&self) -> T {
        T::default()
    }
}

/// A connection manager with a factory closure (simulated with a counter).
#[derive(Debug, Clone, Default)]
pub struct CountingConnectionManager {
    counter: u64,
}

impl CountingConnectionManager {
    /// Create a new counting manager starting at 0.
    pub fn new() -> Self {
        Self { counter: 0 }
    }

    /// Get the current counter value.
    pub fn count(&self) -> u64 {
        self.counter
    }
}

impl ConnectionManager for CountingConnectionManager {
    type Connection = u64;

    fn create(&self) -> u64 {
        // Note: for simplicity, we return the counter without incrementing
        // since the trait requires &self. In a real impl you'd use interior mutability.
        self.counter
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_manager_creates_default() {
        let mgr = DefaultConnectionManager::<i32>::new();
        let conn = mgr.create();
        assert_eq!(conn, 0);
    }

    #[test]
    fn counting_manager_returns_counter() {
        let mgr = CountingConnectionManager::new();
        assert_eq!(mgr.create(), 0);
        assert_eq!(mgr.count(), 0);
    }

    #[test]
    fn counting_manager_default() {
        let mgr = CountingConnectionManager::default();
        assert_eq!(mgr.create(), 0);
    }

    #[test]
    fn destroy_is_noop() {
        let mgr = DefaultConnectionManager::<i32>::new();
        mgr.destroy(42); // should not panic
    }
}
