// fmus-missiles: Semi-active radar seeker

use super::{SeekerSystem, BaseSeekerSystem, SeekerOperations};
use crate::core::traits::GuidanceType;
use crate::core::target::Target;
use crate::systems::{Subsystem, SubsystemStatus};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemiActiveRadarSeeker {
    base: BaseSeekerSystem,
    illuminator_frequency: f64,
    receiver_bandwidth: f64,
    illumination_detected: bool,
    signal_strength: f64,
}

impl SemiActiveRadarSeeker {
    pub fn new() -> Self {
        Self {
            base: BaseSeekerSystem::new("Semi-Active Radar Seeker", GuidanceType::SemiActiveRadar, 3.0, 40000.0),
            illuminator_frequency: 10.0, // GHz (X-band)
            receiver_bandwidth: 100.0, // MHz
            illumination_detected: false,
            signal_strength: 0.0,
        }
    }
}

impl SeekerOperations for SemiActiveRadarSeeker {}

impl Subsystem for SemiActiveRadarSeeker {
    fn name(&self) -> &str { &self.base.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, delta_time: f64) -> Result<()> {
        // Simulate illumination detection
        self.illumination_detected = rand::random::<f64>() > 0.3;
        if self.illumination_detected {
            self.signal_strength = 0.7 + rand::random::<f64>() * 0.3;
        } else {
            self.signal_strength = 0.0;
        }
        
        if !self.base.is_locked {
            self.base.execute_search_pattern(delta_time);
        }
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

impl SeekerSystem for SemiActiveRadarSeeker {
    fn seeker_type(&self) -> GuidanceType { self.base.seeker_type.clone() }
    fn search(&mut self) -> Result<Vec<Target>> {
        if self.illumination_detected {
            Ok(self.detect_targets_in_environment(Vector3::zeros(), Vector3::new(1.0, 0.0, 0.0)))
        } else {
            Ok(vec![])
        }
    }
    fn lock_target(&mut self, target: &Target) -> Result<()> {
        if self.illumination_detected {
            self.base.current_target = Some(target.clone());
            self.base.is_locked = true;
            Ok(())
        } else {
            Err(crate::errors::MissileError::InvalidOperation(
                "No illumination detected".to_string()
            ).into())
        }
    }
    fn track_target(&mut self) -> Result<Option<Vector3<f64>>> {
        if self.illumination_detected && self.base.is_locked {
            if let Some(target) = &self.base.current_target {
                Ok(Some(target.position()))
            } else {
                Ok(None)
            }
        } else {
            Ok(None)
        }
    }
    fn is_locked(&self) -> bool { self.base.is_locked && self.illumination_detected }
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
