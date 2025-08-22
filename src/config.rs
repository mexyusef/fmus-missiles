// fmus-missiles: Configuration management

use serde::{Serialize, Deserialize};
use std::path::{Path, PathBuf};
use std::fs;
use crate::errors::{Result, MissileError};

/// Global configuration for the fmus-missiles library
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Path to the missile catalog data
    pub catalog_path: PathBuf,
    
    /// Whether to load all missile data at startup
    pub preload_catalog: bool,
    
    /// Log level for the library
    pub log_level: LogLevel,
    
    /// Simulation configuration
    pub simulation: SimulationConfig,
    
    /// Whether to enable experimental features
    pub enable_experimental: bool,
    
    /// Paths for plugin loading
    pub plugin_paths: Vec<PathBuf>,
}

/// Log levels for the library
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LogLevel {
    /// Critical errors only
    Error,
    
    /// Warnings and errors
    Warning,
    
    /// Informational messages, warnings, and errors
    Info,
    
    /// Debug information, informational messages, warnings, and errors
    Debug,
    
    /// Trace-level logging (very verbose)
    Trace,
}

/// Simulation configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationConfig {
    /// Default time step in seconds
    pub default_time_step: f64,
    
    /// Whether to use high-precision physics (more CPU intensive)
    pub high_precision: bool,
    
    /// Whether to account for atmospheric effects
    pub atmospheric_effects: bool,
    
    /// Whether to model terrain effects
    pub terrain_effects: bool,
    
    /// Whether to use multi-threading for simulation
    pub multi_threaded: bool,
    
    /// Maximum number of threads to use for simulation
    pub max_threads: usize,
    
    /// Whether to cache simulation results
    pub cache_results: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            catalog_path: PathBuf::from("data/missiles"),
            preload_catalog: false,
            log_level: LogLevel::Info,
            simulation: SimulationConfig::default(),
            enable_experimental: false,
            plugin_paths: vec![PathBuf::from("plugins")],
        }
    }
}

impl Default for SimulationConfig {
    fn default() -> Self {
        Self {
            default_time_step: 0.1,
            high_precision: false,
            atmospheric_effects: true,
            terrain_effects: false,
            multi_threaded: true,
            max_threads: num_cpus::get().max(1),
            cache_results: true,
        }
    }
}

impl Config {
    /// Load configuration from a file
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let content = fs::read_to_string(path)
            .map_err(|e| MissileError::ConfigurationError(format!("Failed to read config file: {}", e)))?;
        
        serde_json::from_str(&content)
            .map_err(|e| MissileError::ConfigurationError(format!("Failed to parse config file: {}", e)))
    }
    
    /// Save configuration to a file
    pub fn save<P: AsRef<Path>>(&self, path: P) -> Result<()> {
        let content = serde_json::to_string_pretty(self)
            .map_err(|e| MissileError::ConfigurationError(format!("Failed to serialize config: {}", e)))?;
        
        fs::write(path, content)
            .map_err(|e| MissileError::ConfigurationError(format!("Failed to write config file: {}", e)))
    }
    
    /// Get the global configuration instance
    pub fn global() -> &'static Self {
        &GLOBAL_CONFIG
    }
}

// Global configuration instance
lazy_static::lazy_static! {
    static ref GLOBAL_CONFIG: Config = Config::default();
}

/// Initialize the library with custom configuration
pub fn init(config: Config) -> Result<()> {
    // In a real implementation, we'd set the global config here
    // Since we're using a static for simplicity, this is just a placeholder
    Ok(())
} 