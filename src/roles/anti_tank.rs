// fmus-missiles: Anti-Tank missile implementations

use crate::core::traits::{Role, GuidanceType, PropulsionType, WarheadType};
use crate::models::missile::Missile;
use crate::models::specs::MissileSpecs;
use crate::roles::{RoleSpecific, EngagementParameters};
use crate::errors::Result;

pub struct AntiTankMissile;

impl AntiTankMissile {
    pub fn create_default(name: &str) -> Result<Missile> {
        let specs = MissileSpecs {
            role: Role::AntiTank,
            propulsion_type: PropulsionType::Solid,
            guidance_type: GuidanceType::Wire,
            warhead_type: WarheadType::ShapedCharge,
            length: 1.2,
            diameter: 0.15,
            wingspan: 0.4,
            mass: 22.0,
            warhead_yield: Some(5.0),
            speed: 200.0,
            range: 4.0,

            min_range: Some(0.1),
            max_g: Some(5.0),
            max_altitude: Some(100.0),
            platform_types: vec!["Infantry".to_string(), "Vehicle".to_string()],
            additional_specs: std::collections::HashMap::new(),
        };
        Missile::from_specs(name, specs)
    }
    
    pub fn default_engagement_parameters() -> EngagementParameters {
        EngagementParameters {
            preferred_range: 2.0,
            max_effective_range: 4.0,
            min_engagement_range: 0.1,
            preferred_altitude: 10.0,
            max_altitude: 100.0,
            min_altitude: 0.0,
            preferred_approach_angle: 0.0,
            max_target_speed: 30.0,
            min_target_rcs: 5.0,
            pk_at_preferred_range: 0.95,
            time_to_target: 15.0,
        }
    }
}

impl RoleSpecific for AntiTankMissile {
    fn role(&self) -> Role { Role::AntiTank }
    fn configure_missile(&self, missile: &mut Missile) -> Result<()> {
        missile.set_guidance_active(true);
        Ok(())
    }
    fn engagement_parameters(&self) -> EngagementParameters { Self::default_engagement_parameters() }
    fn validate_missile(&self, _missile: &Missile) -> Result<()> { Ok(()) }
}
