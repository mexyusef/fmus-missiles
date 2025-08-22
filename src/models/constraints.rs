// fmus-missiles: Operational constraints for missiles

use serde::{Serialize, Deserialize};

/// Operational constraints for a missile
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissileConstraints {
    /// Minimum safe launch altitude in meters
    pub min_launch_altitude: f64,
    
    /// Maximum safe launch altitude in meters
    pub max_launch_altitude: f64,
    
    /// Minimum target altitude in meters
    pub min_target_altitude: f64,
    
    /// Maximum target altitude in meters
    pub max_target_altitude: f64,
    
    /// Minimum safe launch speed in meters/second
    pub min_launch_speed: f64,
    
    /// Maximum safe launch speed in meters/second
    pub max_launch_speed: f64,
    
    /// Minimum temperature in degrees Celsius
    pub min_temperature: f64,
    
    /// Maximum temperature in degrees Celsius
    pub max_temperature: f64,
    
    /// Minimum required visibility in meters
    pub min_visibility: f64,
    
    /// Maximum wind speed in meters/second
    pub max_wind_speed: f64,
    
    /// Minimum target radar cross-section in square meters
    pub min_target_rcs: f64,
    
    /// Minimum target infrared signature (arbitrary units)
    pub min_target_ir: f64,
    
    /// Whether the missile can be launched in adverse weather
    pub adverse_weather_capable: bool,
    
    /// Whether the missile is capable of night operations
    pub night_capable: bool,
}

impl Default for MissileConstraints {
    fn default() -> Self {
        Self {
            min_launch_altitude: 0.0,
            max_launch_altitude: 15000.0,
            min_target_altitude: -100.0, // Allow slightly below sea level
            max_target_altitude: 20000.0,
            min_launch_speed: 0.0,
            max_launch_speed: 1000.0,
            min_temperature: -40.0,
            max_temperature: 60.0,
            min_visibility: 500.0,
            max_wind_speed: 25.0,
            min_target_rcs: 0.1,
            min_target_ir: 0.1,
            adverse_weather_capable: true,
            night_capable: true,
        }
    }
}

impl MissileConstraints {
    /// Create a new set of constraints
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Check if launch conditions are within constraints
    pub fn check_launch_conditions(
        &self,
        altitude: f64,
        speed: f64,
        temperature: f64,
        visibility: f64,
        wind_speed: f64,
    ) -> Vec<String> {
        let mut violations = Vec::new();
        
        if altitude < self.min_launch_altitude {
            violations.push(format!("Altitude too low: {} m (min: {} m)", altitude, self.min_launch_altitude));
        }
        
        if altitude > self.max_launch_altitude {
            violations.push(format!("Altitude too high: {} m (max: {} m)", altitude, self.max_launch_altitude));
        }
        
        if speed < self.min_launch_speed {
            violations.push(format!("Speed too low: {} m/s (min: {} m/s)", speed, self.min_launch_speed));
        }
        
        if speed > self.max_launch_speed {
            violations.push(format!("Speed too high: {} m/s (max: {} m/s)", speed, self.max_launch_speed));
        }
        
        if temperature < self.min_temperature {
            violations.push(format!("Temperature too low: {} °C (min: {} °C)", temperature, self.min_temperature));
        }
        
        if temperature > self.max_temperature {
            violations.push(format!("Temperature too high: {} °C (max: {} °C)", temperature, self.max_temperature));
        }
        
        if visibility < self.min_visibility {
            violations.push(format!("Visibility too low: {} m (min: {} m)", visibility, self.min_visibility));
        }
        
        if wind_speed > self.max_wind_speed {
            violations.push(format!("Wind speed too high: {} m/s (max: {} m/s)", wind_speed, self.max_wind_speed));
        }
        
        violations
    }
    
    /// Check if target is within engagement constraints
    pub fn check_target_constraints(
        &self,
        target_altitude: f64,
        target_rcs: f64,
        target_ir: f64,
    ) -> Vec<String> {
        let mut violations = Vec::new();
        
        if target_altitude < self.min_target_altitude {
            violations.push(format!("Target altitude too low: {} m (min: {} m)", target_altitude, self.min_target_altitude));
        }
        
        if target_altitude > self.max_target_altitude {
            violations.push(format!("Target altitude too high: {} m (max: {} m)", target_altitude, self.max_target_altitude));
        }
        
        if target_rcs < self.min_target_rcs {
            violations.push(format!("Target RCS too small: {} m² (min: {} m²)", target_rcs, self.min_target_rcs));
        }
        
        if target_ir < self.min_target_ir {
            violations.push(format!("Target IR signature too small: {} (min: {})", target_ir, self.min_target_ir));
        }
        
        violations
    }
} 