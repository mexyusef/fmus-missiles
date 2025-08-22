// fmus-missiles: Performance profiles for missiles

use serde::{Serialize, Deserialize};

/// Performance profile for a missile
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissileProfile {
    /// Thrust curve over time (time in seconds, thrust as percentage of max)
    pub thrust_curve: Vec<(f64, f64)>,
    
    /// Drag coefficient at various speeds
    pub drag_coefficients: Vec<(f64, f64)>,
    
    /// Lift coefficient at various angles of attack
    pub lift_coefficients: Vec<(f64, f64)>,
    
    /// Probability of hit at various ranges
    pub hit_probability: Vec<(f64, f64)>,
    
    /// Seeker acquisition range at various aspects
    pub seeker_range: Vec<(f64, f64)>,
    
    /// Maneuverability at various speeds
    pub maneuverability: Vec<(f64, f64)>,
    
    /// Electronic countermeasure resistance (0.0 - 1.0)
    pub ecm_resistance: f64,
    
    /// Infrared countermeasure resistance (0.0 - 1.0)
    pub ircm_resistance: f64,
    
    /// Reliability (probability of no malfunction)
    pub reliability: f64,
}

impl Default for MissileProfile {
    fn default() -> Self {
        Self {
            // Simple thrust curve: full thrust for 10 seconds, then zero
            thrust_curve: vec![(0.0, 1.0), (10.0, 1.0), (10.1, 0.0)],
            
            // Simple drag coefficients
            drag_coefficients: vec![(0.0, 0.3), (340.0, 0.4), (680.0, 0.6), (1020.0, 0.8)],
            
            // Simple lift coefficients
            lift_coefficients: vec![(-10.0, -0.5), (0.0, 0.0), (10.0, 0.5), (20.0, 0.8)],
            
            // Hit probability based on range
            hit_probability: vec![(0.0, 0.95), (10000.0, 0.8), (30000.0, 0.5), (50000.0, 0.2)],
            
            // Seeker range based on target aspect angle
            seeker_range: vec![(0.0, 1.0), (45.0, 0.8), (90.0, 0.6), (180.0, 0.4)],
            
            // Maneuverability based on speed
            maneuverability: vec![(0.0, 0.2), (400.0, 1.0), (800.0, 0.7), (1500.0, 0.3)],
            
            // Default countermeasure resistance
            ecm_resistance: 0.7,
            ircm_resistance: 0.6,
            
            // Default reliability
            reliability: 0.95,
        }
    }
}

impl MissileProfile {
    /// Create a new missile profile with custom values
    pub fn new(
        thrust_curve: Vec<(f64, f64)>,
        drag_coefficients: Vec<(f64, f64)>,
        lift_coefficients: Vec<(f64, f64)>,
        hit_probability: Vec<(f64, f64)>,
        seeker_range: Vec<(f64, f64)>,
        maneuverability: Vec<(f64, f64)>,
        ecm_resistance: f64,
        ircm_resistance: f64,
        reliability: f64,
    ) -> Self {
        Self {
            thrust_curve,
            drag_coefficients,
            lift_coefficients,
            hit_probability,
            seeker_range,
            maneuverability,
            ecm_resistance,
            ircm_resistance,
            reliability,
        }
    }
    
    /// Get the thrust percentage at a given time
    pub fn thrust_at_time(&self, time: f64) -> f64 {
        // Linear interpolation between points
        Self::interpolate(&self.thrust_curve, time)
    }
    
    /// Get the drag coefficient at a given speed
    pub fn drag_at_speed(&self, speed: f64) -> f64 {
        Self::interpolate(&self.drag_coefficients, speed)
    }
    
    /// Get the lift coefficient at a given angle of attack
    pub fn lift_at_aoa(&self, aoa: f64) -> f64 {
        Self::interpolate(&self.lift_coefficients, aoa)
    }
    
    /// Get the hit probability at a given range
    pub fn hit_probability_at_range(&self, range: f64) -> f64 {
        Self::interpolate(&self.hit_probability, range)
    }
    
    /// Get the seeker range multiplier at a given aspect angle
    pub fn seeker_range_at_aspect(&self, aspect: f64) -> f64 {
        Self::interpolate(&self.seeker_range, aspect)
    }
    
    /// Get the maneuverability at a given speed
    pub fn maneuverability_at_speed(&self, speed: f64) -> f64 {
        Self::interpolate(&self.maneuverability, speed)
    }
    
    /// Simple linear interpolation between points
    fn interpolate(points: &[(f64, f64)], x: f64) -> f64 {
        if points.is_empty() {
            return 0.0;
        }
        
        if x <= points[0].0 {
            return points[0].1;
        }
        
        if x >= points[points.len() - 1].0 {
            return points[points.len() - 1].1;
        }
        
        // Find the two points to interpolate between
        for i in 0..points.len() - 1 {
            if x >= points[i].0 && x <= points[i + 1].0 {
                let x0 = points[i].0;
                let y0 = points[i].1;
                let x1 = points[i + 1].0;
                let y1 = points[i + 1].1;
                
                // Linear interpolation
                let t = (x - x0) / (x1 - x0);
                return y0 + t * (y1 - y0);
            }
        }
        
        // Fallback (should not reach here)
        0.0
    }
} 