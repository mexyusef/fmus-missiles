// fmus-missiles: Target module defining potential missile targets

use nalgebra::Vector3;
use serde::{Serialize, Deserialize};
use std::fmt;
use uuid::Uuid;

/// Types of targets that missiles can engage
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TargetType {
    /// Aircraft (fixed-wing or rotary)
    Aircraft,
    
    /// Ground vehicle (tank, APC, etc.)
    GroundVehicle,
    
    /// Naval vessel (ship, submarine, etc.)
    NavalVessel,
    
    /// Fixed installation (building, bunker, etc.)
    FixedInstallation,
    
    /// Radar or communications site
    RadarSite,
    
    /// Area target (general area without specific point)
    Area,
    
    /// Another missile
    Missile,
    
    /// Airborne radar or early warning system
    AirborneRadar,
    
    /// Drone or UAV
    Drone,
    
    /// Custom target type
    Custom(String),
}

/// Target signature characteristics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TargetSignature {
    /// Radar cross-section (m²)
    pub radar_cross_section: f64,
    
    /// Infrared signature (arbitrary units)
    pub infrared_signature: f64,
    
    /// Visual signature (arbitrary units)
    pub visual_signature: f64,
    
    /// Acoustic signature (arbitrary units)
    pub acoustic_signature: f64,
    
    /// Electronic emissions signature (arbitrary units)
    pub electronic_signature: f64,
}

impl Default for TargetSignature {
    fn default() -> Self {
        Self {
            radar_cross_section: 1.0,
            infrared_signature: 1.0,
            visual_signature: 1.0,
            acoustic_signature: 1.0,
            electronic_signature: 1.0,
        }
    }
}

/// Representation of a potential missile target
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Target {
    /// Unique identifier for this target
    id: String,
    
    /// Name/designation of the target
    name: String,
    
    /// Type of target
    target_type: TargetType,
    
    /// Position in 3D space (meters)
    position: Vector3<f64>,
    
    /// Velocity in 3D space (meters/second)
    velocity: Vector3<f64>,
    
    /// Signature characteristics
    signature: TargetSignature,
    
    /// Whether the target is currently active/valid
    active: bool,
    
    /// Priority of the target (higher = more important)
    priority: u32,
}

impl Target {
    /// Create a new target with the given name and type
    pub fn new<S: Into<String>>(name: S, target_type: TargetType) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: name.into(),
            target_type,
            position: Vector3::zeros(),
            velocity: Vector3::zeros(),
            signature: TargetSignature::default(),
            active: true,
            priority: 1,
        }
    }
    
    /// Create a new aircraft target
    pub fn aircraft<S: Into<String>>(name: S) -> Self {
        Self::new(name, TargetType::Aircraft)
    }
    
    /// Create a new ground vehicle target
    pub fn ground_vehicle<S: Into<String>>(name: S) -> Self {
        Self::new(name, TargetType::GroundVehicle)
    }
    
    /// Create a new naval vessel target
    pub fn naval_vessel<S: Into<String>>(name: S) -> Self {
        Self::new(name, TargetType::NavalVessel)
    }
    
    /// Create a new fixed installation target
    pub fn fixed<S: Into<String>>(name: S) -> Self {
        Self::new(name, TargetType::FixedInstallation)
    }
    
    /// Create a new radar site target
    pub fn radar<S: Into<String>>(name: S) -> Self {
        Self::new(name, TargetType::RadarSite)
    }
    
    /// Create a new area target
    pub fn area<S: Into<String>>(name: S) -> Self {
        Self::new(name, TargetType::Area)
    }
    
    /// Set the position of the target
    pub fn at_position(mut self, position: Vector3<f64>) -> Self {
        self.position = position;
        self
    }
    
    /// Set the position of the target using components
    pub fn at(mut self, x: f64, y: f64, z: f64) -> Self {
        self.position = Vector3::new(x, y, z);
        self
    }
    
    /// Set the velocity of the target
    pub fn with_velocity(mut self, velocity: Vector3<f64>) -> Self {
        self.velocity = velocity;
        self
    }
    
    /// Set the priority of the target
    pub fn with_priority(mut self, priority: u32) -> Self {
        self.priority = priority;
        self
    }
    
    /// Set the radar cross-section
    pub fn with_rcs(mut self, rcs: f64) -> Self {
        self.signature.radar_cross_section = rcs;
        self
    }
    
    /// Set the infrared signature
    pub fn with_ir_signature(mut self, ir: f64) -> Self {
        self.signature.infrared_signature = ir;
        self
    }
    
    /// Get the unique identifier of this target
    pub fn id(&self) -> &str {
        &self.id
    }
    
    /// Get the name of this target
    pub fn name(&self) -> &str {
        &self.name
    }
    
    /// Get the type of this target
    pub fn target_type(&self) -> TargetType {
        self.target_type.clone()
    }
    
    /// Get the position of this target
    pub fn position(&self) -> Vector3<f64> {
        self.position
    }
    
    /// Get the velocity of this target
    pub fn velocity(&self) -> Vector3<f64> {
        self.velocity
    }
    
    /// Get the signature of this target
    pub fn signature(&self) -> &TargetSignature {
        &self.signature
    }
    
    /// Check if this target is active
    pub fn is_active(&self) -> bool {
        self.active
    }
    
    /// Get the priority of this target
    pub fn priority(&self) -> u32 {
        self.priority
    }
    
    /// Update the target's position based on its velocity and the elapsed time
    pub fn update(&mut self, delta_time: f64) {
        if self.active {
            self.position += self.velocity * delta_time;
        }
    }
    
    /// Deactivate this target (mark as destroyed or invalid)
    pub fn deactivate(&mut self) {
        self.active = false;
    }
    
    /// Activate this target
    pub fn activate(&mut self) {
        self.active = true;
    }
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Target[{}]: {} ({:?})", self.id, self.name, self.target_type)
    }
} 