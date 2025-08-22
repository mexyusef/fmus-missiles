// fmus-missiles: Scramjet engine implementation

use super::{PropulsionSystem, BasePropulsionSystem, PropulsionParameters};
use crate::core::traits::PropulsionType;
use crate::systems::{Subsystem, SubsystemStatus};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScramjetEngine {
    base: BasePropulsionSystem,
    minimum_speed: f64, // Minimum speed for scramjet operation (m/s)
    current_speed: f64,
    supersonic_combustion_efficiency: f64,
}

impl ScramjetEngine {
    pub fn new() -> Self {
        let parameters = PropulsionParameters {
            max_thrust: 15000.0,
            specific_impulse: 1800.0, // Very high ISP
            fuel_mass: 25.0,
            burn_time: 300.0, // 5 minutes
            thrust_curve: vec![(0.0, 0.0), (0.5, 0.6), (1.0, 1.0)], // Speed dependent
            thrust_vectoring: false,
            max_vector_angle: 0.0,
        };
        
        Self {
            base: BasePropulsionSystem::new("Scramjet Engine", PropulsionType::Scramjet, parameters),
            minimum_speed: 1000.0, // ~Mach 3
            current_speed: 0.0,
            supersonic_combustion_efficiency: 0.75,
        }
    }
    
    pub fn set_current_speed(&mut self, speed: f64) {
        self.current_speed = speed;
    }
    
    fn speed_factor(&self) -> f64 {
        if self.current_speed < self.minimum_speed {
            0.0
        } else {
            ((self.current_speed - self.minimum_speed) / 1000.0).min(1.0)
        }
    }
}

impl Subsystem for ScramjetEngine {
    fn name(&self) -> &str { &self.base.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, delta_time: f64) -> Result<()> {
        if self.base.is_burning && self.current_speed >= self.minimum_speed {
            self.base.update_fuel_consumption(delta_time);
        } else if self.base.is_burning && self.current_speed < self.minimum_speed {
            self.base.is_burning = false;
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

impl PropulsionSystem for ScramjetEngine {
    fn current_thrust(&self) -> f64 { 
        self.base.calculate_current_thrust() * self.speed_factor() * 
        self.supersonic_combustion_efficiency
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
                "Insufficient speed for scramjet ignition".to_string()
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
            "Scramjet engines do not support thrust vectoring".to_string()
        ).into())
    }
    fn propulsion_type(&self) -> PropulsionType { PropulsionType::Scramjet }
    fn exhaust_velocity(&self) -> f64 { self.specific_impulse() * 9.81 }
    fn mass_flow_rate(&self) -> f64 {
        if self.base.is_burning {
            self.current_thrust() / self.exhaust_velocity()
        } else {
            0.0
        }
    }
}
