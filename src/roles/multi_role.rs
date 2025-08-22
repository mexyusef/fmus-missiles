// fmus-missiles: Multi-role missile implementations

use crate::core::traits::{Role, GuidanceType, PropulsionType, WarheadType};
use crate::models::missile::Missile;
use crate::models::specs::MissileSpecs;
use crate::roles::{RoleSpecific, EngagementParameters};
use crate::errors::Result;

pub struct MultiRoleMissile;

impl MultiRoleMissile {
    pub fn create_default(name: &str) -> Result<Missile> {
        let specs = MissileSpecs {
            role: Role::Custom("Multi-Role".to_string()),
            propulsion_type: PropulsionType::Solid,
            guidance_type: GuidanceType::MultiMode,
            warhead_type: WarheadType::Fragmentation,
            warhead_yield: Some(25.0),
            range: 100.0,
            speed: 1000.0,
            length: 3.5,
            diameter: 0.20,
            wingspan: 0.6,
            mass: 180.0,
            min_range: Some(1.0),
            max_g: Some(30.0),
            max_altitude: Some(18000.0),
            platform_types: vec!["Multi-Role Fighter".to_string()],
            additional_specs: std::collections::HashMap::new(),
        };
        Missile::from_specs(name, specs)
    }
    
    pub fn default_engagement_parameters() -> EngagementParameters {
        EngagementParameters {
            preferred_range: 50.0,
            max_effective_range: 100.0,
            min_engagement_range: 1.0,
            preferred_altitude: 8000.0,
            max_altitude: 18000.0,
            min_altitude: 100.0,
            preferred_approach_angle: 0.0,
            max_target_speed: 400.0,
            min_target_rcs: 1.0,
            pk_at_preferred_range: 0.85,
            time_to_target: 90.0,
        }
    }
}

impl RoleSpecific for MultiRoleMissile {
    fn role(&self) -> Role { Role::Custom("Multi-Role".to_string()) }
    fn configure_missile(&self, missile: &mut Missile) -> Result<()> {
        missile.set_guidance_active(true);
        missile.set_seeker_active(true);
        Ok(())
    }
    fn engagement_parameters(&self) -> EngagementParameters { Self::default_engagement_parameters() }
    fn validate_missile(&self, _missile: &Missile) -> Result<()> { Ok(()) }
}
