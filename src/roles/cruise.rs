// fmus-missiles: Cruise missile implementations

use crate::core::traits::{Role, GuidanceType, PropulsionType, WarheadType};
use crate::models::missile::Missile;
use crate::models::specs::MissileSpecs;
use crate::roles::{RoleSpecific, EngagementParameters};
use crate::errors::Result;

pub struct CruiseMissile;

impl CruiseMissile {
    pub fn create_default(name: &str) -> Result<Missile> {
        let specs = MissileSpecs {
            role: Role::Cruise,
            propulsion_type: PropulsionType::Turbofan,
            guidance_type: GuidanceType::GPS,
            warhead_type: WarheadType::Fragmentation,
            length: 6.25,
            diameter: 0.52,
            wingspan: 2.67,
            mass: 1315.0,
            warhead_yield: Some(450.0),
            speed: 250.0, // Subsonic
            range: 1600.0,

            min_range: Some(50.0),
            max_g: Some(3.0),
            max_altitude: Some(15000.0),
            platform_types: vec!["Ship".to_string(), "Submarine".to_string(), "Aircraft".to_string()],
            additional_specs: std::collections::HashMap::new(),
        };
        Missile::from_specs(name, specs)
    }
    
    pub fn default_engagement_parameters() -> EngagementParameters {
        EngagementParameters {
            preferred_range: 800.0,
            max_effective_range: 1600.0,
            min_engagement_range: 50.0,
            preferred_altitude: 100.0, // Terrain following
            max_altitude: 15000.0,
            min_altitude: 30.0,
            preferred_approach_angle: 0.0,
            max_target_speed: 0.0, // Fixed targets
            min_target_rcs: 50.0,
            pk_at_preferred_range: 0.95,
            time_to_target: 3600.0, // 1 hour
        }
    }
}

impl RoleSpecific for CruiseMissile {
    fn role(&self) -> Role { Role::Cruise }
    fn configure_missile(&self, missile: &mut Missile) -> Result<()> {
        missile.set_guidance_active(true);
        missile.set_terrain_following(true);
        Ok(())
    }
    fn engagement_parameters(&self) -> EngagementParameters { Self::default_engagement_parameters() }
    fn validate_missile(&self, _missile: &Missile) -> Result<()> { Ok(()) }
}
