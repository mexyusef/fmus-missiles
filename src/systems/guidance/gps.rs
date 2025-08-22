// fmus-missiles: GPS guidance system

use super::{GuidanceSystem, BaseGuidanceSystem};
use crate::core::traits::GuidanceType;
use crate::core::target::Target;
use crate::systems::{Subsystem, SubsystemStatus};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GPSGuidance {
    base: BaseGuidanceSystem,
    satellites_visible: u8,
    position_accuracy: f64, // CEP in meters
    jamming_resistance: f64,
    is_jammed: bool,
    target_coordinates: Option<Vector3<f64>>,
}

impl GPSGuidance {
    pub fn new() -> Self {
        Self {
            base: BaseGuidanceSystem::new("GPS Guidance", GuidanceType::GPS, 1000000.0, 0.95),
            satellites_visible: 8,
            position_accuracy: 3.0, // 3 meter CEP
            jamming_resistance: 0.7,
            is_jammed: false,
            target_coordinates: None,
        }
    }
    
    pub fn set_jamming(&mut self, jammed: bool) {
        self.is_jammed = jammed && (rand::random::<f64>() > self.jamming_resistance);
    }
}

impl Subsystem for GPSGuidance {
    fn name(&self) -> &str { &self.base.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, _delta_time: f64) -> Result<()> { Ok(()) }
    fn is_operational(&self) -> bool { 
        self.base.base.can_operate() && !self.is_jammed && self.satellites_visible >= 4
    }
    fn status(&self) -> SubsystemStatus { self.base.base.status }
    fn shutdown(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Offline;
        Ok(()) 
    }
    fn health(&self) -> f64 { self.base.base.health }
    fn apply_damage(&mut self, damage: f64) { 
        self.base.base.apply_damage(damage);
        if damage > 0.5 {
            self.satellites_visible = (self.satellites_visible as f64 * (1.0 - damage)).max(0.0) as u8;
        }
    }
    fn power_consumption(&self) -> f64 { self.base.base.power_consumption }
    fn mass(&self) -> f64 { self.base.base.mass }
}

impl GuidanceSystem for GPSGuidance {
    fn guidance_type(&self) -> GuidanceType { GuidanceType::GPS }
    fn set_target(&mut self, target: Target) -> Result<()> {
        self.base.target = Some(target.clone());
        self.target_coordinates = Some(target.position());
        self.base.is_locked = true;
        Ok(())
    }
    fn target(&self) -> Option<&Target> { self.base.target.as_ref() }
    fn calculate_guidance(&mut self, current_position: Vector3<f64>, current_velocity: Vector3<f64>) -> Result<Vector3<f64>> {
        if let Some(target_pos) = self.target_coordinates {
            Ok(self.base.proportional_navigation(current_position, current_velocity, target_pos, Vector3::zeros()))
        } else {
            Ok(Vector3::zeros())
        }
    }
    fn is_locked(&self) -> bool { self.base.is_locked && !self.is_jammed }
    fn accuracy(&self) -> f64 { 
        if self.is_jammed {
            0.1
        } else {
            self.base.accuracy * (1.0 / (1.0 + self.position_accuracy / 10.0))
        }
    }
    fn max_range(&self) -> f64 { self.base.max_range }
    fn target_in_range(&self, _current_position: Vector3<f64>) -> bool { true }
    fn update_rate(&self) -> f64 { self.base.update_rate }
    fn reset(&mut self) -> Result<()> {
        self.base.target = None;
        self.base.is_locked = false;
        self.target_coordinates = None;
        Ok(())
    }
}
