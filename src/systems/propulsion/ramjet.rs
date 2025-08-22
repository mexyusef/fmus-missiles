// fmus-missiles: Ramjet and Turbofan engine implementations

use super::{PropulsionSystem, BasePropulsionSystem, PropulsionParameters};
use crate::core::traits::PropulsionType;
use crate::systems::{Subsystem, SubsystemStatus};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RamjetEngine {
    base: BasePropulsionSystem,
    minimum_speed: f64, // Minimum speed for ramjet operation (m/s)
    current_speed: f64,
    air_intake_efficiency: f64,
    combustion_efficiency: f64,
}

impl RamjetEngine {
    pub fn new() -> Self {
        let parameters = PropulsionParameters {
            max_thrust: 12000.0,
            specific_impulse: 1200.0, // High ISP due to air breathing
            fuel_mass: 30.0,
            burn_time: 600.0, // 10 minutes
            thrust_curve: vec![(0.0, 0.0), (0.3, 0.8), (1.0, 1.0)], // Speed dependent
            thrust_vectoring: false,
            max_vector_angle: 0.0,
        };
        
        Self {
            base: BasePropulsionSystem::new("Ramjet Engine", PropulsionType::Ramjet, parameters),
            minimum_speed: 200.0, // ~Mach 0.6
            current_speed: 0.0,
            air_intake_efficiency: 0.85,
            combustion_efficiency: 0.92,
        }
    }
    
    pub fn set_current_speed(&mut self, speed: f64) {
        self.current_speed = speed;
    }
    
    fn speed_factor(&self) -> f64 {
        if self.current_speed < self.minimum_speed {
            0.0
        } else {
            (self.current_speed / 600.0).min(1.0) // Optimal at ~Mach 2
        }
    }
}

impl Subsystem for RamjetEngine {
    fn name(&self) -> &str { &self.base.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, delta_time: f64) -> Result<()> {
        if self.base.is_burning && self.current_speed >= self.minimum_speed {
            self.base.update_fuel_consumption(delta_time);
        } else if self.base.is_burning && self.current_speed < self.minimum_speed {
            self.base.is_burning = false; // Flame out
        }
        Ok(())
    }
    fn is_operational(&self) -> bool { 
        self.base.base.can_operate() && self.current_speed >= self.minimum_speed 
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

impl PropulsionSystem for RamjetEngine {
    fn current_thrust(&self) -> f64 { 
        self.base.calculate_current_thrust() * self.speed_factor() * 
        self.air_intake_efficiency * self.combustion_efficiency
    }
    fn max_thrust(&self) -> f64 { self.base.parameters.max_thrust }
    fn specific_impulse(&self) -> f64 { self.base.parameters.specific_impulse }
    fn fuel_remaining(&self) -> f64 { self.base.fuel_remaining }
    fn burn_time_remaining(&self) -> f64 { 
        if self.base.fuel_remaining > 0.0 {
            self.base.fuel_remaining * self.base.parameters.burn_time
        } else {
            0.0
        }
    }
    fn total_burn_time(&self) -> f64 { self.base.parameters.burn_time }
    fn is_burning(&self) -> bool { self.base.is_burning }
    fn ignite(&mut self) -> Result<()> {
        if self.current_speed < self.minimum_speed {
            return Err(crate::errors::MissileError::InvalidOperation(
                "Insufficient speed for ramjet ignition".to_string()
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
    fn set_thrust_vector(&mut self, _direction: Vector3<f64>) -> Result<()> {
        Err(crate::errors::MissileError::InvalidOperation(
            "Ramjet engines do not support thrust vectoring".to_string()
        ).into())
    }
    fn propulsion_type(&self) -> PropulsionType { PropulsionType::Ramjet }
    fn exhaust_velocity(&self) -> f64 { self.specific_impulse() * 9.81 }
    fn mass_flow_rate(&self) -> f64 {
        if self.base.is_burning {
            self.current_thrust() / self.exhaust_velocity()
        } else {
            0.0
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TurbofanEngine {
    base: BasePropulsionSystem,
    bypass_ratio: f64,
    fan_efficiency: f64,
    core_efficiency: f64,
}

impl TurbofanEngine {
    pub fn new() -> Self {
        let parameters = PropulsionParameters {
            max_thrust: 8000.0,
            specific_impulse: 800.0,
            fuel_mass: 100.0,
            burn_time: 3600.0, // 1 hour
            thrust_curve: vec![(0.0, 1.0), (1.0, 1.0)],
            thrust_vectoring: false,
            max_vector_angle: 0.0,
        };
        
        Self {
            base: BasePropulsionSystem::new("Turbofan Engine", PropulsionType::Turbofan, parameters),
            bypass_ratio: 5.0,
            fan_efficiency: 0.88,
            core_efficiency: 0.85,
        }
    }
}

impl Subsystem for TurbofanEngine {
    fn name(&self) -> &str { &self.base.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, delta_time: f64) -> Result<()> {
        if self.base.is_burning {
            self.base.update_fuel_consumption(delta_time);
        }
        Ok(())
    }
    fn is_operational(&self) -> bool { self.base.base.can_operate() }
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

impl PropulsionSystem for TurbofanEngine {
    fn current_thrust(&self) -> f64 { 
        self.base.calculate_current_thrust() * self.fan_efficiency * self.core_efficiency
    }
    fn max_thrust(&self) -> f64 { self.base.parameters.max_thrust }
    fn specific_impulse(&self) -> f64 { self.base.parameters.specific_impulse }
    fn fuel_remaining(&self) -> f64 { self.base.fuel_remaining }
    fn burn_time_remaining(&self) -> f64 { 
        if self.base.fuel_remaining > 0.0 {
            self.base.fuel_remaining * self.base.parameters.burn_time
        } else {
            0.0
        }
    }
    fn total_burn_time(&self) -> f64 { self.base.parameters.burn_time }
    fn is_burning(&self) -> bool { self.base.is_burning }
    fn ignite(&mut self) -> Result<()> {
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
    fn set_thrust_vector(&mut self, _direction: Vector3<f64>) -> Result<()> {
        Err(crate::errors::MissileError::InvalidOperation(
            "Turbofan engines do not support thrust vectoring".to_string()
        ).into())
    }
    fn propulsion_type(&self) -> PropulsionType { PropulsionType::Turbofan }
    fn exhaust_velocity(&self) -> f64 { self.specific_impulse() * 9.81 }
    fn mass_flow_rate(&self) -> f64 {
        if self.base.is_burning {
            self.current_thrust() / self.exhaust_velocity()
        } else {
            0.0
        }
    }
}
