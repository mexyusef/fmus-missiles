// fmus-missiles: Air-to-Air missile implementations

use crate::core::traits::{Role, GuidanceType, PropulsionType, WarheadType};
use crate::models::missile::Missile;
use crate::models::specs::MissileSpecs;
use crate::roles::{RoleSpecific, EngagementParameters};
use crate::errors::Result;

/// Air-to-Air missile implementation
pub struct AirToAirMissile;

impl AirToAirMissile {
    /// Create a default air-to-air missile
    pub fn create_default(name: &str) -> Result<Missile> {
        let specs = MissileSpecs {
            role: Role::AirToAir,
            propulsion_type: PropulsionType::Solid,
            guidance_type: GuidanceType::ActiveRadar,
            warhead_type: WarheadType::Fragmentation,
            warhead_yield: Some(22.0),
            range: 120.0,
            speed: 1200.0,
            length: 3.7,
            diameter: 0.18,
            wingspan: 0.63,
            mass: 161.0,
            min_range: Some(1.0),
            max_g: Some(40.0),
            max_altitude: Some(20000.0),
            platform_types: vec![
                "F-16".to_string(),
                "F-18".to_string(),
                "F-22".to_string(),
                "F-35".to_string(),
                "Eurofighter".to_string(),
            ],
            additional_specs: std::collections::HashMap::new(),
        };
        
        Missile::from_specs(name, specs)
    }
    
    /// Create a short-range air-to-air missile (like AIM-9)
    pub fn create_short_range(name: &str) -> Result<Missile> {
        let specs = MissileSpecs {
            role: Role::AirToAir,
            propulsion_type: PropulsionType::Solid,
            guidance_type: GuidanceType::Infrared,
            warhead_type: WarheadType::Fragmentation,
            warhead_yield: Some(9.4),
            range: 35.0,
            speed: 850.0,
            length: 2.85,
            diameter: 0.127,
            wingspan: 0.63,
            mass: 85.3,
            min_range: Some(0.6),
            max_g: Some(35.0),
            max_altitude: Some(18000.0),
            platform_types: vec![
                "F-16".to_string(),
                "F-18".to_string(),
                "F-22".to_string(),
                "A-10".to_string(),
            ],
            additional_specs: std::collections::HashMap::new(),
        };
        
        Missile::from_specs(name, specs)
    }
    
    /// Create a beyond visual range air-to-air missile (like AIM-120)
    pub fn create_bvr(name: &str) -> Result<Missile> {
        let specs = MissileSpecs {
            role: Role::AirToAir,
            propulsion_type: PropulsionType::Solid,
            guidance_type: GuidanceType::ActiveRadar,
            warhead_type: WarheadType::Fragmentation,
            warhead_yield: Some(22.0),
            range: 180.0,
            speed: 1200.0,
            length: 3.66,
            diameter: 0.178,
            wingspan: 0.53,
            mass: 161.0,
            min_range: Some(1.0),
            max_g: Some(40.0),
            max_altitude: Some(20000.0),
            platform_types: vec![
                "F-16".to_string(),
                "F-18".to_string(),
                "F-22".to_string(),
                "F-35".to_string(),
            ],
            additional_specs: std::collections::HashMap::new(),
        };
        
        Missile::from_specs(name, specs)
    }
    
    /// Get default engagement parameters for air-to-air missiles
    pub fn default_engagement_parameters() -> EngagementParameters {
        EngagementParameters {
            preferred_range: 50.0,
            max_effective_range: 120.0,
            min_engagement_range: 1.0,
            preferred_altitude: 10000.0,
            max_altitude: 20000.0,
            min_altitude: 1000.0,
            preferred_approach_angle: 0.0, // Head-on
            max_target_speed: 600.0, // ~Mach 2
            min_target_rcs: 0.1,
            pk_at_preferred_range: 0.90,
            time_to_target: 45.0,
        }
    }
}

impl RoleSpecific for AirToAirMissile {
    fn role(&self) -> Role {
        Role::AirToAir
    }
    
    fn configure_missile(&self, missile: &mut Missile) -> Result<()> {
        // Air-to-air specific configuration
        missile.set_guidance_active(true);
        missile.set_seeker_active(true);
        
        // Configure for high-G maneuvers
        missile.set_max_g_limit(40.0);
        
        // Set air-to-air specific parameters
        missile.set_terminal_guidance_range(15.0);
        missile.set_proximity_fuse_range(8.0);
        
        Ok(())
    }
    
    fn engagement_parameters(&self) -> EngagementParameters {
        Self::default_engagement_parameters()
    }
    
    fn validate_missile(&self, missile: &Missile) -> Result<()> {
        let specs = missile.specs();
        
        // Validate role
        if specs.role != Role::AirToAir {
            return Err(crate::errors::MissileError::InvalidConfiguration(
                "Missile role must be AirToAir".to_string()
            ).into());
        }
        
        // Validate guidance system
        match specs.guidance_type {
            GuidanceType::Infrared | GuidanceType::ActiveRadar | GuidanceType::SemiActiveRadar => {},
            _ => return Err(crate::errors::MissileError::InvalidConfiguration(
                "Air-to-air missiles require IR or radar guidance".to_string()
            ).into()),
        }
        
        // Validate speed (should be supersonic)
        if specs.speed < 340.0 {
            return Err(crate::errors::MissileError::InvalidConfiguration(
                "Air-to-air missiles should be supersonic".to_string()
            ).into());
        }
        
        Ok(())
    }
}

/// Specific air-to-air missile types
pub mod variants {
    use super::*;
    
    /// Create an AIM-9 Sidewinder equivalent
    pub fn aim9_sidewinder(name: &str) -> Result<Missile> {
        AirToAirMissile::create_short_range(name)
    }
    
    /// Create an AIM-120 AMRAAM equivalent
    pub fn aim120_amraam(name: &str) -> Result<Missile> {
        AirToAirMissile::create_bvr(name)
    }
    
    /// Create a Meteor equivalent (ramjet-powered)
    pub fn meteor_equivalent(name: &str) -> Result<Missile> {
        let mut specs = MissileSpecs {
            role: Role::AirToAir,
            propulsion_type: PropulsionType::Ramjet,
            guidance_type: GuidanceType::ActiveRadar,
            warhead_type: WarheadType::Fragmentation,
            warhead_yield: Some(24.0),
            range: 200.0,
            speed: 1200.0,
            length: 3.65,
            diameter: 0.178,
            wingspan: 0.32,
            mass: 185.0,
            min_range: Some(1.0),
            max_g: Some(50.0),
            max_altitude: Some(20000.0),
            platform_types: vec![
                "Eurofighter".to_string(),
                "Rafale".to_string(),
                "Gripen".to_string(),
            ],
            additional_specs: std::collections::HashMap::new(),
        };
        
        specs.additional_specs.insert("no_escape_zone".to_string(), "60km".to_string());
        specs.additional_specs.insert("datalink".to_string(), "two-way".to_string());
        
        Missile::from_specs(name, specs)
    }
}
