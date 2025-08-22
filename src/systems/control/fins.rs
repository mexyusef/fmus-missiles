// fmus-missiles: Fin control systems

use super::{ControlSystem, ControlGains, ControlSurface};
use crate::systems::{Subsystem, SubsystemStatus, BaseSubsystem};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FinControlSystem {
    base: BaseSubsystem,
    fins: Vec<Fin>,
    control_gains: ControlGains,
    max_authority: f64,
    response_time: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fin {
    pub surface: ControlSurface,
    pub position_angle: f64, // Position around missile body in degrees
    pub area: f64, // m²
    pub aspect_ratio: f64,
    pub actuator_type: ActuatorType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActuatorType {
    Electric,
    Hydraulic,
    Pneumatic,
    Electromechanical,
}

impl FinControlSystem {
    pub fn new() -> Self {
        let fins = vec![
            Fin {
                surface: ControlSurface {
                    name: "Fin 1".to_string(),
                    position: 0.0,
                    max_deflection: 25.0,
                    effectiveness: 1.0,
                    response_rate: 200.0,
                },
                position_angle: 0.0,
                area: 0.02,
                aspect_ratio: 2.0,
                actuator_type: ActuatorType::Electric,
            },
            Fin {
                surface: ControlSurface {
                    name: "Fin 2".to_string(),
                    position: 0.0,
                    max_deflection: 25.0,
                    effectiveness: 1.0,
                    response_rate: 200.0,
                },
                position_angle: 90.0,
                area: 0.02,
                aspect_ratio: 2.0,
                actuator_type: ActuatorType::Electric,
            },
            Fin {
                surface: ControlSurface {
                    name: "Fin 3".to_string(),
                    position: 0.0,
                    max_deflection: 25.0,
                    effectiveness: 1.0,
                    response_rate: 200.0,
                },
                position_angle: 180.0,
                area: 0.02,
                aspect_ratio: 2.0,
                actuator_type: ActuatorType::Electric,
            },
            Fin {
                surface: ControlSurface {
                    name: "Fin 4".to_string(),
                    position: 0.0,
                    max_deflection: 25.0,
                    effectiveness: 1.0,
                    response_rate: 200.0,
                },
                position_angle: 270.0,
                area: 0.02,
                aspect_ratio: 2.0,
                actuator_type: ActuatorType::Electric,
            },
        ];
        
        Self {
            base: BaseSubsystem::new("Fin Control", 25.0, 12.0, true),
            fins,
            control_gains: ControlGains::default(),
            max_authority: 35.0,
            response_time: 0.05,
        }
    }
}

impl Subsystem for FinControlSystem {
    fn name(&self) -> &str { &self.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, delta_time: f64) -> Result<()> {
        for fin in &mut self.fins {
            // Simulate fin movement
            let movement_rate = fin.surface.response_rate * delta_time / fin.surface.max_deflection;
            if fin.surface.position.abs() > 0.01 {
                fin.surface.position *= 0.98; // Slight decay
            }
        }
        Ok(())
    }
    fn is_operational(&self) -> bool { self.base.can_operate() }
    fn status(&self) -> SubsystemStatus { self.base.status }
    fn shutdown(&mut self) -> Result<()> { 
        self.base.status = SubsystemStatus::Offline;
        Ok(()) 
    }
    fn health(&self) -> f64 { self.base.health }
    fn apply_damage(&mut self, damage: f64) { 
        self.base.apply_damage(damage);
        for fin in &mut self.fins {
            fin.surface.effectiveness *= (1.0 - damage * 0.25).max(0.2);
        }
    }
    fn power_consumption(&self) -> f64 { self.base.power_consumption }
    fn mass(&self) -> f64 { self.base.mass }
}

impl ControlSystem for FinControlSystem {
    fn apply_control(&mut self, command: Vector3<f64>) -> Result<Vector3<f64>> {
        if !self.is_operational() {
            return Ok(Vector3::zeros());
        }
        
        // Allocate commands to fins
        let pitch = command.y;
        let yaw = command.z;
        let roll = command.x;
        
        for (i, fin) in self.fins.iter_mut().enumerate() {
            let angle_rad = fin.position_angle.to_radians();
            let cos_angle = angle_rad.cos();
            let sin_angle = angle_rad.sin();
            
            // Calculate fin command based on position
            let fin_command = pitch * cos_angle + yaw * sin_angle + roll * 0.1;
            fin.surface.position = fin_command.clamp(-1.0, 1.0);
        }
        
        // Calculate resulting forces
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
        let avg_effectiveness: f64 = self.fins.iter()
            .map(|f| f.surface.effectiveness)
            .sum::<f64>() / self.fins.len() as f64;
        self.base.effectiveness() * avg_effectiveness
    }
    fn set_gains(&mut self, gains: ControlGains) -> Result<()> {
        self.control_gains = gains;
        Ok(())
    }
    fn surface_positions(&self) -> Vec<f64> {
        self.fins.iter().map(|f| f.surface.position).collect()
    }
}
