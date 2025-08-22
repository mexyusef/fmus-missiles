// fmus-missiles: Grid fin control

use super::{ControlSystem, ControlGains};
use crate::systems::{Subsystem, SubsystemStatus, BaseSubsystem};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GridFinControl {
    base: BaseSubsystem,
    control_gains: ControlGains,
    max_authority: f64,
    response_time: f64,
    grid_fin_positions: Vec<f64>,
    deployment_status: bool,
}

impl GridFinControl {
    pub fn new() -> Self {
        Self {
            base: BaseSubsystem::new("Grid Fin Control", 35.0, 18.0, true),
            control_gains: ControlGains::default(),
            max_authority: 25.0,
            response_time: 0.15,
            grid_fin_positions: vec![0.0, 0.0, 0.0, 0.0],
            deployment_status: false,
        }
    }
    
    pub fn deploy_fins(&mut self) -> Result<()> {
        if self.is_operational() {
            self.deployment_status = true;
            Ok(())
        } else {
            Err(crate::errors::MissileError::InvalidOperation(
                "Cannot deploy grid fins - system not operational".to_string()
            ).into())
        }
    }
}

impl Subsystem for GridFinControl {
    fn name(&self) -> &str { &self.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, _delta_time: f64) -> Result<()> { Ok(()) }
    fn is_operational(&self) -> bool { 
        self.base.can_operate() && self.deployment_status
    }
    fn status(&self) -> SubsystemStatus { self.base.status }
    fn shutdown(&mut self) -> Result<()> { 
        self.base.status = SubsystemStatus::Offline;
        Ok(()) 
    }
    fn health(&self) -> f64 { self.base.health }
    fn apply_damage(&mut self, damage: f64) { 
        self.base.apply_damage(damage);
        if damage > 0.5 {
            self.deployment_status = false;
        }
    }
    fn power_consumption(&self) -> f64 { self.base.power_consumption }
    fn mass(&self) -> f64 { self.base.mass }
}

impl ControlSystem for GridFinControl {
    fn apply_control(&mut self, command: Vector3<f64>) -> Result<Vector3<f64>> {
        if !self.is_operational() {
            return Ok(Vector3::zeros());
        }
        
        // Update grid fin positions
        self.grid_fin_positions[0] = command.y.clamp(-1.0, 1.0);  // Pitch
        self.grid_fin_positions[1] = command.z.clamp(-1.0, 1.0);  // Yaw
        self.grid_fin_positions[2] = -command.y.clamp(-1.0, 1.0); // Pitch opposite
        self.grid_fin_positions[3] = -command.z.clamp(-1.0, 1.0); // Yaw opposite
        
        let max_force = self.max_authority * 9.81;
        let effectiveness = self.base.effectiveness();
        let result = command * self.control_gains.proportional * effectiveness;
        
        Ok(if result.magnitude() > max_force {
            result.normalize() * max_force
        } else {
            result
        })
    }
    
    fn max_control_authority(&self) -> f64 { self.max_authority }
    fn response_time(&self) -> f64 { self.response_time }
    fn is_responsive(&self) -> bool { self.is_operational() }
    fn effectiveness(&self) -> f64 { 
        if self.deployment_status {
            self.base.effectiveness()
        } else {
            0.0
        }
    }
    fn set_gains(&mut self, gains: ControlGains) -> Result<()> {
        self.control_gains = gains;
        Ok(())
    }
    fn surface_positions(&self) -> Vec<f64> { self.grid_fin_positions.clone() }
}
