// fmus-missiles: Surface-to-Surface missile implementations

use crate::core::traits::{Role, GuidanceType, PropulsionType, WarheadType};
use crate::models::missile::Missile;
use crate::models::specs::MissileSpecs;
use crate::roles::{RoleSpecific, EngagementParameters};
use crate::errors::Result;

/// Surface-to-Surface missile implementation
pub struct SurfaceToSurfaceMissile;

impl SurfaceToSurfaceMissile {
    pub fn create_default(name: &str) -> Result<Missile> {
        let specs = MissileSpecs {
            role: Role::SurfaceToSurface,
            propulsion_type: PropulsionType::Solid,
            guidance_type: GuidanceType::GPS,
            warhead_type: WarheadType::Fragmentation,
            length: 6.2,
            diameter: 0.61,
            wingspan: 2.6,
            mass: 1500.0,
            warhead_yield: Some(450.0),
            speed: 250.0, // Subsonic
            range: 300.0,

            min_range: Some(50.0),
            max_g: Some(5.0),
            max_altitude: Some(1000.0),
            platform_types: vec!["HIMARS".to_string(), "MLRS".to_string()],
            additional_specs: std::collections::HashMap::new(),
        };
        Missile::from_specs(name, specs)
    }
    
    pub fn default_engagement_parameters() -> EngagementParameters {
        EngagementParameters {
            preferred_range: 150.0,
            max_effective_range: 300.0,
            min_engagement_range: 50.0,
            preferred_altitude: 500.0,
            max_altitude: 1000.0,
            min_altitude: 10.0,
            preferred_approach_angle: 45.0,
            max_target_speed: 50.0,
            min_target_rcs: 10.0,
            pk_at_preferred_range: 0.80,
            time_to_target: 600.0,
        }
    }
}

impl RoleSpecific for SurfaceToSurfaceMissile {
    fn role(&self) -> Role { Role::SurfaceToSurface }
    fn configure_missile(&self, missile: &mut Missile) -> Result<()> {
        missile.set_guidance_active(true);
        missile.set_terrain_following(true);
        Ok(())
    }
    fn engagement_parameters(&self) -> EngagementParameters { Self::default_engagement_parameters() }
    fn validate_missile(&self, _missile: &Missile) -> Result<()> { Ok(()) }
}
