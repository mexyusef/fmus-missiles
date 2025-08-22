// fmus-missiles: Launch platform module for missile systems

use nalgebra::Vector3;
use serde::{Serialize, Deserialize};
use std::fmt;
use uuid::Uuid;

/// Types of platforms that can launch missiles
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlatformType {
    /// Aircraft (fighter, bomber, etc.)
    Aircraft,
    
    /// Ship (surface vessel)
    Ship,
    
    /// Submarine
    Submarine,
    
    /// Ground vehicle (mobile launcher)
    GroundVehicle,
    
    /// Fixed land installation
    FixedLand,
    
    /// Portable/man-portable
    ManPortable,
    
    /// Space-based platform
    Space,
    
    /// Drone or unmanned vehicle
    Drone,
    
    /// Custom platform type
    Custom(String),
}

/// Capabilities of a launch platform
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlatformCapabilities {
    /// Maximum number of missiles that can be carried
    pub max_missiles: u32,
    
    /// Whether the platform can provide target illumination
    pub target_illumination: bool,
    
    /// Whether the platform has radar guidance capability
    pub radar_guidance: bool,
    
    /// Whether the platform has infrared tracking capability
    pub ir_tracking: bool,
    
    /// Whether the platform can provide midcourse updates
    pub midcourse_update: bool,
    
    /// Whether the platform has secure data link capability
    pub secure_datalink: bool,
    
    /// Maximum missile weight that can be carried (kg)
    pub max_weight: f64,
    
    /// Maximum missile size that can be carried (m)
    pub max_size: f64,
}

/// Launch platform for missile systems
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaunchPlatform {
    /// Unique identifier for this platform
    id: String,
    
    /// Name/designation of the platform
    name: String,
    
    /// Type of platform
    platform_type: PlatformType,
    
    /// Position in 3D space (meters)
    position: Vector3<f64>,
    
    /// Velocity in 3D space (meters/second)
    velocity: Vector3<f64>,
    
    /// Orientation (heading, pitch, roll in degrees)
    orientation: Vector3<f64>,
    
    /// Platform capabilities
    capabilities: PlatformCapabilities,
    
    /// Number of hardpoints/launchers available
    hardpoints: u32,
    
    /// Number of missiles currently loaded
    loaded_missiles: u32,
}

impl LaunchPlatform {
    /// Create a new launch platform with the given name and type
    pub fn new<S: Into<String>>(name: S, platform_type: PlatformType) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: name.into(),
            platform_type,
            position: Vector3::zeros(),
            velocity: Vector3::zeros(),
            orientation: Vector3::zeros(),
            capabilities: PlatformCapabilities::default(),
            hardpoints: 0,
            loaded_missiles: 0,
        }
    }
    
    /// Set the position of the platform
    pub fn at_position(mut self, position: Vector3<f64>) -> Self {
        self.position = position;
        self
    }
    
    /// Set the velocity of the platform
    pub fn with_velocity(mut self, velocity: Vector3<f64>) -> Self {
        self.velocity = velocity;
        self
    }
    
    /// Set the orientation of the platform
    pub fn with_orientation(mut self, orientation: Vector3<f64>) -> Self {
        self.orientation = orientation;
        self
    }
    
    /// Set the number of hardpoints/launchers
    pub fn with_hardpoints(mut self, hardpoints: u32) -> Self {
        self.hardpoints = hardpoints;
        self
    }
    
    /// Set the number of loaded missiles
    pub fn with_loaded_missiles(mut self, loaded_missiles: u32) -> Self {
        self.loaded_missiles = loaded_missiles.min(self.hardpoints);
        self
    }
    
    /// Specify a specific hardpoint to use (1-based index)
    pub fn with_hardpoint(self, _hardpoint: u32) -> Self {
        // Currently just a placeholder for API completeness
        // In a real implementation, we'd track which specific hardpoints are in use
        self
    }
    
    /// Configure platform capabilities
    pub fn with_capabilities(mut self, capabilities: PlatformCapabilities) -> Self {
        self.capabilities = capabilities;
        self
    }
    
    /// Get the unique identifier of this platform
    pub fn id(&self) -> &str {
        &self.id
    }
    
    /// Get the name of this platform
    pub fn name(&self) -> &str {
        &self.name
    }
    
    /// Get the type of this platform
    pub fn platform_type(&self) -> PlatformType {
        self.platform_type.clone()
    }
    
    /// Get the position of this platform
    pub fn position(&self) -> Vector3<f64> {
        self.position
    }
    
    /// Get the velocity of this platform
    pub fn velocity(&self) -> Vector3<f64> {
        self.velocity
    }
    
    /// Get the orientation of this platform
    pub fn orientation(&self) -> Vector3<f64> {
        self.orientation
    }
    
    /// Get the capabilities of this platform
    pub fn capabilities(&self) -> &PlatformCapabilities {
        &self.capabilities
    }
    
    /// Get the number of hardpoints/launchers
    pub fn hardpoints(&self) -> u32 {
        self.hardpoints
    }
    
    /// Get the number of loaded missiles
    pub fn loaded_missiles(&self) -> u32 {
        self.loaded_missiles
    }
    
    /// Check if the platform can launch more missiles
    pub fn can_launch(&self) -> bool {
        self.loaded_missiles > 0
    }
    
    /// Simulate launching a missile by decrementing the count
    pub fn launch_missile(&mut self) -> bool {
        if self.loaded_missiles > 0 {
            self.loaded_missiles -= 1;
            true
        } else {
            false
        }
    }
    
    /// Update the platform's position based on its velocity and the elapsed time
    pub fn update(&mut self, delta_time: f64) {
        self.position += self.velocity * delta_time;
    }
}

