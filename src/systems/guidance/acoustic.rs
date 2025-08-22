// fmus-missiles: Acoustic guidance

use super::{GuidanceSystem, BaseGuidanceSystem};
use crate::core::traits::GuidanceType;
use crate::core::target::Target;
use crate::systems::{Subsystem, SubsystemStatus};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AcousticGuidance {
    base: BaseGuidanceSystem,
    frequency_range: (f64, f64), // Hz
    sound_level_threshold: f64, // dB
    current_sound_level: f64,
    hydrophone_array: Vec<Vector3<f64>>,
}

impl AcousticGuidance {
    pub fn new() -> Self {
        Self {
            base: BaseGuidanceSystem::new("Acoustic Guidance", GuidanceType::Acoustic, 10000.0, 0.7),
            frequency_range: (100.0, 2000.0), // 100 Hz to 2 kHz
            sound_level_threshold: 120.0, // 120 dB
            current_sound_level: 0.0,
            hydrophone_array: vec![
                Vector3::new(0.0, 0.0, 0.0),
                Vector3::new(0.1, 0.0, 0.0),
                Vector3::new(0.0, 0.1, 0.0),
                Vector3::new(0.0, 0.0, 0.1),
            ],
        }
    }
}

impl Subsystem for AcousticGuidance {
    fn name(&self) -> &str { &self.base.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, _delta_time: f64) -> Result<()> { 
        // Simulate acoustic detection
        if let Some(_target) = &self.base.target {
            self.current_sound_level = 100.0 + rand::random::<f64>() * 40.0;
        }
        Ok(()) 
    }
    fn is_operational(&self) -> bool { 
        self.base.base.can_operate() && self.current_sound_level > self.sound_level_threshold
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

impl GuidanceSystem for AcousticGuidance {
    fn guidance_type(&self) -> GuidanceType { GuidanceType::Acoustic }
    fn set_target(&mut self, target: Target) -> Result<()> {
        self.base.target = Some(target);
        self.base.is_locked = self.current_sound_level > self.sound_level_threshold;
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
    fn is_locked(&self) -> bool { 
        self.base.is_locked && self.current_sound_level > self.sound_level_threshold
    }
    fn accuracy(&self) -> f64 { 
        if self.current_sound_level > self.sound_level_threshold {
            self.base.accuracy * ((self.current_sound_level - self.sound_level_threshold) / 20.0).min(1.0)
        } else {
            0.0
        }
    }
    fn max_range(&self) -> f64 { self.base.max_range }
    fn target_in_range(&self, current_position: Vector3<f64>) -> bool {
        self.base.target_accessible(current_position, self.base.target.as_ref().map_or(Vector3::zeros(), |t| t.position()))
    }
    fn update_rate(&self) -> f64 { self.base.update_rate }
    fn reset(&mut self) -> Result<()> {
        self.base.target = None;
        self.base.is_locked = false;
        self.current_sound_level = 0.0;
        Ok(())
    }
}
