// fmus-missiles: A comprehensive missile modeling and simulation library
//
// Main library entry point

// Re-export commonly used types
pub use crate::core::*;
pub use crate::models::missile::Missile;
pub use crate::catalog::registry::{MissileRegistry, MissileRegistryEntry};

// Main modules
pub mod core;
pub mod models;
pub mod catalog;
pub mod errors;
pub mod config;
pub mod plugins;
pub mod prelude;

// Conditional modules based on features
#[cfg(feature = "simulation")]
pub mod simulation;

#[cfg(feature = "simulation")]
pub use crate::simulation::SimulationEngine;

// Additional modules to be implemented
pub mod roles;
pub mod systems;
// pub mod platforms;
// pub mod countermeasures;
// pub mod maintenance;
// pub mod integration;
// pub mod utils;

// API module with public interfaces
// pub mod api;

// Version information
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const AUTHORS: &str = env!("CARGO_PKG_AUTHORS");

/// Initialize the library
pub fn init() -> errors::Result<()> {
    // Initialize configuration
    config::init(config::Config::default())?;
    
    // Initialize catalog with missile data
    catalog::init()?;
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn it_works() {
        let result = 2 + 2;
        assert_eq!(result, 4);
    }
}
