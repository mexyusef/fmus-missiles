// fmus-missiles: Air-to-Surface missile implementations

use crate::core::traits::{Role, GuidanceType, PropulsionType, WarheadType};
use crate::models::missile::Missile;
use crate::models::specs::MissileSpecs;
use crate::roles::{RoleSpecific, EngagementParameters};
use crate::errors::Result;

/// Air-to-Surface missile implementation
pub struct AirToSurfaceMissile;

impl AirToSurfaceMissile {
    /// Create a default air-to-surface missile
    pub fn create_default(name: &str) -> Result<Missile> {
        let specs = MissileSpecs {
            role: Role::AirToSurface,
            propulsion_type: PropulsionType::Solid,
            guidance_type: GuidanceType::GPS,
            warhead_type: WarheadType::ShapedCharge,
            warhead_yield: Some(57.0),
            range: 65.0,
            speed: 340.0,
            length: 2.49,
            diameter: 0.30,
            wingspan: 0.72,
            mass: 210.0,
            min_range: Some(3.0),
            max_g: Some(12.0),
            max_altitude: Some(12000.0),
            platform_types: vec![
                "F-16".to_string(),
                "F-18".to_string(),
                "A-10".to_string(),
                "AV-8B".to_string(),
            ],
            additional_specs: std::collections::HashMap::new(),
        };
        
        Missile::from_specs(name, specs)
    }
    
    /// Create a precision-guided munition (like Hellfire)
    pub fn create_precision_guided(name: &str) -> Result<Missile> {
        let specs = MissileSpecs {
            role: Role::AirToSurface,
            propulsion_type: PropulsionType::Solid,
            guidance_type: GuidanceType::LaserGuided,
            warhead_type: WarheadType::ShapedCharge,
            length: 1.63,
            diameter: 0.178,
            wingspan: 0.33,
            mass: 45.4,
            warhead_yield: Some(8.0),
            speed: 425.0, // ~Mach 1.3
            range: 11.0,
            min_range: Some(0.5),
            max_g: Some(15.0),
            max_altitude: Some(5000.0),
            platform_types: vec![
                "AH-64".to_string(),
                "AH-1".to_string(),
                "MQ-9".to_string(),
                "MQ-1".to_string(),
            ],
            additional_specs: std::collections::HashMap::new(),
        };
        
        Missile::from_specs(name, specs)
    }
    
    /// Create a standoff missile (like AGM-65 Maverick)
    pub fn create_standoff(name: &str) -> Result<Missile> {
        let specs = MissileSpecs {
            role: Role::AirToSurface,
            propulsion_type: PropulsionType::Solid,
            guidance_type: GuidanceType::ElectroOptical,
            warhead_type: WarheadType::ShapedCharge,
            length: 2.49,
            diameter: 0.30,
            wingspan: 0.72,
            mass: 210.0,
            warhead_yield: Some(57.0),
            speed: 340.0,
            range: 27.0,
            min_range: Some(1.2),
            max_g: Some(12.0),
            max_altitude: Some(12000.0),
            platform_types: vec![
                "F-16".to_string(),
                "F-18".to_string(),
                "A-10".to_string(),
                "AV-8B".to_string(),
            ],
            additional_specs: std::collections::HashMap::new(),
        };
        
        Missile::from_specs(name, specs)
    }
    
    /// Get default engagement parameters for air-to-surface missiles
    pub fn default_engagement_parameters() -> EngagementParameters {
        EngagementParameters {
            preferred_range: 15.0,
            max_effective_range: 65.0,
            min_engagement_range: 1.0,
            preferred_altitude: 3000.0,
            max_altitude: 12000.0,
            min_altitude: 100.0,
            preferred_approach_angle: 30.0, // Diving attack
            max_target_speed: 100.0, // Ground targets are typically slow/stationary
            min_target_rcs: 5.0, // Ground targets are typically larger
            pk_at_preferred_range: 0.95,
            time_to_target: 120.0,
        }
    }
}

impl RoleSpecific for AirToSurfaceMissile {
    fn role(&self) -> Role {
        Role::AirToSurface
    }
    
