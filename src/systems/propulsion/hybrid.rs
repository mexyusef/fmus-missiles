// fmus-missiles: Hybrid rocket motor implementation

use super::{PropulsionSystem, BasePropulsionSystem, PropulsionParameters};
use crate::core::traits::PropulsionType;
use crate::systems::{Subsystem, SubsystemStatus};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HybridRocketMotor {
    base: BasePropulsionSystem,
    oxidizer_remaining: f64,
    fuel_grain_remaining: f64,
    oxidizer_flow_rate: f64,
    can_throttle: bool,
    throttle_setting: f64,
}

impl HybridRocketMotor {
    pub fn new() -> Self {
        let parameters = PropulsionParameters {
            max_thrust: 18000.0,
            specific_impulse: 290.0,
            fuel_mass: 60.0,
            burn_time: 180.0, // 3 minutes
            thrust_curve: vec![(0.0, 1.0), (1.0, 1.0)], // Constant thrust
            thrust_vectoring: true,
            max_vector_angle: 10.0,
        };
        
        Self {
            base: BasePropulsionSystem::new("Hybrid Rocket Motor", PropulsionType::Hybrid, parameters),
            oxidizer_remaining: 1.0,
            fuel_grain_remaining: 1.0,
            oxidizer_flow_rate: 1.0,
            can_throttle: true,
            throttle_setting: 1.0,
        }
    }
    
    pub fn set_throttle(&mut self, throttle: f64) -> Result<()> {
        if !self.can_throttle {
            return Err(crate::errors::MissileError::InvalidOperation(
                "Throttling not available".to_string()
            ).into());
        }
        self.throttle_setting = throttle.clamp(0.1, 1.0);
        Ok(())
    }
}

impl Subsystem for HybridRocketMotor {
    fn name(&self) -> &str { &self.base.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, delta_time: f64) -> Result<()> {
        if self.base.is_burning {
            self.base.update_fuel_consumption(delta_time);
            
            // Update oxidizer consumption
            let oxidizer_consumption_rate = 0.01 * self.throttle_setting;
            self.oxidizer_remaining = (self.oxidizer_remaining - oxidizer_consumption_rate * delta_time).max(0.0);
            
            // Update fuel grain
            let fuel_consumption_rate = 0.008 * self.throttle_setting;
            self.fuel_grain_remaining = (self.fuel_grain_remaining - fuel_consumption_rate * delta_time).max(0.0);
            
            // Stop if either fuel or oxidizer is depleted
            if self.oxidizer_remaining <= 0.0 || self.fuel_grain_remaining <= 0.0 {
                self.base.is_burning = false;
                self.base.base.status = SubsystemStatus::Standby;
            }
        }
        Ok(())
    }
    fn is_operational(&self) -> bool { 
        self.base.base.can_operate() && self.oxidizer_remaining > 0.0 && self.fuel_grain_remaining > 0.0
    }
    fn status(&self) -> SubsystemStatus { self.base.base.status }
    fn shutdown(&mut self) -> Result<()> { 
        self.base.is_burning = false;
        self.base.base.status = SubsystemStatus::Offline;
        Ok(()) 
    }
    fn health(&self) -> f64 { self.base.base.health }
    fn apply_damage(&mut self, damage: f64) { self.base.base.apply_damage(damage); }
    fn power_consumption(&self) -> f64 { self.base.base.power_consumption }
    fn mass(&self) -> f64 { self.base.base.mass }
}

impl PropulsionSystem for HybridRocketMotor {
    fn current_thrust(&self) -> f64 { 
        self.base.calculate_current_thrust() * self.throttle_setting *
        (self.oxidizer_remaining * self.fuel_grain_remaining).sqrt()
    }
    fn max_thrust(&self) -> f64 { self.base.parameters.max_thrust }
    fn specific_impulse(&self) -> f64 { self.base.parameters.specific_impulse }
    fn fuel_remaining(&self) -> f64 { 
        (self.oxidizer_remaining + self.fuel_grain_remaining) / 2.0 
    }
    fn burn_time_remaining(&self) -> f64 { 
        if self.is_operational() {
            self.fuel_remaining() * self.base.parameters.burn_time
        } else {
            0.0
        }
    }
    fn total_burn_time(&self) -> f64 { self.base.parameters.burn_time }
    fn is_burning(&self) -> bool { self.base.is_burning }
    fn ignite(&mut self) -> Result<()> {
        if !self.is_operational() {
            return Err(crate::errors::MissileError::InvalidOperation(
                "Hybrid motor not operational".to_string()
            ).into());
        }
        self.base.is_burning = true;
        self.base.base.status = SubsystemStatus::Active;
        Ok(())
    }
    fn shutdown_propulsion(&mut self) -> Result<()> {
        self.base.is_burning = false;
        self.base.base.status = SubsystemStatus::Standby;
        Ok(())
    }
    fn thrust_vector(&self) -> Vector3<f64> { 
        self.base.thrust_vector_direction * self.current_thrust() 
    }
    fn set_thrust_vector(&mut self, direction: Vector3<f64>) -> Result<()> {
        self.base.thrust_vector_direction = direction.normalize();
        Ok(())
    }
    fn propulsion_type(&self) -> PropulsionType { PropulsionType::Hybrid }
    fn exhaust_velocity(&self) -> f64 { self.specific_impulse() * 9.81 }
    fn mass_flow_rate(&self) -> f64 {
        if self.base.is_burning {
            self.current_thrust() / self.exhaust_velocity()
        } else {
            0.0
        }
    }
}
