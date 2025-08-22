// fmus-missiles: Infrared guidance system

use super::{GuidanceSystem, BaseGuidanceSystem};
use crate::core::traits::GuidanceType;
use crate::core::target::Target;
use crate::systems::{Subsystem, SubsystemStatus};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InfraredGuidance {
    base: BaseGuidanceSystem,
    ir_signature_threshold: f64,
    current_ir_signature: f64,
    seeker_fov: f64, // Field of view in degrees
    gimbal_limits: f64,
    flare_resistance: f64,
}

impl InfraredGuidance {
    pub fn new() -> Self {
        Self {
            base: BaseGuidanceSystem::new("Infrared Guidance", GuidanceType::Infrared, 25000.0, 0.85),
            ir_signature_threshold: 0.1,
            current_ir_signature: 0.0,
            seeker_fov: 2.0, // 2 degree FOV
            gimbal_limits: 60.0, // +/- 60 degrees
            flare_resistance: 0.7,
        }
    }
}

impl Subsystem for InfraredGuidance {
    fn name(&self) -> &str { &self.base.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, _delta_time: f64) -> Result<()> { 
        // Simulate IR signature detection
        if let Some(target) = &self.base.target {
            let range = (target.position() - Vector3::zeros()).magnitude();
            self.current_ir_signature = (1000.0 / range).min(1.0);
        }
        Ok(()) 
    }
    fn is_operational(&self) -> bool { 
        self.base.base.can_operate() && self.current_ir_signature > self.ir_signature_threshold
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

impl GuidanceSystem for InfraredGuidance {
    fn guidance_type(&self) -> GuidanceType { GuidanceType::Infrared }
    fn set_target(&mut self, target: Target) -> Result<()> {
        self.base.target = Some(target);
        self.base.is_locked = self.current_ir_signature > self.ir_signature_threshold;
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
        self.base.is_locked && self.current_ir_signature > self.ir_signature_threshold
    }
    fn accuracy(&self) -> f64 { 
        self.base.accuracy * (self.current_ir_signature / (self.current_ir_signature + 0.1))
    }
    fn max_range(&self) -> f64 { self.base.max_range }
    fn target_in_range(&self, current_position: Vector3<f64>) -> bool {
        self.base.target_accessible(current_position, self.base.target.as_ref().map_or(Vector3::zeros(), |t| t.position()))
    }
    fn update_rate(&self) -> f64 { self.base.update_rate }
    fn reset(&mut self) -> Result<()> {
        self.base.target = None;
        self.base.is_locked = false;
        self.current_ir_signature = 0.0;
        Ok(())
    }
}
