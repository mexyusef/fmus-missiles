// fmus-missiles: Anti-Ballistic missile implementations

use crate::core::traits::{Role, GuidanceType, PropulsionType, WarheadType};
use crate::models::missile::Missile;
use crate::models::specs::MissileSpecs;
use crate::roles::{RoleSpecific, EngagementParameters};
use crate::errors::Result;

pub struct AntiBallisticMissile;

impl AntiBallisticMissile {
    pub fn create_default(name: &str) -> Result<Missile> {
        let specs = MissileSpecs {
            role: Role::AntiBallistic,
            propulsion_type: PropulsionType::Solid,
            guidance_type: GuidanceType::ActiveRadar,
            warhead_type: WarheadType::Kinetic,
            length: 6.5,
            diameter: 0.34,
            wingspan: 1.0,
            mass: 1500.0,
            warhead_yield: Some(64.0),
            speed: 1500.0, // ~Mach 4.5
            range: 200.0,

            min_range: Some(10.0),
            max_g: Some(35.0),
            max_altitude: Some(160000.0), // Exoatmospheric
            platform_types: vec!["THAAD".to_string(), "SM-3".to_string()],
            additional_specs: std::collections::HashMap::new(),
        };
        Missile::from_specs(name, specs)
    }
    
    pub fn default_engagement_parameters() -> EngagementParameters {
        EngagementParameters {
            preferred_range: 100.0,
            max_effective_range: 200.0,
            min_engagement_range: 10.0,
            preferred_altitude: 80000.0,
            max_altitude: 160000.0,
            min_altitude: 40000.0,
            preferred_approach_angle: 180.0, // Head-on
            max_target_speed: 2000.0, // Ballistic missiles are very fast
            min_target_rcs: 0.1,
            pk_at_preferred_range: 0.85,
            time_to_target: 60.0,
        }
    }
}

impl RoleSpecific for AntiBallisticMissile {
    fn role(&self) -> Role { Role::AntiBallistic }
    fn configure_missile(&self, missile: &mut Missile) -> Result<()> {
        missile.set_guidance_active(true);
        missile.set_max_g_limit(35.0);
        Ok(())
    }
    fn engagement_parameters(&self) -> EngagementParameters { Self::default_engagement_parameters() }
    fn validate_missile(&self, _missile: &Missile) -> Result<()> { Ok(()) }
}
