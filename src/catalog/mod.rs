// fmus-missiles: Missile data catalog and registry

pub mod registry;
pub mod sample_data;

pub use registry::MissileRegistry;
pub use registry::MissileRegistryEntry;

/// Initialize the missile catalog system
pub fn init() -> crate::errors::Result<()> {
    registry::init()?;
    Ok(())
} 