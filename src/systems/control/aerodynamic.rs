// fmus-missiles: Aerodynamic control surfaces

use super::{ControlSystem, ControlGains};
use crate::systems::{Subsystem, SubsystemStatus, BaseSubsystem};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AerodynamicControl {
    base: BaseSubsystem,
    control_gains: ControlGains,
    max_authority: f64,
    response_time: f64,
    dynamic_pressure: f64,
    mach_number: f64,
}

impl AerodynamicControl {
    pub fn new() -> Self {
        Self {
            base: BaseSubsystem::new("Aerodynamic Control", 20.0, 10.0, true),
            control_gains: ControlGains::default(),
            max_authority: 30.0,
            response_time: 0.08,
            dynamic_pressure: 0.0,
            mach_number: 0.0,
        }
    }
    
    pub fn update_flight_conditions(&mut self, mach: f64, altitude: f64) {
        self.mach_number = mach;
        // Simplified dynamic pressure calculation
        let air_density = 1.225 * (-altitude / 8000.0).exp(); // Exponential atmosphere
        let velocity = mach * 340.29; // Speed of sound at sea level
        self.dynamic_pressure = 0.5 * air_density * velocity * velocity;
    }
}

impl Subsystem for AerodynamicControl {
    fn name(&self) -> &str { &self.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, _delta_time: f64) -> Result<()> { Ok(()) }
    fn is_operational(&self) -> bool { 
        self.base.can_operate() && self.dynamic_pressure > 100.0 // Need minimum airspeed
    }
    fn status(&self) -> SubsystemStatus { self.base.status }
    fn shutdown(&mut self) -> Result<()> { 
        self.base.status = SubsystemStatus::Offline;
        Ok(()) 
    }
    fn health(&self) -> f64 { self.base.health }
    fn apply_damage(&mut self, damage: f64) { self.base.apply_damage(damage); }
    fn power_consumption(&self) -> f64 { self.base.power_consumption }
    fn mass(&self) -> f64 { self.base.mass }
}

impl ControlSystem for AerodynamicControl {
    fn apply_control(&mut self, command: Vector3<f64>) -> Result<Vector3<f64>> {
        if !self.is_operational() {
            return Ok(Vector3::zeros());
        }
        
        // Aerodynamic effectiveness depends on dynamic pressure
        let pressure_factor = (self.dynamic_pressure / 10000.0).min(1.0);
        let mach_factor = if self.mach_number > 1.0 {
            0.8 // Reduced effectiveness at supersonic speeds
        } else {
            1.0
        };
        
        let max_force = self.max_authority * 9.81;
        let effectiveness = self.base.effectiveness() * pressure_factor * mach_factor;
        let result = command * self.control_gains.proportional * effectiveness;
        
        Ok(if result.magnitude() > max_force {
            result.normalize() * max_force
        } else {
            result
        })
    }
    
    fn max_control_authority(&self) -> f64 { 
        let pressure_factor = (self.dynamic_pressure / 10000.0).min(1.0);
        self.max_authority * pressure_factor
    }
    fn response_time(&self) -> f64 { self.response_time }
    fn is_responsive(&self) -> bool { self.is_operational() }
    fn effectiveness(&self) -> f64 { 
        let pressure_factor = (self.dynamic_pressure / 10000.0).min(1.0);
        self.base.effectiveness() * pressure_factor
    }
    fn set_gains(&mut self, gains: ControlGains) -> Result<()> {
        self.control_gains = gains;
        Ok(())
    }
    fn surface_positions(&self) -> Vec<f64> { vec![0.0, 0.0, 0.0, 0.0] }
}
