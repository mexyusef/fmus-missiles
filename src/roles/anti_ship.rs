// fmus-missiles: Anti-Ship missile implementations

use crate::core::traits::{Role, GuidanceType, PropulsionType, WarheadType};
use crate::models::missile::Missile;
use crate::models::specs::MissileSpecs;
use crate::roles::{RoleSpecific, EngagementParameters};
use crate::errors::Result;

pub struct AntiShipMissile;

impl AntiShipMissile {
    pub fn create_default(name: &str) -> Result<Missile> {
        let specs = MissileSpecs {
            role: Role::AntiShip,
            propulsion_type: PropulsionType::Ramjet,
            guidance_type: GuidanceType::ActiveRadar,
            warhead_type: WarheadType::ShapedCharge,
            length: 8.9,
            diameter: 0.34,
            wingspan: 1.0,
            mass: 670.0,
            warhead_yield: Some(165.0),
            speed: 850.0, // ~Mach 2.5
            range: 180.0,

            min_range: Some(5.0),
            max_g: Some(10.0),
            max_altitude: Some(15000.0),
            platform_types: vec!["Ship".to_string(), "Aircraft".to_string()],
            additional_specs: std::collections::HashMap::new(),
        };
        Missile::from_specs(name, specs)
    }
    
    pub fn default_engagement_parameters() -> EngagementParameters {
        EngagementParameters {
            preferred_range: 100.0,
            max_effective_range: 180.0,
            min_engagement_range: 5.0,
            preferred_altitude: 50.0, // Sea-skimming
            max_altitude: 15000.0,
            min_altitude: 5.0,
            preferred_approach_angle: 0.0,
            max_target_speed: 60.0,
            min_target_rcs: 100.0, // Ships are large
            pk_at_preferred_range: 0.90,
            time_to_target: 300.0,
        }
    }
}

impl RoleSpecific for AntiShipMissile {
    fn role(&self) -> Role { Role::AntiShip }
    fn configure_missile(&self, missile: &mut Missile) -> Result<()> {
        missile.set_guidance_active(true);
        missile.set_sea_skimming(true);
        Ok(())
    }
    fn engagement_parameters(&self) -> EngagementParameters { Self::default_engagement_parameters() }
    fn validate_missile(&self, _missile: &Missile) -> Result<()> { Ok(()) }
}
