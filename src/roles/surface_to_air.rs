// fmus-missiles: Surface-to-Air missile implementations

use crate::core::traits::{Role, GuidanceType, PropulsionType, WarheadType};
use crate::models::missile::Missile;
use crate::models::specs::MissileSpecs;
use crate::roles::{RoleSpecific, EngagementParameters};
use crate::errors::Result;

/// Surface-to-Air missile implementation
pub struct SurfaceToAirMissile;

impl SurfaceToAirMissile {
    /// Create a default surface-to-air missile
    pub fn create_default(name: &str) -> Result<Missile> {
        let specs = MissileSpecs {
            role: Role::SurfaceToAir,
            propulsion_type: PropulsionType::Solid,
            guidance_type: GuidanceType::SemiActiveRadar,
            warhead_type: WarheadType::Fragmentation,
            length: 5.2,
            diameter: 0.34,
            wingspan: 1.2,
            mass: 590.0,
            warhead_yield: Some(60.0),
            speed: 1200.0, // ~Mach 3.5
            range: 40.0,
            min_range: Some(3.0),
            max_g: Some(25.0),
            max_altitude: Some(25000.0),
            platform_types: vec![
                "SA-2".to_string(),
                "SA-3".to_string(),
                "Patriot".to_string(),
                "S-300".to_string(),
            ],
            additional_specs: std::collections::HashMap::new(),
        };
        
        Missile::from_specs(name, specs)
    }
    
    /// Create a short-range SAM (like MANPADS)
    pub fn create_short_range(name: &str) -> Result<Missile> {
        let specs = MissileSpecs {
            role: Role::SurfaceToAir,
            propulsion_type: PropulsionType::Solid,
            guidance_type: GuidanceType::Infrared,
            warhead_type: WarheadType::Fragmentation,
            length: 1.52,
            diameter: 0.072,
            wingspan: 0.18,
            mass: 10.3,
            warhead_yield: Some(1.17),
            speed: 600.0, // ~Mach 2
            range: 6.0,
            min_range: Some(0.5),
            max_g: Some(18.0),
            max_altitude: Some(3500.0),
            platform_types: vec![
                "Stinger".to_string(),
                "Igla".to_string(),
                "Mistral".to_string(),
            ],
            additional_specs: std::collections::HashMap::new(),
        };
        
        Missile::from_specs(name, specs)
    }
    
    /// Create a long-range SAM (like S-400)
    pub fn create_long_range(name: &str) -> Result<Missile> {
        let specs = MissileSpecs {
            role: Role::SurfaceToAir,
            propulsion_type: PropulsionType::Solid,
            guidance_type: GuidanceType::ActiveRadar,
            warhead_type: WarheadType::Fragmentation,
            length: 8.4,
            diameter: 0.51,
            wingspan: 1.5,
            mass: 1800.0,
            warhead_yield: Some(180.0),
            speed: 1700.0, // ~Mach 5
            range: 400.0,
            min_range: Some(5.0),
            max_g: Some(20.0),
            max_altitude: Some(30000.0),
            platform_types: vec![
                "S-400".to_string(),
                "S-500".to_string(),
                "Patriot".to_string(),
            ],
            additional_specs: std::collections::HashMap::new(),
        };
        
        Missile::from_specs(name, specs)
    }
    
    /// Get default engagement parameters for surface-to-air missiles
    pub fn default_engagement_parameters() -> EngagementParameters {
        EngagementParameters {
            preferred_range: 25.0,
            max_effective_range: 40.0,
            min_engagement_range: 3.0,
            preferred_altitude: 8000.0,
            max_altitude: 25000.0,
            min_altitude: 50.0,
            preferred_approach_angle: 90.0, // Vertical intercept
            max_target_speed: 800.0, // Fast aircraft
            min_target_rcs: 0.1,
            pk_at_preferred_range: 0.85,
            time_to_target: 30.0,
        }
    }
}

impl RoleSpecific for SurfaceToAirMissile {
    fn role(&self) -> Role {
        Role::SurfaceToAir
    }
    
    fn configure_missile(&self, missile: &mut Missile) -> Result<()> {
        missile.set_guidance_active(true);
        missile.set_seeker_active(true);
        missile.set_max_g_limit(25.0);
        missile.set_terminal_guidance_range(20.0);
        missile.set_proximity_fuse_range(10.0);
        Ok(())
    }
    
    fn engagement_parameters(&self) -> EngagementParameters {
        Self::default_engagement_parameters()
    }
    
    fn validate_missile(&self, missile: &Missile) -> Result<()> {
        let specs = missile.specs();
        
        if specs.role != Role::SurfaceToAir {
            return Err(crate::errors::MissileError::InvalidConfiguration(
                "Missile role must be SurfaceToAir".to_string()
            ).into());
        }
        
        match specs.guidance_type {
            GuidanceType::Infrared | GuidanceType::ActiveRadar | GuidanceType::SemiActiveRadar => {},
            _ => return Err(crate::errors::MissileError::InvalidConfiguration(
                "Surface-to-air missiles require IR or radar guidance".to_string()
            ).into()),
        }
        
        Ok(())
    }
}

/// Specific surface-to-air missile types
pub mod variants {
    use super::*;
    
    /// Create a Stinger equivalent
    pub fn stinger_equivalent(name: &str) -> Result<Missile> {
        SurfaceToAirMissile::create_short_range(name)
    }
    
    /// Create a Patriot equivalent
    pub fn patriot_equivalent(name: &str) -> Result<Missile> {
        let specs = MissileSpecs {
            role: Role::SurfaceToAir,
            propulsion_type: PropulsionType::Solid,
            guidance_type: GuidanceType::SemiActiveRadar,
            warhead_type: WarheadType::Fragmentation,
            length: 5.31,
            diameter: 0.41,
            wingspan: 0.92,
            mass: 700.0,
            warhead_yield: Some(73.0),
            speed: 1700.0, // ~Mach 5
            range: 160.0,
            min_range: Some(3.0),
            max_g: Some(30.0),
            max_altitude: Some(24000.0),
            platform_types: vec!["Patriot".to_string()],
            additional_specs: std::collections::HashMap::new(),
        };
        
        Missile::from_specs(name, specs)
    }
    
    /// Create an S-400 equivalent
    pub fn s400_equivalent(name: &str) -> Result<Missile> {
        SurfaceToAirMissile::create_long_range(name)
    }
}
