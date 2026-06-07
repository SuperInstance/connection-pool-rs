//! Pool configuration.

/// Configuration for a [`Pool`](crate::Pool).
#[derive(Debug, Clone)]
pub struct PoolConfig {
    /// Maximum number of connections.
    pub max_connections: usize,
    /// Minimum number of idle connections to maintain.
    pub min_connections: usize,
    /// Seconds before an idle connection is evicted.
    pub idle_timeout_secs: u64,
    /// Seconds between health check sweeps.
    pub health_check_interval_secs: u64,
    /// Maximum lifetime of a connection in seconds (0 = unlimited).
    pub max_lifetime_secs: u64,
}

impl Default for PoolConfig {
    fn default() -> Self {
        Self {
            max_connections: 10,
            min_connections: 1,
            idle_timeout_secs: 300,
            health_check_interval_secs: 60,
            max_lifetime_secs: 0,
        }
    }
}

impl PoolConfig {
    /// Create a new configuration builder.
    pub fn builder() -> PoolConfigBuilder {
        PoolConfigBuilder(Self::default())
    }

    /// Validate the configuration.
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.max_connections == 0 {
            return Err(ConfigError::Invalid("max_connections must be > 0"));
        }
        if self.min_connections > self.max_connections {
            return Err(ConfigError::Invalid(
                "min_connections must be <= max_connections",
            ));
        }
        Ok(())
    }
}

/// Configuration error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    /// Invalid parameter.
    Invalid(&'static str),
}

impl core::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            ConfigError::Invalid(msg) => write!(f, "config error: {msg}"),
        }
    }
}

impl std::error::Error for ConfigError {}

/// Builder for [`PoolConfig`].
#[derive(Debug, Clone)]
pub struct PoolConfigBuilder(PoolConfig);

impl PoolConfigBuilder {
    /// Set max connections.
    pub fn max_connections(mut self, n: usize) -> Self {
        self.0.max_connections = n;
        self
    }

    /// Set min connections.
    pub fn min_connections(mut self, n: usize) -> Self {
        self.0.min_connections = n;
        self
    }

    /// Set idle timeout in seconds.
    pub fn idle_timeout_secs(mut self, secs: u64) -> Self {
        self.0.idle_timeout_secs = secs;
        self
    }

    /// Set health check interval.
    pub fn health_check_interval_secs(mut self, secs: u64) -> Self {
        self.0.health_check_interval_secs = secs;
        self
    }

    /// Set max connection lifetime.
    pub fn max_lifetime_secs(mut self, secs: u64) -> Self {
        self.0.max_lifetime_secs = secs;
        self
    }

    /// Build and validate.
    pub fn build(self) -> Result<PoolConfig, ConfigError> {
        self.0.validate()?;
        Ok(self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_values() {
        let c = PoolConfig::default();
        assert_eq!(c.max_connections, 10);
        assert_eq!(c.min_connections, 1);
        assert_eq!(c.idle_timeout_secs, 300);
    }

    #[test]
    fn builder_custom() {
        let c = PoolConfig::builder()
            .max_connections(20)
            .min_connections(5)
            .idle_timeout_secs(600)
            .build()
            .unwrap();
        assert_eq!(c.max_connections, 20);
        assert_eq!(c.min_connections, 5);
        assert_eq!(c.idle_timeout_secs, 600);
    }

    #[test]
    fn validate_zero_max() {
        let c = PoolConfig {
            max_connections: 0,
            ..PoolConfig::default()
        };
        assert!(c.validate().is_err());
    }

    #[test]
    fn validate_min_exceeds_max() {
        let c = PoolConfig {
            max_connections: 5,
            min_connections: 10,
            ..PoolConfig::default()
        };
        assert!(c.validate().is_err());
    }

    #[test]
    fn validate_ok() {
        assert!(PoolConfig::default().validate().is_ok());
    }

    #[test]
    fn error_display() {
        let err = ConfigError::Invalid("test");
        assert!(format!("{err}").contains("test"));
    }
}
