// fmus-missiles: Core traits module defining primary abstractions

use crate::errors::Result;
use crate::core::target::Target;
use crate::core::platform::LaunchPlatform;
use chrono::{DateTime, Utc};
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};
use std::fmt::Debug;

/// Defines the role/purpose of a missile system
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Role {
    /// Air-to-Air Missile
    AirToAir,
    
    /// Air-to-Surface Missile
    AirToSurface,
    
    /// Surface-to-Air Missile
    SurfaceToAir,
    
    /// Surface-to-Surface Missile
    SurfaceToSurface,
    
    /// Anti-Ship Missile
    AntiShip,
    
    /// Anti-Tank Guided Missile
    AntiTank,
    
    /// Anti-Ballistic Missile
    AntiBallistic,
    
    /// Cruise Missile
    Cruise,
    
    /// Ballistic Missile
    Ballistic,
    
    /// Hypersonic Glide Vehicle
    Hypersonic,
    
    /// Anti-Radiation Missile
    AntiRadiation,
    
    /// Intercontinental Ballistic Missile
    ICBM,

    /// Air-to-Ground Missile
    AirToGround,

    /// Other/Custom role
    Custom(String),
}

/// Defines the guidance method used by a missile
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GuidanceType {
    /// Infrared guidance (heat-seeking)
    Infrared,
    
    /// Active radar guidance (missile has own radar)
    ActiveRadar,
    
    /// Semi-active radar guidance (illumination from platform)
    SemiActiveRadar,
    
    /// Command guidance (external control)
    Command,
    
    /// Inertial guidance (internal navigation)
    Inertial,
    
    /// GPS/satellite guidance
    GPS,
    
    /// Terrain matching guidance
    TerrainMatching,
    
    /// Electro-optical guidance
    ElectroOptical,
    
    /// Laser guidance (follows laser illumination)
    Laser,
    
    /// Wire guidance (physical connection)
    Wire,
    
    /// Acoustic guidance (sound-based)
    Acoustic,
    
    /// Multi-mode guidance (combination)
    MultiMode,

    /// Infrared homing
    InfraredHoming,

    /// Laser guided
    LaserGuided,

    /// Satellite navigation
    SatelliteNavigation,

    /// Passive guidance
    Passive,

    /// Other/Custom guidance type
    Custom(String),
}

/// Defines the propulsion system of a missile
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PropulsionType {
    /// Solid rocket motor
    Solid,
    
    /// Liquid rocket motor
    Liquid,
    
    /// Hybrid rocket motor
    Hybrid,
    
    /// Ramjet engine
    Ramjet,
    
    /// Scramjet engine
    Scramjet,
    
    /// Turbojet engine
    Turbojet,
    
    /// Multi-stage propulsion
    MultiStage,

    /// Solid fuel rocket
    SolidFuel,

    /// Turbofan engine
    Turbofan,

    /// Turbojet cruise engine
    TurbojetCruise,

    /// No propulsion
    None,

    /// Other/Custom propulsion type
    Custom(String),
}

/// Defines the warhead type of a missile
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WarheadType {
    /// Fragmentation warhead
    Fragmentation,
    
    /// Shaped charge warhead
    ShapedCharge,
    
    /// High explosive warhead
    HighExplosive,
    
    /// Thermobaric warhead
    Thermobaric,
    
    /// Nuclear warhead
    Nuclear,
    
    /// EMP (Electromagnetic Pulse) warhead
    EMP,
    
    /// Submunition dispenser
    Submunition,
    
    /// Kinetic kill vehicle (no explosive)
    Kinetic,
    
    /// Penetrator warhead
    Penetrator,

    /// Fragmentation high explosive
    FragmentationHE,

    /// Armor piercing
    ArmorPiercing,

    /// Other/Custom warhead type
    Custom(String),
}

/// Status of a missile
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MissileStatus {
    /// Ready for launch
    Ready,
    
    /// In storage
    Stored,
    
    /// In maintenance
    InMaintenance,
    
    /// Active/in flight
    Active,
    
    /// Locked onto target
    TargetLocked,
    
    /// Target hit
    TargetHit,
    
    /// Self-destructed
    SelfDestructed,
    
    /// Launch failed
    LaunchFailed,
    
    /// Guidance failed
    GuidanceFailed,
    
    /// Missed target
    Missed,
    
    /// Neutralized by countermeasures
    Neutralized,

    /// Detonated
    Detonated,

    /// Unknown status
    Unknown,
}

/// Core trait for anything that can be guided
pub trait Guided: Debug {
    /// The type of guidance system
    fn guidance_type(&self) -> GuidanceType;
    
    /// Attempt to lock onto a target
    fn lock_target(&mut self, target: &Target) -> Result<()>;
    
    /// Check if target is currently locked
    fn has_target_lock(&self) -> bool;
    
