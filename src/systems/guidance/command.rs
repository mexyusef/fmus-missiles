// fmus-missiles: Command guidance systems

use super::{GuidanceSystem, BaseGuidanceSystem};
use crate::core::traits::GuidanceType;
use crate::core::target::Target;
use crate::systems::{Subsystem, SubsystemStatus};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandGuidance {
    base: BaseGuidanceSystem,
    command_link_active: bool,
    command_frequency: f64, // MHz
    command_range: f64,
    last_command_time: f64,
    command_timeout: f64,
    current_command: Vector3<f64>,
}

impl CommandGuidance {
    pub fn new() -> Self {
        Self {
            base: BaseGuidanceSystem::new("Command Guidance", GuidanceType::Command, 50000.0, 0.9),
            command_link_active: false,
            command_frequency: 400.0, // 400 MHz
            command_range: 50000.0,
            last_command_time: 0.0,
            command_timeout: 2.0, // 2 seconds
            current_command: Vector3::zeros(),
        }
    }
    
    pub fn send_command(&mut self, command: Vector3<f64>) -> Result<()> {
        if !self.command_link_active {
            return Err(crate::errors::MissileError::InvalidOperation(
                "Command link not active".to_string()
            ).into());
        }
        
        self.current_command = command;
        self.last_command_time = 0.0; // Reset timer
        Ok(())
    }
}

impl Subsystem for CommandGuidance {
    fn name(&self) -> &str { &self.base.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Ready;
        self.command_link_active = true;
        Ok(()) 
    }
    fn update(&mut self, delta_time: f64) -> Result<()> { 
        self.last_command_time += delta_time;
        
        // Check for command timeout
        if self.last_command_time > self.command_timeout {
            self.current_command = Vector3::zeros();
        }
        
        Ok(()) 
    }
    fn is_operational(&self) -> bool { 
        self.base.base.can_operate() && self.command_link_active
    }
    fn status(&self) -> SubsystemStatus { self.base.base.status }
    fn shutdown(&mut self) -> Result<()> { 
        self.command_link_active = false;
        self.base.base.status = SubsystemStatus::Offline;
        Ok(()) 
    }
    fn health(&self) -> f64 { self.base.base.health }
    fn apply_damage(&mut self, damage: f64) { 
        self.base.base.apply_damage(damage);
        if damage > 0.3 {
            self.command_link_active = false;
        }
    }
    fn power_consumption(&self) -> f64 { self.base.base.power_consumption }
    fn mass(&self) -> f64 { self.base.base.mass }
}

impl GuidanceSystem for CommandGuidance {
    fn guidance_type(&self) -> GuidanceType { GuidanceType::Command }
    fn set_target(&mut self, target: Target) -> Result<()> {
        self.base.target = Some(target);
        self.base.is_locked = self.command_link_active;
        Ok(())
    }
    fn target(&self) -> Option<&Target> { self.base.target.as_ref() }
    fn calculate_guidance(&mut self, _current_position: Vector3<f64>, _current_velocity: Vector3<f64>) -> Result<Vector3<f64>> {
        if self.command_link_active && self.last_command_time <= self.command_timeout {
            Ok(self.current_command * self.base.accuracy)
        } else {
            Ok(Vector3::zeros())
        }
    }
    fn is_locked(&self) -> bool { 
        self.base.is_locked && self.command_link_active && self.last_command_time <= self.command_timeout
    }
    fn accuracy(&self) -> f64 { self.base.accuracy }
    fn max_range(&self) -> f64 { self.command_range }
    fn target_in_range(&self, current_position: Vector3<f64>) -> bool {
        // Command guidance range is limited by communication range
        let range_to_origin = current_position.magnitude();
        range_to_origin <= self.command_range
    }
    fn update_rate(&self) -> f64 { self.base.update_rate }
    fn reset(&mut self) -> Result<()> {
        self.base.target = None;
        self.base.is_locked = false;
        self.current_command = Vector3::zeros();
        self.last_command_time = 0.0;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WireGuidance {
    base: BaseGuidanceSystem,
    wire_length: f64,
    wire_remaining: f64,
    wire_intact: bool,
    max_wire_length: f64,
}

impl WireGuidance {
    pub fn new() -> Self {
        Self {
            base: BaseGuidanceSystem::new("Wire Guidance", GuidanceType::Wire, 4000.0, 0.95),
            wire_length: 0.0,
            wire_remaining: 4000.0,
            wire_intact: true,
            max_wire_length: 4000.0,
        }
    }
}

impl Subsystem for WireGuidance {
    fn name(&self) -> &str { &self.base.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, delta_time: f64) -> Result<()> { 
        // Simulate wire deployment
        if self.wire_intact {
            let deployment_rate = 200.0; // 200 m/s
            let deployed = deployment_rate * delta_time;
            self.wire_length += deployed;
            self.wire_remaining = (self.wire_remaining - deployed).max(0.0);
            
            if self.wire_remaining <= 0.0 || self.wire_length >= self.max_wire_length {
                self.wire_intact = false;
            }
        }
        Ok(()) 
    }
    fn is_operational(&self) -> bool { 
        self.base.base.can_operate() && self.wire_intact
    }
    fn status(&self) -> SubsystemStatus { self.base.base.status }
    fn shutdown(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Offline;
        Ok(()) 
    }
    fn health(&self) -> f64 { self.base.base.health }
    fn apply_damage(&mut self, damage: f64) { 
        self.base.base.apply_damage(damage);
        if damage > 0.2 {
            // Wire can be severed by damage
            if rand::random::<f64>() < damage {
                self.wire_intact = false;
            }
        }
    }
    fn power_consumption(&self) -> f64 { self.base.base.power_consumption }
    fn mass(&self) -> f64 { self.base.base.mass }
}

impl GuidanceSystem for WireGuidance {
    fn guidance_type(&self) -> GuidanceType { GuidanceType::Wire }
    fn set_target(&mut self, target: Target) -> Result<()> {
        self.base.target = Some(target);
        self.base.is_locked = self.wire_intact;
        Ok(())
    }
    fn target(&self) -> Option<&Target> { self.base.target.as_ref() }
    fn calculate_guidance(&mut self, current_position: Vector3<f64>, current_velocity: Vector3<f64>) -> Result<Vector3<f64>> {
        if let Some(target) = &self.base.target {
            let target_pos = target.position();
            Ok(self.base.proportional_navigation(current_position, current_velocity, target_pos, Vector3::zeros()))
        } else {
            Ok(Vector3::zeros())
        }
    }
    fn is_locked(&self) -> bool { self.base.is_locked && self.wire_intact }
    fn accuracy(&self) -> f64 { 
        if self.wire_intact {
            self.base.accuracy
        } else {
            0.0
        }
    }
    fn max_range(&self) -> f64 { self.wire_remaining }
    fn target_in_range(&self, current_position: Vector3<f64>) -> bool {
        let range_from_origin = current_position.magnitude();
        range_from_origin <= self.wire_remaining && self.wire_intact
    }
    fn update_rate(&self) -> f64 { self.base.update_rate }
    fn reset(&mut self) -> Result<()> {
        self.base.target = None;
        self.base.is_locked = false;
        self.wire_length = 0.0;
        self.wire_remaining = self.max_wire_length;
        self.wire_intact = true;
        Ok(())
    }
}
