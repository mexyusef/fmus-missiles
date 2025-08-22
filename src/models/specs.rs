// fmus-missiles: Technical specifications for missiles

use crate::core::traits::{Role, PropulsionType, GuidanceType, WarheadType};
use serde::{Serialize, Deserialize};
use std::collections::HashMap;

/// Technical specifications for a missile
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissileSpecs {
    /// Role/mission type
    pub role: Role,
    
    /// Propulsion system type
    pub propulsion_type: PropulsionType,
    
    /// Guidance system type
    pub guidance_type: GuidanceType,
    
    /// Warhead type
    pub warhead_type: WarheadType,
    
    /// Warhead yield in kg of TNT equivalent (optional for some types)
    pub warhead_yield: Option<f64>,
    
    /// Maximum range in kilometers
    pub range: f64,
    
    /// Speed in meters per second
    pub speed: f64,
    
    /// Mass in kilograms
    pub mass: f64,
    
    /// Length in meters
    pub length: f64,
    
    /// Diameter in meters
    pub diameter: f64,
    
    /// Wing span in meters
    pub wingspan: f64,
    
    /// Minimum range in kilometers (optional for some types)
    pub min_range: Option<f64>,
    
    /// Maximum acceleration in G (optional for some types)
    pub max_g: Option<f64>,
    
    /// Maximum altitude in meters (optional for some types)
    pub max_altitude: Option<f64>,
    
    /// Compatible platform types
    pub platform_types: Vec<String>,
    
    /// Additional specifications as key-value pairs
    pub additional_specs: HashMap<String, String>,
}

impl MissileSpecs {
    /// Create a new missile specification
    pub fn new(
        role: Role,
        propulsion_type: PropulsionType,
        guidance_type: GuidanceType,
        warhead_type: WarheadType,
    ) -> Self {
        Self {
            role,
            propulsion_type,
            guidance_type,
            warhead_type,
            warhead_yield: Some(100.0),
            range: 50.0,
            speed: 1000.0,
            mass: 200.0,
            length: 3.5,
            diameter: 0.3,
            wingspan: 0.5,
            min_range: Some(1.0),
            max_g: Some(30.0),
            max_altitude: Some(20000.0),
            platform_types: Vec::new(),
            additional_specs: HashMap::new(),
        }
    }
    
    /// Get the speed in Mach (assuming standard sea level conditions)
    pub fn speed_mach(&self) -> f64 {
        self.speed / 340.29 // Approximate speed of sound at sea level
    }
    
    /// Calculate the maximum flight time based on range and speed
    pub fn max_flight_time(&self) -> f64 {
        (self.range * 1000.0) / self.speed // Convert km to m, then divide by m/s
    }
    
    /// Calculate the approximate radar cross-section in square meters
    pub fn approximate_rcs(&self) -> f64 {
        // This is a very simplified model
        0.1 * self.diameter * self.length
    }
    
    /// Get the range in kilometers
    pub fn range_km(&self) -> f64 {
        self.range
    }
    
    /// Get the speed in kilometers per hour
    pub fn speed_kph(&self) -> f64 {
        self.speed * 3.6 // m/s to km/h
    }
    
    /// Get the minimum range if any
    pub fn min_range_km(&self) -> Option<f64> {
        self.min_range
    }
    
    /// Calculate approximate flight time to maximum range at maximum speed
    pub fn approximate_flight_time_to_max_range(&self) -> f64 {
        // Simple calculation assuming constant speed
        // Range is in km, speed is in m/s, so convert
        (self.range * 1000.0) / self.speed
    }
} 