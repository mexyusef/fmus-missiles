// fmus-missiles: Error handling module

use thiserror::Error;

/// Main error type for the fmus-missiles library
#[derive(Debug, Error)]
pub enum MissileError {
    /// Error when a missile cannot be found in the catalog
    #[error("Missile not found in catalog: {0}")]
    MissileNotFound(String),
    
    /// Error when a missile launch fails
    #[error("Missile launch failed: {0}")]
    LaunchFailure(String),
    
    /// Error when a target cannot be locked
    #[error("Target lock failed: {0}")]
    TargetLockFailure(String),
    
    /// Error when pre-launch check fails
    #[error("Pre-launch check failed: {0}")]
    PreLaunchCheckFailure(String),
    
    /// Error when a guidance system fails
    #[error("Guidance system failure: {0}")]
    GuidanceFailure(String),
    
    /// Error when a propulsion system fails
    #[error("Propulsion system failure: {0}")]
    PropulsionFailure(String),
    
    /// Error when a data link is lost
    #[error("Data link failure: {0}")]
    DataLinkFailure(String),
    
    /// Error when a simulation fails
    #[error("Simulation error: {0}")]
    SimulationError(String),
    
    /// Error when loading or saving data
    #[error("Data error: {0}")]
    DataError(String),
    
    /// Error from serialization/deserialization
    #[error("Serialization error: {0}")]
    SerializationError(String),
    
    /// General configuration error
    #[error("Configuration error: {0}")]
    ConfigurationError(String),
    
    /// Plugin-related error
    #[error("Plugin error: {0}")]
    PluginError(String),
    
    /// Platform-related error
    #[error("Platform error: {0}")]
    PlatformError(String),

    /// Invalid operation error
    #[error("Invalid operation: {0}")]
    InvalidOperation(String),

    /// Invalid configuration error
    #[error("Invalid configuration: {0}")]
    InvalidConfiguration(String),

    /// Generic error
    #[error("{0}")]
    Other(String),
}

/// Type alias for Results using MissileError
pub type Result<T> = std::result::Result<T, MissileError>;

/// Convenience trait to convert string errors to MissileError
pub trait IntoMissileError<T> {
    /// Convert self to a Result with MissileError
    fn into_missile_error(self, context: &str) -> Result<T>;
}

/// Implement for any error type that can be displayed
impl<T, E: std::fmt::Display> IntoMissileError<T> for std::result::Result<T, E> {
    fn into_missile_error(self, context: &str) -> Result<T> {
        self.map_err(|e| MissileError::Other(format!("{}: {}", context, e)))
    }
}

/// Helper functions for creating specific error types
impl MissileError {
    /// Create a new MissileNotFound error
    pub fn not_found(name: &str) -> Self {
        Self::MissileNotFound(name.to_string())
    }
    
    /// Create a new LaunchFailure error
    pub fn launch_failure(reason: &str) -> Self {
        Self::LaunchFailure(reason.to_string())
    }
    
    /// Create a new TargetLockFailure error
    pub fn target_lock_failure(reason: &str) -> Self {
        Self::TargetLockFailure(reason.to_string())
    }
    
    /// Create a new DataError error
    pub fn data_error(reason: &str) -> Self {
        Self::DataError(reason.to_string())
    }
} 