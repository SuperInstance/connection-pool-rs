//! Health checking for pooled connections.

/// Health status of a connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealthStatus {
    /// Connection is healthy and ready for use.
    Healthy,
    /// Connection is unhealthy and should be discarded.
    Unhealthy,
}

/// Trait for health-checking connections.
pub trait HealthChecker<T> {
    /// Check the health of a connection.
    fn check(&self, conn: &T) -> HealthStatus;
}

/// A health checker that always reports healthy.
#[derive(Debug, Clone, Default)]
pub struct AlwaysHealthy;

impl<T> HealthChecker<T> for AlwaysHealthy {
    fn check(&self, _conn: &T) -> HealthStatus {
        HealthStatus::Healthy
    }
}

/// A health checker that always reports unhealthy.
#[derive(Debug, Clone, Default)]
pub struct AlwaysUnhealthy;

impl<T> HealthChecker<T> for AlwaysUnhealthy {
    fn check(&self, _conn: &T) -> HealthStatus {
        HealthStatus::Unhealthy
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn always_healthy_check() {
        let checker = AlwaysHealthy;
        assert_eq!(checker.check(&42), HealthStatus::Healthy);
    }

    #[test]
    fn always_unhealthy_check() {
        let checker = AlwaysUnhealthy;
        assert_eq!(checker.check(&42), HealthStatus::Unhealthy);
    }

    #[test]
    fn health_status_equality() {
        assert_eq!(HealthStatus::Healthy, HealthStatus::Healthy);
        assert_ne!(HealthStatus::Healthy, HealthStatus::Unhealthy);
    }
}
