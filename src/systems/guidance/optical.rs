// fmus-missiles: Electro-optical guidance

use super::{GuidanceSystem, BaseGuidanceSystem};
use crate::core::traits::GuidanceType;
use crate::core::target::Target;
use crate::systems::{Subsystem, SubsystemStatus};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElectroOpticalGuidance {
    base: BaseGuidanceSystem,
    camera_resolution: (u32, u32),
    zoom_level: f64,
    target_contrast: f64,
    weather_factor: f64,
    image_processing_active: bool,
}

impl ElectroOpticalGuidance {
    pub fn new() -> Self {
        Self {
            base: BaseGuidanceSystem::new("Electro-Optical", GuidanceType::ElectroOptical, 30000.0, 0.85),
            camera_resolution: (1920, 1080),
            zoom_level: 1.0,
            target_contrast: 0.0,
            weather_factor: 1.0,
            image_processing_active: true,
        }
    }
}

impl Subsystem for ElectroOpticalGuidance {
    fn name(&self) -> &str { &self.base.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, _delta_time: f64) -> Result<()> { 
        // Simulate target contrast detection
        if let Some(_target) = &self.base.target {
            self.target_contrast = 0.6 + rand::random::<f64>() * 0.4;
        }
        Ok(()) 
    }
    fn is_operational(&self) -> bool { 
        self.base.base.can_operate() && self.image_processing_active && self.target_contrast > 0.2
    }
    fn status(&self) -> SubsystemStatus { self.base.base.status }
    fn shutdown(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Offline;
        Ok(()) 
    }
    fn health(&self) -> f64 { self.base.base.health }
    fn apply_damage(&mut self, damage: f64) { self.base.base.apply_damage(damage); }
    fn power_consumption(&self) -> f64 { self.base.base.power_consumption }
    fn mass(&self) -> f64 { self.base.base.mass }
}

impl GuidanceSystem for ElectroOpticalGuidance {
    fn guidance_type(&self) -> GuidanceType { GuidanceType::ElectroOptical }
    fn set_target(&mut self, target: Target) -> Result<()> {
        self.base.target = Some(target);
        self.base.is_locked = true;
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
    fn is_locked(&self) -> bool { self.base.is_locked && self.target_contrast > 0.2 }
    fn accuracy(&self) -> f64 { 
        self.base.accuracy * self.target_contrast * self.weather_factor
    }
    fn max_range(&self) -> f64 { self.base.max_range }
    fn target_in_range(&self, current_position: Vector3<f64>) -> bool {
        self.base.target_accessible(current_position, self.base.target.as_ref().map_or(Vector3::zeros(), |t| t.position()))
    }
    fn update_rate(&self) -> f64 { self.base.update_rate }
    fn reset(&mut self) -> Result<()> {
        self.base.target = None;
        self.base.is_locked = false;
        self.target_contrast = 0.0;
        Ok(())
    }
}
