// fmus-missiles: Passive seekers (IR, EO, Passive Radar)

use super::{SeekerSystem, BaseSeekerSystem, SeekerOperations};
use crate::core::traits::GuidanceType;
use crate::core::target::Target;
use crate::systems::{Subsystem, SubsystemStatus};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InfraredSeeker {
    base: BaseSeekerSystem,
    detector_type: String,
    spectral_band: (f64, f64), // Wavelength range in micrometers
    cooling_required: bool,
    cooler_operational: bool,
    thermal_sensitivity: f64,
    flare_rejection: f64,
}

impl InfraredSeeker {
    pub fn new() -> Self {
        Self {
            base: BaseSeekerSystem::new("Infrared Seeker", GuidanceType::Infrared, 2.5, 25000.0),
            detector_type: "InSb".to_string(),
            spectral_band: (3.0, 5.0), // Mid-wave IR
            cooling_required: true,
            cooler_operational: true,
            thermal_sensitivity: 0.1, // Kelvin
            flare_rejection: 0.8,
        }
    }
}

impl SeekerOperations for InfraredSeeker {}

impl Subsystem for InfraredSeeker {
    fn name(&self) -> &str { &self.base.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Ready;
        self.cooler_operational = true;
        Ok(()) 
    }
    fn update(&mut self, delta_time: f64) -> Result<()> {
        if !self.base.is_locked {
            self.base.execute_search_pattern(delta_time);
        }
        Ok(())
    }
    fn is_operational(&self) -> bool { 
        self.base.base.can_operate() && (!self.cooling_required || self.cooler_operational)
    }
    fn status(&self) -> SubsystemStatus { self.base.base.status }
    fn shutdown(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Offline;
        Ok(()) 
    }
    fn health(&self) -> f64 { self.base.base.health }
    fn apply_damage(&mut self, damage: f64) { 
        self.base.base.apply_damage(damage);
        if damage > 0.4 && self.cooling_required {
            self.cooler_operational = false;
        }
    }
    fn power_consumption(&self) -> f64 { 
        let cooler_power = if self.cooler_operational { 50.0 } else { 0.0 };
        self.base.base.power_consumption + cooler_power
    }
    fn mass(&self) -> f64 { self.base.base.mass }
}

impl SeekerSystem for InfraredSeeker {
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElectroOpticalSeeker {
    base: BaseSeekerSystem,
    camera_resolution: (u32, u32),
    zoom_capability: (f64, f64), // Min, max zoom
    current_zoom: f64,
    image_processing: bool,
    target_recognition: bool,
}

impl ElectroOpticalSeeker {
    pub fn new() -> Self {
        Self {
            base: BaseSeekerSystem::new("Electro-Optical Seeker", GuidanceType::ElectroOptical, 3.0, 20000.0),
            camera_resolution: (1920, 1080),
            zoom_capability: (1.0, 10.0),
            current_zoom: 1.0,
            image_processing: true,
            target_recognition: true,
        }
    }
}

impl SeekerOperations for ElectroOpticalSeeker {}

impl Subsystem for ElectroOpticalSeeker {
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
    fn apply_damage(&mut self, damage: f64) { self.base.base.apply_damage(damage); }
    fn power_consumption(&self) -> f64 { self.base.base.power_consumption }
    fn mass(&self) -> f64 { self.base.base.mass }
}

impl SeekerSystem for ElectroOpticalSeeker {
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
    fn field_of_view(&self) -> f64 { self.base.field_of_view / self.current_zoom }
    fn max_detection_range(&self) -> f64 { self.base.max_detection_range * self.current_zoom }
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
        self.current_zoom = 1.0;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PassiveRadarSeeker {
    base: BaseSeekerSystem,
    frequency_range: (f64, f64), // GHz
    direction_finding_accuracy: f64,
    emission_database: Vec<EmissionSignature>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmissionSignature {
    pub frequency: f64,
    pub pulse_width: f64,
    pub prf: f64,
    pub emitter_type: String,
}

impl PassiveRadarSeeker {
    pub fn new() -> Self {
        Self {
            base: BaseSeekerSystem::new("Passive Radar Seeker", GuidanceType::Passive, 5.0, 60000.0),
            frequency_range: (2.0, 18.0), // 2-18 GHz
            direction_finding_accuracy: 1.0, // 1 degree RMS
            emission_database: vec![
                EmissionSignature {
                    frequency: 3.0,
                    pulse_width: 1e-6,
                    prf: 1000.0,
                    emitter_type: "Search Radar".to_string(),
                },
                EmissionSignature {
                    frequency: 10.0,
                    pulse_width: 0.5e-6,
                    prf: 2000.0,
                    emitter_type: "Fire Control Radar".to_string(),
                },
            ],
        }
    }
}

impl SeekerOperations for PassiveRadarSeeker {}

impl Subsystem for PassiveRadarSeeker {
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
    fn apply_damage(&mut self, damage: f64) { self.base.base.apply_damage(damage); }
    fn power_consumption(&self) -> f64 { self.base.base.power_consumption }
    fn mass(&self) -> f64 { self.base.base.mass }
}

impl SeekerSystem for PassiveRadarSeeker {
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
