// fmus-missiles: Anti-Radiation missile implementations

use crate::core::traits::{Role, GuidanceType, PropulsionType, WarheadType};
use crate::models::missile::Missile;
use crate::models::specs::MissileSpecs;
use crate::roles::{RoleSpecific, EngagementParameters};
use crate::errors::Result;

pub struct AntiRadiationMissile;

impl AntiRadiationMissile {
    pub fn create_default(name: &str) -> Result<Missile> {
        let specs = MissileSpecs {
            role: Role::AntiRadiation,
            propulsion_type: PropulsionType::Solid,
            guidance_type: GuidanceType::Passive,
            warhead_type: WarheadType::Fragmentation,
            length: 4.17,
            diameter: 0.25,
            wingspan: 1.13,
            mass: 360.0,
            warhead_yield: Some(66.0),
            speed: 680.0, // ~Mach 2
            range: 150.0,

            min_range: Some(1.0),
            max_g: Some(15.0),
            max_altitude: Some(15000.0),
            platform_types: vec!["F-16".to_string(), "F-18".to_string(), "EA-18G".to_string()],
            additional_specs: std::collections::HashMap::new(),
        };
        Missile::from_specs(name, specs)
    }
    
    pub fn default_engagement_parameters() -> EngagementParameters {
        EngagementParameters {
            preferred_range: 80.0,
            max_effective_range: 150.0,
            min_engagement_range: 1.0,
            preferred_altitude: 8000.0,
            max_altitude: 15000.0,
            min_altitude: 100.0,
            preferred_approach_angle: 0.0,
            max_target_speed: 0.0, // Radar sites are stationary
            min_target_rcs: 50.0, // Radar antennas are large
            pk_at_preferred_range: 0.90,
            time_to_target: 180.0,
        }
    }
}

impl RoleSpecific for AntiRadiationMissile {
    fn role(&self) -> Role { Role::AntiRadiation }
    fn configure_missile(&self, missile: &mut Missile) -> Result<()> {
        missile.set_guidance_active(true);
        missile.set_passive_seeker(true);
        Ok(())
    }
    fn engagement_parameters(&self) -> EngagementParameters { Self::default_engagement_parameters() }
    fn validate_missile(&self, _missile: &Missile) -> Result<()> { Ok(()) }
}