    fn configure_missile(&self, missile: &mut Missile) -> Result<()> {
        // Air-to-surface specific configuration
        missile.set_guidance_active(true);
        missile.set_seeker_active(true);
        
        // Configure for precision strikes
        missile.set_max_g_limit(12.0);
        
        // Set air-to-surface specific parameters
        missile.set_terminal_guidance_range(5.0);
        missile.set_proximity_fuse_range(3.0);
        
        // Enable terrain following if supported
        missile.set_terrain_following(true);
        
        Ok(())
    }
    
    fn engagement_parameters(&self) -> EngagementParameters {
        Self::default_engagement_parameters()
    }
    
    fn validate_missile(&self, missile: &Missile) -> Result<()> {
        let specs = missile.specs();
        
        // Validate role
        if specs.role != Role::AirToSurface {
            return Err(crate::errors::MissileError::InvalidConfiguration(
                "Missile role must be AirToSurface".to_string()
            ).into());
        }
        
        // Validate guidance system
        match specs.guidance_type {
            GuidanceType::GPS | GuidanceType::Laser | GuidanceType::ElectroOptical | 
            GuidanceType::Infrared | GuidanceType::TerrainMatching => {},
            _ => return Err(crate::errors::MissileError::InvalidConfiguration(
                "Air-to-surface missiles require precision guidance".to_string()
            ).into()),
        }
        
        // Validate warhead (should be effective against ground targets)
        match specs.warhead_type {
            WarheadType::ShapedCharge | WarheadType::Fragmentation | 
            WarheadType::Penetrator | WarheadType::Thermobaric => {},
            _ => return Err(crate::errors::MissileError::InvalidConfiguration(
                "Air-to-surface missiles require appropriate warhead type".to_string()
            ).into()),
        }
        
        Ok(())
    }
}

/// Specific air-to-surface missile types
pub mod variants {
    use super::*;
    
    /// Create an AGM-65 Maverick equivalent
    pub fn agm65_maverick(name: &str) -> Result<Missile> {
        AirToSurfaceMissile::create_standoff(name)
    }
    
    /// Create an AGM-114 Hellfire equivalent
    pub fn agm114_hellfire(name: &str) -> Result<Missile> {
        AirToSurfaceMissile::create_precision_guided(name)
    }
    
    /// Create a Brimstone equivalent (multi-mode seeker)
    pub fn brimstone_equivalent(name: &str) -> Result<Missile> {
        let mut specs = MissileSpecs {
            role: Role::AirToSurface,
            propulsion_type: PropulsionType::Solid,
            guidance_type: GuidanceType::MultiMode,
            warhead_type: WarheadType::ShapedCharge,
            warhead_yield: Some(6.3),
            range: 60.0,
            speed: 450.0, // ~Mach 1.3
            length: 1.8,
            diameter: 0.178,
            wingspan: 0.3,
            mass: 50.0,
            min_range: Some(1.5),
            max_g: Some(70.0), // High maneuverability
            max_altitude: Some(6000.0),
            platform_types: vec![
                "Tornado".to_string(),
                "Typhoon".to_string(),
                "Reaper".to_string(),
            ],
            additional_specs: std::collections::HashMap::new(),
        };
        
        specs.additional_specs.insert("seeker_modes".to_string(), "mmw_radar,semi_active_laser".to_string());
        specs.additional_specs.insert("fire_and_forget".to_string(), "true".to_string());
        
        Missile::from_specs(name, specs)
    }
    
    /// Create a JDAM equivalent (GPS-guided bomb)
    pub fn jdam_equivalent(name: &str) -> Result<Missile> {
        let specs = MissileSpecs {
            role: Role::AirToSurface,
            propulsion_type: PropulsionType::None, // Glide bomb
            guidance_type: GuidanceType::GPS,
            warhead_type: WarheadType::Fragmentation,
            warhead_yield: Some(430.0),
            range: 28.0, // Glide range from altitude
            speed: 300.0, // Terminal velocity
            length: 3.8,
            diameter: 0.46,
            wingspan: 1.6,
            mass: 1000.0,
            min_range: Some(5.0),
            max_g: Some(5.0),
            max_altitude: Some(15000.0),
            platform_types: vec![
                "F-16".to_string(),
                "F-18".to_string(),
                "F-22".to_string(),
                "B-1".to_string(),
                "B-2".to_string(),
            ],
            additional_specs: std::collections::HashMap::new(),
        };
        
        Missile::from_specs(name, specs)
    }
}
