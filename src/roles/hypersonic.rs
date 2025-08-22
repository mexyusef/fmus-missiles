// fmus-missiles: Hypersonic missile implementations

use crate::core::traits::{Role, GuidanceType, PropulsionType, WarheadType};
use crate::models::missile::Missile;
use crate::models::specs::MissileSpecs;
use crate::roles::{RoleSpecific, EngagementParameters};
use crate::errors::Result;

pub struct HypersonicMissile;

impl HypersonicMissile {
    pub fn create_default(name: &str) -> Result<Missile> {
        let specs = MissileSpecs {
            role: Role::Hypersonic,
            propulsion_type: PropulsionType::Scramjet,
            guidance_type: GuidanceType::GPS,
            warhead_type: WarheadType::Kinetic,
            length: 8.5,
            diameter: 0.86,
            wingspan: 2.0,
            mass: 2300.0,
            warhead_yield: Some(180.0),
            speed: 1700.0, // ~Mach 5+
            range: 2000.0,

            min_range: Some(100.0),
            max_g: Some(20.0),
            max_altitude: Some(30000.0),
            platform_types: vec!["Aircraft".to_string(), "Ship".to_string()],
            additional_specs: std::collections::HashMap::new(),
        };
        Missile::from_specs(name, specs)
    }
    
    pub fn default_engagement_parameters() -> EngagementParameters {
        EngagementParameters {
            preferred_range: 1000.0,
            max_effective_range: 2000.0,
            min_engagement_range: 100.0,
            preferred_altitude: 25000.0,
            max_altitude: 30000.0,
            min_altitude: 15000.0,
            preferred_approach_angle: 15.0, // Shallow dive
            max_target_speed: 100.0,
            min_target_rcs: 10.0,
            pk_at_preferred_range: 0.95,
            time_to_target: 600.0, // 10 minutes
        }
    }
}

impl RoleSpecific for HypersonicMissile {
    fn role(&self) -> Role { Role::Hypersonic }
    fn configure_missile(&self, missile: &mut Missile) -> Result<()> {
        missile.set_guidance_active(true);
        missile.set_max_g_limit(20.0);
        Ok(())
    }
    fn engagement_parameters(&self) -> EngagementParameters { Self::default_engagement_parameters() }
    fn validate_missile(&self, _missile: &Missile) -> Result<()> { Ok(()) }
}