    /// Update guidance based on current conditions
    fn update_guidance(&mut self, delta_time: f64) -> Result<()>;
    
    /// Get the maximum range of the guidance system
    fn max_guidance_range(&self) -> f64;
}

/// Core trait for anything with propulsion
pub trait Propelled: Debug {
    /// The type of propulsion system
    fn propulsion_type(&self) -> PropulsionType;
    
    /// Current thrust in newtons
    fn current_thrust(&self) -> f64;
    
    /// Maximum possible thrust in newtons
    fn max_thrust(&self) -> f64;
    
    /// Get the remaining burn time in seconds
    fn remaining_burn_time(&self) -> f64;
    
    /// Update propulsion system state
    fn update_propulsion(&mut self, delta_time: f64) -> Result<()>;
    
    /// Check if propulsion is active
    fn is_propulsion_active(&self) -> bool;
    
    /// Activate propulsion system
    fn activate_propulsion(&mut self) -> Result<()>;
    
    /// Deactivate propulsion system
    fn deactivate_propulsion(&mut self) -> Result<()>;
}

/// Core trait for anything with a warhead
pub trait Armed: Debug {
    /// The type of warhead
    fn warhead_type(&self) -> WarheadType;
    
    /// Warhead yield/power in equivalent kg of TNT
    fn warhead_yield(&self) -> f64;
    
    /// Effective blast radius in meters
    fn effective_radius(&self) -> f64;
    
    /// Arm the warhead
    fn arm(&mut self) -> Result<()>;
    
    /// Disarm the warhead
    fn disarm(&mut self) -> Result<()>;
    
    /// Check if the warhead is armed
    fn is_armed(&self) -> bool;
    
    /// Detonate the warhead
    fn detonate(&mut self) -> Result<()>;
}

/// Core trait for any launchable system
pub trait Launchable: Debug {
    /// Set the launch platform
    fn set_platform(&mut self, platform: LaunchPlatform) -> Result<()>;
    
    /// Get the current launch platform
    fn platform(&self) -> Option<&LaunchPlatform>;
    
    /// Check if the system is ready for launch
    fn is_ready_for_launch(&self) -> bool;
    
    /// Perform pre-launch checks
    fn pre_launch_check(&mut self) -> Result<()>;
    
    /// Launch the system
    fn launch(&mut self) -> Result<()>;
    
    /// Get the time of launch
    fn launch_time(&self) -> Option<DateTime<Utc>>;
}

/// Core trait for systems with telemetry
pub trait Telemetry: Debug {
    /// Get the current position in 3D space (meters)
    fn position(&self) -> Vector3<f64>;
    
    /// Get the current velocity in 3D space (meters/second)
    fn velocity(&self) -> Vector3<f64>;
    
    /// Get the current acceleration in 3D space (meters/second²)
    fn acceleration(&self) -> Vector3<f64>;
    
    /// Get the current orientation (heading, pitch, roll)
    fn orientation(&self) -> Vector3<f64>;
    
    /// Get the current angular velocity (degrees/second)
    fn angular_velocity(&self) -> Vector3<f64>;
    
    /// Get the current altitude in meters
    fn altitude(&self) -> f64;
    
    /// Get the current speed in meters/second
    fn speed(&self) -> f64;
    
    /// Get the distance to the target in meters
    fn distance_to_target(&self) -> Option<f64>;
    
    /// Update telemetry based on elapsed time
    fn update_telemetry(&mut self, delta_time: f64) -> Result<()>;
}

/// Core trait for a complete missile system combining other traits
pub trait MissileSystem: Guided + Propelled + Armed + Launchable + Telemetry {
    /// Get the unique identifier for this missile
    fn id(&self) -> &str;
    
    /// Get the friendly name of this missile
    fn name(&self) -> &str;
    
    /// Get the role/mission type of this missile
    fn role(&self) -> Role;
    
    /// Get the current status of this missile
    fn status(&self) -> MissileStatus;
    
    /// Set the status of this missile
    fn set_status(&mut self, status: MissileStatus);
    
    /// Get the maximum range in kilometers
    fn max_range(&self) -> f64;
    
    /// Get the minimum range in kilometers
    fn min_range(&self) -> f64;
    
    /// Check if the missile is active/in-flight
    fn is_active(&self) -> bool;
    
    /// Check if the missile has hit its target
    fn has_hit_target(&self) -> bool;
    
    /// Check if the missile has been neutralized
    fn is_neutralized(&self) -> bool;
    
    /// Assess damage to target (0.0-1.0 scale)
    fn assess_damage(&self) -> f64;
    
    /// Get the reason for neutralization, if applicable
    fn neutralization_cause(&self) -> Option<String>;
    
    /// Update the complete missile system for the given time step
    fn update(&mut self, delta_time: f64) -> Result<()>;
} 