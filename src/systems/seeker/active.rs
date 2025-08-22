// fmus-missiles: Active radar seeker

use super::{SeekerSystem, BaseSeekerSystem, SeekerOperations};
use crate::core::traits::GuidanceType;
use crate::core::target::Target;
use crate::systems::{Subsystem, SubsystemStatus};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveRadarSeeker {
    base: BaseSeekerSystem,
    transmit_power: f64,
    frequency: f64,
    pulse_width: f64,
    prf: f64, // Pulse repetition frequency
    antenna_gain: f64,
    receiver_sensitivity: f64,
    range_resolution: f64,
    doppler_processing: bool,
}

impl ActiveRadarSeeker {
    pub fn new() -> Self {
        Self {
            base: BaseSeekerSystem::new("Active Radar Seeker", GuidanceType::ActiveRadar, 4.0, 50000.0),
            transmit_power: 500.0, // Watts
            frequency: 35.0, // GHz (Ka-band)
            pulse_width: 1e-6, // 1 microsecond
            prf: 1000.0, // 1 kHz
            antenna_gain: 30.0, // dB
            receiver_sensitivity: -110.0, // dBm
            range_resolution: 1.0, // meters
            doppler_processing: true,
        }
    }
}

impl SeekerOperations for ActiveRadarSeeker {}

impl Subsystem for ActiveRadarSeeker {
    fn name(&self) -> &str { &self.base.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, delta_time: f64) -> Result<()> {
        if !self.base.is_locked {
            self.base.execute_search_pattern(delta_time);
        }
        Ok(())
    }
    fn is_operational(&self) -> bool { self.base.base.can_operate() }
    fn status(&self) -> SubsystemStatus { self.base.base.status }
    fn shutdown(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Offline;
        Ok(()) 
    }
    fn health(&self) -> f64 { self.base.base.health }
    fn apply_damage(&mut self, damage: f64) { 
        self.base.base.apply_damage(damage);
        self.transmit_power *= (1.0 - damage * 0.3).max(0.1);
    }
    fn power_consumption(&self) -> f64 { self.base.base.power_consumption + self.transmit_power }
    fn mass(&self) -> f64 { self.base.base.mass }
}

impl SeekerSystem for ActiveRadarSeeker {
    fn seeker_type(&self) -> GuidanceType { self.base.seeker_type.clone() }
    fn search(&mut self) -> Result<Vec<Target>> {
        Ok(self.detect_targets_in_environment(Vector3::zeros(), Vector3::new(1.0, 0.0, 0.0)))
    }
    fn lock_target(&mut self, target: &Target) -> Result<()> {
        self.base.current_target = Some(target.clone());
        self.base.is_locked = true;
        Ok(())
    }
    fn track_target(&mut self) -> Result<Option<Vector3<f64>>> {
        if let Some(target) = &self.base.current_target {
            Ok(Some(target.position()))
        } else {
            Ok(None)
        }
    }
    fn is_locked(&self) -> bool { self.base.is_locked }
    fn current_target(&self) -> Option<&Target> { self.base.current_target.as_ref() }
    fn field_of_view(&self) -> f64 { self.base.field_of_view }
    fn max_detection_range(&self) -> f64 { self.base.max_detection_range }
    fn gimbal_limits(&self) -> f64 { self.base.gimbal_limits }
    fn gimbal_angle(&self) -> f64 { self.base.current_gimbal_angle }
    fn set_gimbal_angle(&mut self, angle: f64) -> Result<()> {
        if angle.abs() <= self.base.gimbal_limits {
            self.base.current_gimbal_angle = angle;
            Ok(())
        } else {
            Err(crate::errors::MissileError::InvalidOperation(
                "Gimbal angle exceeds limits".to_string()
            ).into())
        }
    }
    fn reset_to_search(&mut self) -> Result<()> {
        self.base.current_target = None;
        self.base.is_locked = false;
        self.base.current_gimbal_angle = 0.0;
        Ok(())
    }
}
