// fmus-missiles: Prelude module that re-exports commonly used types
//
// This module provides a convenient way to import most commonly used types
// with a single import statement: `use fmus_missiles::prelude::*;`

// Core traits and types
pub use crate::core::traits::*;
pub use crate::core::target::Target;
pub use crate::core::platform::LaunchPlatform;
pub use crate::core::platform::{aircraft, ship, ground};

// Models
pub use crate::models::missile::Missile;
pub use crate::models::missile::MissileBuilder;
pub use crate::models::specs::MissileSpecs;
pub use crate::models::constraints::MissileConstraints;

// Registry and catalog
pub use crate::catalog::registry::{MissileRegistry, MissileRegistryEntry};
pub use crate::catalog::sample_data;

// Simulation
pub use crate::simulation::SimulationEngine;
pub use crate::simulation::Environment;
// pub use crate::simulation::FlightProfile;
// pub use crate::simulation::visualization::Visualization;

// Utilities
// pub use crate::utils::units::*;
pub use crate::errors::*;

// Macros
// pub use crate::core::macros::missile;