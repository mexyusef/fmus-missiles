// fmus-missiles: Ballistic missile implementations

use crate::core::traits::{Role, GuidanceType, PropulsionType, WarheadType};
use crate::models::missile::Missile;
use crate::models::specs::MissileSpecs;
use crate::roles::{RoleSpecific, EngagementParameters};
use crate::errors::Result;

pub struct BallisticMissile;

impl BallisticMissile {
    pub fn create_default(name: &str) -> Result<Missile> {
        let specs = MissileSpecs {
            role: Role::Ballistic,
            propulsion_type: PropulsionType::Solid,
            guidance_type: GuidanceType::Inertial,
            warhead_type: WarheadType::Fragmentation,
            length: 11.0,
            diameter: 1.4,
            wingspan: 0.0, // No wings
            mass: 15000.0,
            warhead_yield: Some(1000.0),
            speed: 2000.0, // ~Mach 6
            range: 1500.0,

            min_range: Some(150.0),
            max_g: Some(10.0),
            max_altitude: Some(100000.0),
            platform_types: vec!["Silo".to_string(), "Mobile".to_string()],
            additional_specs: std::collections::HashMap::new(),
        };
        Missile::from_specs(name, specs)
    }
    
    pub fn create_icbm(name: &str) -> Result<Missile> {
        let specs = MissileSpecs {
            role: Role::ICBM,
            propulsion_type: PropulsionType::Liquid,
            guidance_type: GuidanceType::Inertial,
            warhead_type: WarheadType::Nuclear,
            length: 20.0,
            diameter: 2.4,
            wingspan: 0.0,
            mass: 100000.0,
            warhead_yield: Some(3000.0),
            speed: 7000.0, // ~Mach 20
            range: 15000.0,

            min_range: Some(5500.0),
            max_g: Some(5.0),
            max_altitude: Some(1200000.0),
            platform_types: vec!["Silo".to_string()],
            additional_specs: std::collections::HashMap::new(),
        };
        Missile::from_specs(name, specs)
    }
    
    pub fn default_engagement_parameters() -> EngagementParameters {
        EngagementParameters {
            preferred_range: 800.0,
            max_effective_range: 1500.0,
            min_engagement_range: 150.0,
            preferred_altitude: 50000.0,
            max_altitude: 100000.0,
            min_altitude: 20000.0,
            preferred_approach_angle: 90.0, // Ballistic trajectory
            max_target_speed: 0.0, // Fixed targets
            min_target_rcs: 100.0,
            pk_at_preferred_range: 0.90,
            time_to_target: 1200.0, // 20 minutes
        }
    }
    
    pub fn icbm_engagement_parameters() -> EngagementParameters {
        EngagementParameters {
            preferred_range: 10000.0,
            max_effective_range: 15000.0,
            min_engagement_range: 5500.0,
            preferred_altitude: 300000.0,
            max_altitude: 1200000.0,
            min_altitude: 100000.0,
            preferred_approach_angle: 90.0,
            max_target_speed: 0.0,
            min_target_rcs: 1000.0,
            pk_at_preferred_range: 0.95,
            time_to_target: 1800.0, // 30 minutes
        }
    }
}

impl RoleSpecific for BallisticMissile {
    fn role(&self) -> Role { Role::Ballistic }
    fn configure_missile(&self, missile: &mut Missile) -> Result<()> {
        missile.set_guidance_active(true);
        Ok(())
    }
    fn engagement_parameters(&self) -> EngagementParameters { Self::default_engagement_parameters() }
    fn validate_missile(&self, _missile: &Missile) -> Result<()> { Ok(()) }
}
