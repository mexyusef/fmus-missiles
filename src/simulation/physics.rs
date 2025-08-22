// fmus-missiles: Physics simulation

use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

/// Physics constants
pub struct PhysicsConstants {
    /// Gravitational acceleration (m/s²)
    pub gravity: f64,
    
    /// Speed of sound at sea level (m/s)
    pub speed_of_sound: f64,
    
    /// Air density at sea level (kg/m³)
    pub air_density_sea_level: f64,
}

impl Default for PhysicsConstants {
    fn default() -> Self {
        Self {
            gravity: 9.81,
            speed_of_sound: 340.29,
            air_density_sea_level: 1.225,
        }
    }
}

/// Atmospheric model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AtmosphericModel {
    /// Temperature lapse rate (K/m)
    pub lapse_rate: f64,
    
    /// Sea level temperature (K)
    pub sea_level_temperature: f64,
    
    /// Sea level pressure (Pa)
    pub sea_level_pressure: f64,
}

impl Default for AtmosphericModel {
    fn default() -> Self {
        Self {
            lapse_rate: 0.0065, // ISA standard
            sea_level_temperature: 288.15, // 15°C
            sea_level_pressure: 101325.0,
        }
    }
}

impl AtmosphericModel {
    /// Calculate air density at given altitude
    pub fn air_density(&self, altitude: f64) -> f64 {
        let temperature = self.sea_level_temperature - self.lapse_rate * altitude;
        let pressure_ratio = (temperature / self.sea_level_temperature).powf(5.256);
        let pressure = self.sea_level_pressure * pressure_ratio;
        
        // Using ideal gas law: ρ = P / (R * T)
        pressure / (287.0 * temperature)
    }
    
    /// Calculate speed of sound at given altitude
    pub fn speed_of_sound(&self, altitude: f64) -> f64 {
        let temperature = self.sea_level_temperature - self.lapse_rate * altitude;
        (1.4 * 287.0 * temperature).sqrt()
    }
    
    /// Calculate temperature at given altitude
    pub fn temperature(&self, altitude: f64) -> f64 {
        self.sea_level_temperature - self.lapse_rate * altitude
    }
}

/// Aerodynamic forces calculation
pub struct AerodynamicForces;

impl AerodynamicForces {
    /// Calculate drag force
    pub fn drag_force(
        velocity: Vector3<f64>,
        air_density: f64,
        drag_coefficient: f64,
        reference_area: f64,
    ) -> Vector3<f64> {
        let speed = velocity.magnitude();
        if speed < 0.1 {
            return Vector3::zeros();
        }
        
        let drag_magnitude = 0.5 * air_density * speed * speed * drag_coefficient * reference_area;
        -velocity.normalize() * drag_magnitude
    }
    
    /// Calculate lift force
    pub fn lift_force(
        velocity: Vector3<f64>,
        air_density: f64,
        lift_coefficient: f64,
        reference_area: f64,
        up_vector: Vector3<f64>,
    ) -> Vector3<f64> {
        let speed = velocity.magnitude();
        if speed < 0.1 {
            return Vector3::zeros();
        }
        
        let lift_magnitude = 0.5 * air_density * speed * speed * lift_coefficient * reference_area;
        up_vector * lift_magnitude
    }
}

/// Numerical integration methods
pub struct Integrator;

impl Integrator {
    /// Euler integration
    pub fn euler(
        position: Vector3<f64>,
        velocity: Vector3<f64>,
        acceleration: Vector3<f64>,
        dt: f64,
    ) -> (Vector3<f64>, Vector3<f64>) {
        let new_velocity = velocity + acceleration * dt;
        let new_position = position + velocity * dt;
        (new_position, new_velocity)
    }
    
    /// Runge-Kutta 4th order integration
    pub fn rk4(
        position: Vector3<f64>,
        velocity: Vector3<f64>,
        acceleration_fn: impl Fn(Vector3<f64>, Vector3<f64>) -> Vector3<f64>,
        dt: f64,
    ) -> (Vector3<f64>, Vector3<f64>) {
        let k1_v = acceleration_fn(position, velocity);
        let k1_p = velocity;
        
        let k2_v = acceleration_fn(position + k1_p * dt * 0.5, velocity + k1_v * dt * 0.5);
        let k2_p = velocity + k1_v * dt * 0.5;
        
        let k3_v = acceleration_fn(position + k2_p * dt * 0.5, velocity + k2_v * dt * 0.5);
        let k3_p = velocity + k2_v * dt * 0.5;
        
        let k4_v = acceleration_fn(position + k3_p * dt, velocity + k3_v * dt);
        let k4_p = velocity + k3_v * dt;
        
        let new_velocity = velocity + (k1_v + k2_v * 2.0 + k3_v * 2.0 + k4_v) * dt / 6.0;
        let new_position = position + (k1_p + k2_p * 2.0 + k3_p * 2.0 + k4_p) * dt / 6.0;
        
        (new_position, new_velocity)
    }
}
