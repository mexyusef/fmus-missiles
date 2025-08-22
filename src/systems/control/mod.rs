// fmus-missiles: Control systems

pub mod fins;
pub mod thrust_vectoring;
pub mod aerodynamic;
pub mod grid_fins;
pub mod reaction_control;

use crate::systems::{Subsystem, SubsystemStatus, BaseSubsystem};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

/// Trait for control systems
pub trait ControlSystem: Subsystem {
    /// Apply control commands (acceleration vector)
    fn apply_control(&mut self, command: Vector3<f64>) -> Result<Vector3<f64>>;
    
    /// Get maximum control authority (G's)
    fn max_control_authority(&self) -> f64;
    
    /// Get control response time in seconds
    fn response_time(&self) -> f64;
    
    /// Check if control system is responsive
    fn is_responsive(&self) -> bool;
    
    /// Get control effectiveness (0.0 - 1.0)
    fn effectiveness(&self) -> f64;
    
    /// Set control gains
    fn set_gains(&mut self, gains: ControlGains) -> Result<()>;
    
    /// Get current control surface positions
    fn surface_positions(&self) -> Vec<f64>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ControlGains {
    pub proportional: f64,
    pub integral: f64,
    pub derivative: f64,
    pub feedforward: f64,
}

impl Default for ControlGains {
    fn default() -> Self {
        Self {
            proportional: 1.0,
            integral: 0.1,
            derivative: 0.05,
            feedforward: 0.8,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StandardControlSystem {
    base: BaseSubsystem,
    control_gains: ControlGains,
    max_authority: f64,
    response_time: f64,
    control_surfaces: Vec<ControlSurface>,
    autopilot_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ControlSurface {
    pub name: String,
    pub position: f64, // -1.0 to 1.0
    pub max_deflection: f64, // degrees
    pub effectiveness: f64, // 0.0 to 1.0
    pub response_rate: f64, // deg/sec
}

impl StandardControlSystem {
    pub fn new() -> Self {
        let control_surfaces = vec![
            ControlSurface {
                name: "Fin 1".to_string(),
                position: 0.0,
                max_deflection: 30.0,
                effectiveness: 1.0,
                response_rate: 180.0,
            },
            ControlSurface {
                name: "Fin 2".to_string(),
                position: 0.0,
                max_deflection: 30.0,
                effectiveness: 1.0,
                response_rate: 180.0,
            },
            ControlSurface {
                name: "Fin 3".to_string(),
                position: 0.0,
                max_deflection: 30.0,
                effectiveness: 1.0,
                response_rate: 180.0,
            },
            ControlSurface {
                name: "Fin 4".to_string(),
                position: 0.0,
                max_deflection: 30.0,
                effectiveness: 1.0,
                response_rate: 180.0,
            },
        ];
        
        Self {
            base: BaseSubsystem::new("Standard Control", 30.0, 15.0, true),
            control_gains: ControlGains::default(),
            max_authority: 40.0, // 40 G's
            response_time: 0.1, // 100ms
            control_surfaces,
            autopilot_active: true,
        }
    }
    
    fn calculate_control_forces(&self, command: Vector3<f64>) -> Vector3<f64> {
        // Simplified control allocation
        let max_force = self.max_authority * 9.81; // Convert G's to m/s²
        let effectiveness = self.base.effectiveness();
        
        // Apply control gains
        let proportional_response = command * self.control_gains.proportional;
        
        // Limit to maximum authority
        let limited_response = if proportional_response.magnitude() > max_force {
            proportional_response.normalize() * max_force
        } else {
            proportional_response
        };
        
        limited_response * effectiveness
    }
    
    fn update_control_surfaces(&mut self, command: Vector3<f64>, delta_time: f64) {
        // Simplified control surface allocation
        let pitch_command = command.y;
        let yaw_command = command.z;
        let roll_command = command.x;
        
        // Update fin positions based on commands
        for (i, surface) in self.control_surfaces.iter_mut().enumerate() {
            let desired_position = match i {
                0 => pitch_command * 0.5 + yaw_command * 0.5,   // Top-right fin
                1 => -pitch_command * 0.5 + yaw_command * 0.5,  // Bottom-right fin
                2 => -pitch_command * 0.5 - yaw_command * 0.5,  // Bottom-left fin
                3 => pitch_command * 0.5 - yaw_command * 0.5,   // Top-left fin
                _ => 0.0,
            };
            
            // Add roll component
            let total_command = (desired_position + roll_command * 0.2).clamp(-1.0, 1.0);
            
            // Rate limit the surface movement
            let max_change = surface.response_rate * delta_time / surface.max_deflection;
            let position_change = (total_command - surface.position).clamp(-max_change, max_change);
            
            surface.position += position_change;
            surface.position = surface.position.clamp(-1.0, 1.0);
        }
    }
}

impl Subsystem for StandardControlSystem {
    fn name(&self) -> &str { &self.base.name }
    
    fn initialize(&mut self) -> Result<()> { 
        self.base.status = SubsystemStatus::Ready;
        self.autopilot_active = true;
        Ok(()) 
    }
    
    fn update(&mut self, delta_time: f64) -> Result<()> {
        // Update control surface positions (they move towards commanded positions)
        for surface in &mut self.control_surfaces {
            // Simulate surface movement towards commanded position
            let movement_rate = surface.response_rate * delta_time / surface.max_deflection;
            if surface.position.abs() > 0.01 {
                let decay = (surface.position * 0.95).clamp(-1.0, 1.0);
                surface.position = decay;
            }
        }
        Ok(())
    }
    
    fn is_operational(&self) -> bool { 
        self.base.can_operate() && self.autopilot_active
    }
    
    fn status(&self) -> SubsystemStatus { self.base.status }
    
    fn shutdown(&mut self) -> Result<()> { 
        self.autopilot_active = false;
        self.base.status = SubsystemStatus::Offline;
        Ok(()) 
    }
    
    fn health(&self) -> f64 { self.base.health }
    
    fn apply_damage(&mut self, damage: f64) { 
        self.base.apply_damage(damage);
        
        // Damage affects control surface effectiveness
        for surface in &mut self.control_surfaces {
            surface.effectiveness *= (1.0 - damage * 0.3).max(0.1);
            surface.response_rate *= (1.0 - damage * 0.2).max(0.3);
        }
        
        // Severe damage can disable autopilot
        if damage > 0.7 {
            self.autopilot_active = false;
        }
    }
    
    fn power_consumption(&self) -> f64 { self.base.power_consumption }
    fn mass(&self) -> f64 { self.base.mass }
}

impl ControlSystem for StandardControlSystem {
    fn apply_control(&mut self, command: Vector3<f64>) -> Result<Vector3<f64>> {
        if !self.is_operational() {
            return Ok(Vector3::zeros());
        }
        
        // Update control surfaces based on command
        self.update_control_surfaces(command, 0.01); // Assume 10ms update rate
        
        // Calculate resulting control forces
        let control_forces = self.calculate_control_forces(command);
        
        Ok(control_forces)
    }
    
    fn max_control_authority(&self) -> f64 { 
        self.max_authority * self.base.effectiveness()
    }
    
    fn response_time(&self) -> f64 { 
        self.response_time / self.base.effectiveness().max(0.1)
    }
    
    fn is_responsive(&self) -> bool { 
        self.is_operational() && self.base.health > 0.3
    }
    
    fn effectiveness(&self) -> f64 { 
        let surface_effectiveness: f64 = self.control_surfaces.iter()
            .map(|s| s.effectiveness)
            .sum::<f64>() / self.control_surfaces.len() as f64;
        
        self.base.effectiveness() * surface_effectiveness
    }
    
    fn set_gains(&mut self, gains: ControlGains) -> Result<()> {
        self.control_gains = gains;
        Ok(())
    }
    
    fn surface_positions(&self) -> Vec<f64> {
        self.control_surfaces.iter().map(|s| s.position).collect()
    }
}
