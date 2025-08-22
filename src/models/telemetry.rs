// fmus-missiles: Telemetry data for missiles

use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

/// Telemetry data for a missile
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissileTelemetry {
    /// Position in 3D space (meters)
    pub position: Vector3<f64>,
    
    /// Velocity in 3D space (meters/second)
    pub velocity: Vector3<f64>,
    
    /// Acceleration in 3D space (meters/second²)
    pub acceleration: Vector3<f64>,
    
    /// Orientation (heading, pitch, roll in degrees)
    pub orientation: Vector3<f64>,
    
    /// Angular velocity (degrees/second)
    pub angular_velocity: Vector3<f64>,
    
    /// Current altitude in meters
    pub current_altitude: f64,
    
    /// Distance to target in meters (if available)
    pub target_distance: Option<f64>,
    
    /// Fuel remaining (0.0 - 1.0 scale)
    pub fuel_remaining: f64,
    
    /// Time since launch in seconds (if launched)
    pub time_since_launch: Option<f64>,
}

impl MissileTelemetry {
    /// Create new telemetry data with all values at zero/default
    pub fn new() -> Self {
        Self {
            position: Vector3::zeros(),
            velocity: Vector3::zeros(),
            acceleration: Vector3::zeros(),
            orientation: Vector3::zeros(),
            angular_velocity: Vector3::zeros(),
            current_altitude: 0.0,
            target_distance: None,
            fuel_remaining: 1.0,
            time_since_launch: None,
        }
    }
    
    /// Get the current speed in meters/second
    pub fn speed(&self) -> f64 {
        self.velocity.magnitude()
    }
    
    /// Get the current speed in Mach (assuming standard sea level conditions)
    pub fn mach(&self) -> f64 {
        self.speed() / 340.29 // Approximate speed of sound at sea level
    }
}

impl Default for MissileTelemetry {
    fn default() -> Self {
        Self::new()
    }
} 