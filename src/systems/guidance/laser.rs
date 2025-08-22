// fmus-missiles: Laser guidance system

use super::{GuidanceSystem, BaseGuidanceSystem};
use crate::core::traits::GuidanceType;
use crate::core::target::Target;
use crate::systems::{Subsystem, SubsystemStatus};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaserGuidance {
    base: BaseGuidanceSystem,
    laser_code: u16,
    beam_detected: bool,
    beam_strength: f64,
    atmospheric_attenuation: f64,
}

impl LaserGuidance {
    pub fn new() -> Self {
        Self {
            base: BaseGuidanceSystem::new("Laser Guidance", GuidanceType::Laser, 15000.0, 0.95),
            laser_code: 1688,
            beam_detected: false,
            beam_strength: 0.0,
            atmospheric_attenuation: 0.1,
        }
    }
}

impl Subsystem for LaserGuidance {
    fn name(&self) -> &str { &self.base.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, _delta_time: f64) -> Result<()> { 
        // Simulate laser detection
        self.beam_detected = rand::random::<f64>() > 0.1;
        self.beam_strength = if self.beam_detected { 0.8 } else { 0.0 };
        Ok(()) 
    }
    fn is_operational(&self) -> bool { self.base.base.can_operate() && self.beam_detected }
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

impl GuidanceSystem for LaserGuidance {
    fn guidance_type(&self) -> GuidanceType { GuidanceType::Laser }
    fn set_target(&mut self, target: Target) -> Result<()> {
        self.base.target = Some(target);
        self.base.is_locked = self.beam_detected;
        Ok(())
    }
    fn target(&self) -> Option<&Target> { self.base.target.as_ref() }
    fn calculate_guidance(&mut self, current_position: Vector3<f64>, current_velocity: Vector3<f64>) -> Result<Vector3<f64>> {
        if let Some(target) = &self.base.target {
            let target_pos = target.position();
            let guidance = self.base.proportional_navigation(current_position, current_velocity, target_pos, Vector3::zeros());
            Ok(guidance * self.beam_strength)
        } else {
            Ok(Vector3::zeros())
        }
    }
    fn is_locked(&self) -> bool { self.base.is_locked && self.beam_detected }
    fn accuracy(&self) -> f64 { self.base.accuracy * self.beam_strength }
    fn max_range(&self) -> f64 { self.base.max_range }
    fn target_in_range(&self, current_position: Vector3<f64>) -> bool {
        self.base.target_accessible(current_position, self.base.target.as_ref().map_or(Vector3::zeros(), |t| t.position()))
    }
    fn update_rate(&self) -> f64 { self.base.update_rate }
    fn reset(&mut self) -> Result<()> {
        self.base.target = None;
        self.base.is_locked = false;
        self.beam_detected = false;
        Ok(())
    }
}
