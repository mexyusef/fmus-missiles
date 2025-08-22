// fmus-missiles: Liquid rocket engine implementation

use super::{PropulsionSystem, BasePropulsionSystem, PropulsionParameters};
use crate::core::traits::PropulsionType;
use crate::systems::{Subsystem, SubsystemStatus};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiquidRocketEngine {
    base: BasePropulsionSystem,
    fuel_tank_pressure: f64,
    oxidizer_tank_pressure: f64,
    combustion_chamber_pressure: f64,
    throttle_setting: f64, // 0.0 to 1.0
    can_restart: bool,
    restart_count: u32,
    max_restarts: u32,
}

impl LiquidRocketEngine {
    pub fn new() -> Self {
        let parameters = PropulsionParameters {
            max_thrust: 20000.0,
            specific_impulse: 320.0,
            fuel_mass: 80.0,
            burn_time: 300.0, // 5 minutes
            thrust_curve: vec![(0.0, 1.0), (1.0, 1.0)], // Constant thrust
            thrust_vectoring: true,
            max_vector_angle: 15.0,
        };
        
        Self {
            base: BasePropulsionSystem::new("Liquid Rocket Engine", PropulsionType::Liquid, parameters),
            fuel_tank_pressure: 0.0,
            oxidizer_tank_pressure: 0.0,
            combustion_chamber_pressure: 0.0,
            throttle_setting: 1.0,
            can_restart: true,
            restart_count: 0,
            max_restarts: 3,
        }
    }
    
    pub fn set_throttle(&mut self, throttle: f64) -> Result<()> {
        self.throttle_setting = throttle.clamp(0.0, 1.0);
        Ok(())
    }
}

impl Subsystem for LiquidRocketEngine {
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

impl PropulsionSystem for LiquidRocketEngine {
    fn current_thrust(&self) -> f64 { 
        self.base.calculate_current_thrust() * self.throttle_setting 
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
        if self.restart_count >= self.max_restarts {
            return Err(crate::errors::MissileError::InvalidOperation(
                "Maximum restart count exceeded".to_string()
            ).into());
        }
        self.base.is_burning = true;
        self.base.base.status = SubsystemStatus::Active;
        self.restart_count += 1;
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
    fn propulsion_type(&self) -> PropulsionType { PropulsionType::Liquid }
    fn exhaust_velocity(&self) -> f64 { self.specific_impulse() * 9.81 }
    fn mass_flow_rate(&self) -> f64 {
        if self.base.is_burning {
            self.current_thrust() / self.exhaust_velocity()
        } else {
            0.0
        }
    }
}
