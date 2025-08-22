// fmus-missiles: Thrust vectoring control

use super::{ControlSystem, ControlGains};
use crate::systems::{Subsystem, SubsystemStatus, BaseSubsystem};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThrustVectoringControl {
    base: BaseSubsystem,
    control_gains: ControlGains,
    max_vector_angle: f64,
    current_vector_angle: Vector3<f64>,
    max_authority: f64,
    response_time: f64,
    nozzle_type: NozzleType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NozzleType {
    Gimbal,
    FlexibleNozzle,
    VaneControl,
    FluidInjection,
}

impl ThrustVectoringControl {
    pub fn new() -> Self {
        Self {
            base: BaseSubsystem::new("Thrust Vectoring", 40.0, 8.0, true),
            control_gains: ControlGains::default(),
            max_vector_angle: 15.0, // degrees
            current_vector_angle: Vector3::zeros(),
            max_authority: 50.0, // G's
            response_time: 0.02, // 20ms
            nozzle_type: NozzleType::Gimbal,
        }
    }
}

impl Subsystem for ThrustVectoringControl {
    fn name(&self) -> &str { &self.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, _delta_time: f64) -> Result<()> { Ok(()) }
    fn is_operational(&self) -> bool { self.base.can_operate() }
    fn status(&self) -> SubsystemStatus { self.base.status }
    fn shutdown(&mut self) -> Result<()> { 
        self.base.status = SubsystemStatus::Offline;
        Ok(()) 
    }
    fn health(&self) -> f64 { self.base.health }
    fn apply_damage(&mut self, damage: f64) { 
        self.base.apply_damage(damage);
        self.max_vector_angle *= (1.0 - damage * 0.4).max(0.3);
    }
    fn power_consumption(&self) -> f64 { self.base.power_consumption }
    fn mass(&self) -> f64 { self.base.mass }
}

impl ControlSystem for ThrustVectoringControl {
    fn apply_control(&mut self, command: Vector3<f64>) -> Result<Vector3<f64>> {
        if !self.is_operational() {
            return Ok(Vector3::zeros());
        }
        
        // Convert command to vector angles
        let max_angle_rad = self.max_vector_angle.to_radians();
        let pitch_angle = (command.y * 0.1).clamp(-max_angle_rad, max_angle_rad);
        let yaw_angle = (command.z * 0.1).clamp(-max_angle_rad, max_angle_rad);
        
        self.current_vector_angle = Vector3::new(0.0, pitch_angle, yaw_angle);
        
        // Calculate control forces
        let max_force = self.max_authority * 9.81;
        let effectiveness = self.base.effectiveness();
        let result = command * self.control_gains.proportional * effectiveness * 1.5; // TVC is more effective
        
        Ok(if result.magnitude() > max_force {
            result.normalize() * max_force
        } else {
            result
        })
    }
    
    fn max_control_authority(&self) -> f64 { self.max_authority }
    fn response_time(&self) -> f64 { self.response_time }
    fn is_responsive(&self) -> bool { self.is_operational() }
    fn effectiveness(&self) -> f64 { self.base.effectiveness() }
    fn set_gains(&mut self, gains: ControlGains) -> Result<()> {
        self.control_gains = gains;
        Ok(())
    }
    fn surface_positions(&self) -> Vec<f64> {
        vec![
            self.current_vector_angle.y.to_degrees(),
            self.current_vector_angle.z.to_degrees(),
        ]
    }
}