impl fmt::Display for LaunchPlatform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Platform[{}]: {} ({:?})", self.id, self.name, self.platform_type)
    }
}

/// Create a new aircraft platform
pub fn aircraft<S: Into<String>>(name: S) -> LaunchPlatform {
    // Default capabilities for aircraft
    let mut capabilities = PlatformCapabilities::default();
    capabilities.max_missiles = 12;
    capabilities.target_illumination = true;
    capabilities.radar_guidance = true;
    capabilities.ir_tracking = true;
    capabilities.midcourse_update = true;
    capabilities.secure_datalink = true;
    capabilities.max_weight = 2000.0;
    capabilities.max_size = 5.0;
    
    LaunchPlatform::new(name, PlatformType::Aircraft)
        .with_hardpoints(12)
        .with_capabilities(capabilities)
}

/// Create a new ship platform
pub fn ship<S: Into<String>>(name: S) -> LaunchPlatform {
    // Default capabilities for ships
    let mut capabilities = PlatformCapabilities::default();
    capabilities.max_missiles = 100;
    capabilities.target_illumination = true;
    capabilities.radar_guidance = true;
    capabilities.ir_tracking = true;
    capabilities.midcourse_update = true;
    capabilities.secure_datalink = true;
    capabilities.max_weight = 10000.0;
    capabilities.max_size = 10.0;
    
    LaunchPlatform::new(name, PlatformType::Ship)
        .with_hardpoints(100)
        .with_capabilities(capabilities)
}

/// Create a new ground-based platform (fixed or mobile)
pub fn ground<S: Into<String>>(name: S, mobile: bool) -> LaunchPlatform {
    let platform_type = if mobile {
        PlatformType::GroundVehicle
    } else {
        PlatformType::FixedLand
    };
    
    // Default capabilities for ground platforms
    let mut capabilities = PlatformCapabilities::default();
    capabilities.max_missiles = if mobile { 12 } else { 50 };
    capabilities.target_illumination = true;
    capabilities.radar_guidance = true;
    capabilities.ir_tracking = true;
    capabilities.midcourse_update = true;
    capabilities.secure_datalink = true;
    capabilities.max_weight = if mobile { 1000.0 } else { 5000.0 };
    capabilities.max_size = if mobile { 3.0 } else { 8.0 };
    
    LaunchPlatform::new(name, platform_type)
        .with_hardpoints(if mobile { 12 } else { 50 })
        .with_capabilities(capabilities)
} 