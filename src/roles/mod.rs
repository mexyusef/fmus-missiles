// fmus-missiles: Mission-specific missile implementations

pub mod air_to_air;
pub mod air_to_surface;
pub mod surface_to_air;
pub mod surface_to_surface;
pub mod anti_ship;
pub mod anti_tank;
pub mod anti_ballistic;
pub mod cruise;
pub mod ballistic;
pub mod hypersonic;
pub mod anti_radiation;
pub mod multi_role;

// Re-export role implementations
pub use self::air_to_air::*;
pub use self::air_to_surface::*;
pub use self::surface_to_air::*;
pub use self::surface_to_surface::*;
pub use self::anti_ship::*;
pub use self::anti_tank::*;
pub use self::anti_ballistic::*;
pub use self::cruise::*;
pub use self::ballistic::*;
pub use self::hypersonic::*;
pub use self::anti_radiation::*;
pub use self::multi_role::*;

use crate::core::traits::Role;
use crate::models::missile::Missile;
use crate::errors::Result;

/// Trait for role-specific missile behavior
pub trait RoleSpecific {
    /// Get the role this implementation supports
    fn role(&self) -> Role;
    
    /// Apply role-specific configuration to a missile
    fn configure_missile(&self, missile: &mut Missile) -> Result<()>;
    
    /// Get role-specific engagement parameters
    fn engagement_parameters(&self) -> EngagementParameters;
    
    /// Validate if a missile is suitable for this role
    fn validate_missile(&self, missile: &Missile) -> Result<()>;
}

/// Parameters specific to engagement scenarios for different roles
#[derive(Debug, Clone)]
pub struct EngagementParameters {
    /// Preferred engagement range in kilometers
    pub preferred_range: f64,
    
    /// Maximum effective range in kilometers
    pub max_effective_range: f64,
    
    /// Minimum engagement range in kilometers
    pub min_engagement_range: f64,
    
    /// Preferred engagement altitude in meters
    pub preferred_altitude: f64,
    
    /// Maximum engagement altitude in meters
    pub max_altitude: f64,
    
    /// Minimum engagement altitude in meters
    pub min_altitude: f64,
    
    /// Preferred target approach angle in degrees
    pub preferred_approach_angle: f64,
    
    /// Maximum target speed for effective engagement (m/s)
    pub max_target_speed: f64,
    
    /// Minimum target size (RCS in m²)
    pub min_target_rcs: f64,
    
    /// Probability of kill at preferred range
    pub pk_at_preferred_range: f64,
    
    /// Time to target at preferred range (seconds)
    pub time_to_target: f64,
}

impl Default for EngagementParameters {
    fn default() -> Self {
        Self {
            preferred_range: 20.0,
            max_effective_range: 50.0,
            min_engagement_range: 1.0,
            preferred_altitude: 5000.0,
            max_altitude: 15000.0,
            min_altitude: 100.0,
            preferred_approach_angle: 0.0,
            max_target_speed: 600.0,
            min_target_rcs: 1.0,
            pk_at_preferred_range: 0.85,
            time_to_target: 60.0,
        }
    }
}

/// Factory for creating role-specific missile configurations
pub struct RoleFactory;

impl RoleFactory {
    /// Create a missile optimized for the specified role
    pub fn create_for_role(role: Role, name: &str) -> Result<Missile> {
        match role {
            Role::AirToAir => air_to_air::AirToAirMissile::create_default(name),
            Role::AirToSurface => air_to_surface::AirToSurfaceMissile::create_default(name),
            Role::SurfaceToAir => surface_to_air::SurfaceToAirMissile::create_default(name),
            Role::SurfaceToSurface => surface_to_surface::SurfaceToSurfaceMissile::create_default(name),
            Role::AntiShip => anti_ship::AntiShipMissile::create_default(name),
            Role::AntiTank => anti_tank::AntiTankMissile::create_default(name),
            Role::AntiBallistic => anti_ballistic::AntiBallisticMissile::create_default(name),
            Role::Cruise => cruise::CruiseMissile::create_default(name),
            Role::Ballistic => ballistic::BallisticMissile::create_default(name),
            Role::Hypersonic => hypersonic::HypersonicMissile::create_default(name),
            Role::AntiRadiation => anti_radiation::AntiRadiationMissile::create_default(name),
            Role::ICBM => ballistic::BallisticMissile::create_icbm(name),
            Role::Custom(_) => multi_role::MultiRoleMissile::create_default(name),
            Role::AirToGround => air_to_surface::AirToSurfaceMissile::create_default(name),
        }
    }
    
    /// Get engagement parameters for a specific role
    pub fn engagement_parameters_for_role(role: Role) -> EngagementParameters {
        match role {
            Role::AirToAir => air_to_air::AirToAirMissile::default_engagement_parameters(),
            Role::AirToSurface => air_to_surface::AirToSurfaceMissile::default_engagement_parameters(),
            Role::SurfaceToAir => surface_to_air::SurfaceToAirMissile::default_engagement_parameters(),
            Role::SurfaceToSurface => surface_to_surface::SurfaceToSurfaceMissile::default_engagement_parameters(),
            Role::AntiShip => anti_ship::AntiShipMissile::default_engagement_parameters(),
            Role::AntiTank => anti_tank::AntiTankMissile::default_engagement_parameters(),
            Role::AntiBallistic => anti_ballistic::AntiBallisticMissile::default_engagement_parameters(),
            Role::Cruise => cruise::CruiseMissile::default_engagement_parameters(),
            Role::Ballistic => ballistic::BallisticMissile::default_engagement_parameters(),
            Role::Hypersonic => hypersonic::HypersonicMissile::default_engagement_parameters(),
            Role::AntiRadiation => anti_radiation::AntiRadiationMissile::default_engagement_parameters(),
            Role::ICBM => ballistic::BallisticMissile::icbm_engagement_parameters(),
            Role::Custom(_) => EngagementParameters::default(),
            Role::AirToGround => EngagementParameters::default(),
        }
    }
}
