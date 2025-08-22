// fmus-missiles: Radar guidance systems

use super::{GuidanceSystem, BaseGuidanceSystem};
use crate::core::traits::GuidanceType;
use crate::core::target::Target;
use crate::systems::{Subsystem, SubsystemStatus};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveRadarGuidance {
    base: BaseGuidanceSystem,
    radar_power: f64,
    frequency: f64, // GHz
    pulse_repetition_frequency: f64,
    target_rcs: f64,
    jamming_resistance: f64,
    is_jammed: bool,
}

impl ActiveRadarGuidance {
    pub fn new() -> Self {
        Self {
            base: BaseGuidanceSystem::new("Active Radar", GuidanceType::ActiveRadar, 80000.0, 0.9),
            radar_power: 1000.0, // Watts
            frequency: 35.0, // Ka-band
            pulse_repetition_frequency: 1000.0,
            target_rcs: 0.0,
            jamming_resistance: 0.8,
            is_jammed: false,
        }
    }
}

impl Subsystem for ActiveRadarGuidance {
    fn name(&self) -> &str { &self.base.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, _delta_time: f64) -> Result<()> { 
        if let Some(target) = &self.base.target {
            let range = (target.position() - Vector3::zeros()).magnitude();
            self.target_rcs = 5.0 / (range / 1000.0).max(1.0); // Simplified RCS calculation
        }
        Ok(()) 
    }
    fn is_operational(&self) -> bool { 
        self.base.base.can_operate() && !self.is_jammed && self.target_rcs > 0.1
    }
    fn status(&self) -> SubsystemStatus { self.base.base.status }
    fn shutdown(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Offline;
        Ok(()) 
    }
    fn health(&self) -> f64 { self.base.base.health }
    fn apply_damage(&mut self, damage: f64) { 
        self.base.base.apply_damage(damage);
        self.radar_power *= (1.0 - damage * 0.5).max(0.1);
    }
    fn power_consumption(&self) -> f64 { self.base.base.power_consumption + self.radar_power }
    fn mass(&self) -> f64 { self.base.base.mass }
}

impl GuidanceSystem for ActiveRadarGuidance {
    fn guidance_type(&self) -> GuidanceType { GuidanceType::ActiveRadar }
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
    fn is_locked(&self) -> bool { self.base.is_locked && !self.is_jammed }
    fn accuracy(&self) -> f64 { 
        if self.is_jammed {
            0.2
        } else {
            self.base.accuracy * (self.target_rcs / (self.target_rcs + 1.0))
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
        self.target_rcs = 0.0;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemiActiveRadarGuidance {
    base: BaseGuidanceSystem,
    illuminator_frequency: f64,
    receiver_sensitivity: f64,
    illumination_detected: bool,
}

impl SemiActiveRadarGuidance {
    pub fn new() -> Self {
        Self {
            base: BaseGuidanceSystem::new("Semi-Active Radar", GuidanceType::SemiActiveRadar, 60000.0, 0.88),
            illuminator_frequency: 10.0, // X-band
            receiver_sensitivity: -110.0, // dBm
            illumination_detected: false,
        }
    }
}

impl Subsystem for SemiActiveRadarGuidance {
    fn name(&self) -> &str { &self.base.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, _delta_time: f64) -> Result<()> { 
        // Simulate illumination detection
        self.illumination_detected = rand::random::<f64>() > 0.2;
        Ok(()) 
    }
    fn is_operational(&self) -> bool { 
        self.base.base.can_operate() && self.illumination_detected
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

impl GuidanceSystem for SemiActiveRadarGuidance {
    fn guidance_type(&self) -> GuidanceType { GuidanceType::SemiActiveRadar }
    fn set_target(&mut self, target: Target) -> Result<()> {
        self.base.target = Some(target);
        self.base.is_locked = self.illumination_detected;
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
    fn is_locked(&self) -> bool { self.base.is_locked && self.illumination_detected }
    fn accuracy(&self) -> f64 { 
        if self.illumination_detected {
            self.base.accuracy
        } else {
            0.1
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
        self.illumination_detected = false;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PassiveRadarGuidance {
    base: BaseGuidanceSystem,
    emission_detected: bool,
    emission_frequency: f64,
    emission_strength: f64,
}

impl PassiveRadarGuidance {
    pub fn new() -> Self {
        Self {
            base: BaseGuidanceSystem::new("Passive Radar", GuidanceType::Passive, 40000.0, 0.75),
            emission_detected: false,
            emission_frequency: 0.0,
            emission_strength: 0.0,
        }
    }
}

impl Subsystem for PassiveRadarGuidance {
    fn name(&self) -> &str { &self.base.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, _delta_time: f64) -> Result<()> { 
        // Simulate emission detection
        self.emission_detected = rand::random::<f64>() > 0.3;
        if self.emission_detected {
            self.emission_frequency = 3.0 + rand::random::<f64>() * 15.0; // 3-18 GHz
            self.emission_strength = 0.5 + rand::random::<f64>() * 0.5;
        }
        Ok(()) 
    }
    fn is_operational(&self) -> bool { 
        self.base.base.can_operate() && self.emission_detected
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

impl GuidanceSystem for PassiveRadarGuidance {
    fn guidance_type(&self) -> GuidanceType { GuidanceType::Passive }
    fn set_target(&mut self, target: Target) -> Result<()> {
        self.base.target = Some(target);
        self.base.is_locked = self.emission_detected;
        Ok(())
    }
    fn target(&self) -> Option<&Target> { self.base.target.as_ref() }
    fn calculate_guidance(&mut self, current_position: Vector3<f64>, current_velocity: Vector3<f64>) -> Result<Vector3<f64>> {
        if let Some(target) = &self.base.target {
            let target_pos = target.position();
            let guidance = self.base.proportional_navigation(current_position, current_velocity, target_pos, Vector3::zeros());
            Ok(guidance * self.emission_strength)
        } else {
            Ok(Vector3::zeros())
        }
    }
    fn is_locked(&self) -> bool { self.base.is_locked && self.emission_detected }
    fn accuracy(&self) -> f64 { 
        if self.emission_detected {
            self.base.accuracy * self.emission_strength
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
        self.emission_detected = false;
        Ok(())
    }
}
