// fmus-missiles: Seeker systems

pub mod active;
pub mod semi_active;
pub mod passive;
pub mod multimode;

use crate::core::traits::GuidanceType;
use crate::core::target::Target;
use crate::systems::{Subsystem, SubsystemStatus, BaseSubsystem};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

/// Trait for seeker systems
pub trait SeekerSystem: Subsystem {
    /// Get the seeker type
    fn seeker_type(&self) -> GuidanceType;
    
    /// Search for targets in the field of view
    fn search(&mut self) -> Result<Vec<Target>>;
    
    /// Lock onto a specific target
    fn lock_target(&mut self, target: &Target) -> Result<()>;
    
    /// Track the current target
    fn track_target(&mut self) -> Result<Option<Vector3<f64>>>;
    
    /// Check if seeker is locked onto a target
    fn is_locked(&self) -> bool;
    
    /// Get the current target
    fn current_target(&self) -> Option<&Target>;
    
    /// Get field of view in degrees
    fn field_of_view(&self) -> f64;
    
    /// Get maximum detection range in meters
    fn max_detection_range(&self) -> f64;
    
    /// Get seeker gimbal limits in degrees
    fn gimbal_limits(&self) -> f64;
    
    /// Get current gimbal angle in degrees
    fn gimbal_angle(&self) -> f64;
    
    /// Set gimbal angle
    fn set_gimbal_angle(&mut self, angle: f64) -> Result<()>;
    
    /// Reset seeker to search mode
    fn reset_to_search(&mut self) -> Result<()>;
}

/// Factory for creating seeker systems
pub struct SeekerFactory;

impl SeekerFactory {
    pub fn create(seeker_type: GuidanceType) -> Result<Box<dyn SeekerSystem>> {
        match seeker_type {
            GuidanceType::ActiveRadar => Ok(Box::new(active::ActiveRadarSeeker::new())),
            GuidanceType::SemiActiveRadar => Ok(Box::new(semi_active::SemiActiveRadarSeeker::new())),
            GuidanceType::Infrared => Ok(Box::new(passive::InfraredSeeker::new())),
            GuidanceType::ElectroOptical => Ok(Box::new(passive::ElectroOpticalSeeker::new())),
            GuidanceType::Passive => Ok(Box::new(passive::PassiveRadarSeeker::new())),
            GuidanceType::MultiMode => Ok(Box::new(multimode::MultiModeSeeker::new())),
            _ => Ok(Box::new(passive::InfraredSeeker::new())), // Default fallback
        }
    }
}

/// Base seeker system implementation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaseSeekerSystem {
    pub base: BaseSubsystem,
    pub seeker_type: GuidanceType,
    pub current_target: Option<Target>,
    pub is_locked: bool,
    pub field_of_view: f64,
    pub max_detection_range: f64,
    pub gimbal_limits: f64,
    pub current_gimbal_angle: f64,
    pub search_pattern: SearchPattern,
    pub lock_on_after_launch: bool,
    pub acquisition_time: f64,
    pub tracking_accuracy: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SearchPattern {
    Spiral,
    Raster,
    Sector,
    Conical,
    Fixed,
}

impl BaseSeekerSystem {
    pub fn new(name: &str, seeker_type: GuidanceType, fov: f64, max_range: f64) -> Self {
        Self {
            base: BaseSubsystem::new(name, 80.0, 8.0, true),
            seeker_type,
            current_target: None,
            is_locked: false,
            field_of_view: fov,
            max_detection_range: max_range,
            gimbal_limits: 60.0, // +/- 60 degrees
            current_gimbal_angle: 0.0,
            search_pattern: SearchPattern::Spiral,
            lock_on_after_launch: true,
            acquisition_time: 2.0, // 2 seconds to acquire
            tracking_accuracy: 0.9,
        }
    }
    
    /// Check if a target is within the seeker's field of view
    pub fn target_in_fov(&self, target_position: Vector3<f64>, seeker_position: Vector3<f64>, seeker_orientation: Vector3<f64>) -> bool {
        let to_target = (target_position - seeker_position).normalize();
        let seeker_forward = seeker_orientation.normalize();
        
        let angle = to_target.dot(&seeker_forward).acos().to_degrees();
        angle <= self.field_of_view / 2.0
    }
    
    /// Check if a target is within detection range
    pub fn target_in_range(&self, target_position: Vector3<f64>, seeker_position: Vector3<f64>) -> bool {
        let range = (target_position - seeker_position).magnitude();
        range <= self.max_detection_range
    }
    
    /// Calculate detection probability based on range and target characteristics
    pub fn detection_probability(&self, target: &Target, range: f64) -> f64 {
        let base_prob = match self.seeker_type {
            GuidanceType::ActiveRadar => 0.9,
            GuidanceType::SemiActiveRadar => 0.85,
            GuidanceType::Infrared => 0.8,
            GuidanceType::ElectroOptical => 0.75,
            GuidanceType::Passive => 0.7,
            _ => 0.6,
        };
        
        // Reduce probability with range
        let range_factor = (1.0 - range / self.max_detection_range).max(0.0);
        
        // Apply target characteristics (simplified)
        let target_factor = match target.target_type() {
            crate::core::target::TargetType::Aircraft => 1.0,
            crate::core::target::TargetType::GroundVehicle => 0.8,
            crate::core::target::TargetType::NavalVessel => 1.2,
            crate::core::target::TargetType::Missile => 0.6,
            _ => 0.7,
        };
        
        // Apply health factor
        let health_factor = self.base.effectiveness();
        
        base_prob * range_factor * target_factor * health_factor
    }
    
    /// Execute search pattern
    pub fn execute_search_pattern(&mut self, delta_time: f64) {
        match self.search_pattern {
            SearchPattern::Spiral => {
                // Spiral search pattern
                self.current_gimbal_angle += 30.0 * delta_time; // 30 deg/sec
                if self.current_gimbal_angle > 360.0 {
                    self.current_gimbal_angle -= 360.0;
                }
            }
            SearchPattern::Raster => {
                // Raster scan pattern
                self.current_gimbal_angle += 45.0 * delta_time; // 45 deg/sec
                if self.current_gimbal_angle > self.gimbal_limits {
                    self.current_gimbal_angle = -self.gimbal_limits;
                }
            }
            SearchPattern::Sector => {
                // Sector search within gimbal limits
                self.current_gimbal_angle += 20.0 * delta_time; // 20 deg/sec
                if self.current_gimbal_angle.abs() > self.gimbal_limits {
                    self.current_gimbal_angle = -self.current_gimbal_angle.signum() * self.gimbal_limits;
                }
            }
            SearchPattern::Conical => {
                // Conical scan
                self.current_gimbal_angle += 60.0 * delta_time; // 60 deg/sec
                if self.current_gimbal_angle > 360.0 {
                    self.current_gimbal_angle -= 360.0;
                }
            }
            SearchPattern::Fixed => {
                // No movement, fixed forward look
                self.current_gimbal_angle = 0.0;
            }
        }
    }
}

/// Common seeker operations
pub trait SeekerOperations {
    /// Simulate target detection in environment
    fn detect_targets_in_environment(&self, seeker_position: Vector3<f64>, seeker_orientation: Vector3<f64>) -> Vec<Target> {
        // In a real implementation, this would interface with the simulation environment
        // For now, we'll return a simulated target list
        vec![]
    }
    
    /// Calculate signal-to-noise ratio for detection
    fn calculate_snr(&self, target: &Target, range: f64) -> f64 {
        // Simplified SNR calculation
        let signal_strength = 1000.0 / (range * range); // Inverse square law
        let noise_floor = 0.1;
        signal_strength / noise_floor
    }
    
    /// Apply environmental effects to detection
    fn apply_environmental_effects(&self, base_probability: f64, weather_factor: f64, atmospheric_attenuation: f64) -> f64 {
        base_probability * weather_factor * (1.0 - atmospheric_attenuation)
    }
}

/// Seeker modes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SeekerMode {
    /// Searching for targets
    Search,
    
    /// Acquiring a specific target
    Acquisition,
    
    /// Tracking a locked target
    Track,
    
    /// Lost target, attempting reacquisition
    Reacquisition,
    
    /// Seeker is offline
    Offline,
}

impl Default for SeekerMode {
    fn default() -> Self {
        SeekerMode::Search
    }
}

/// Seeker status information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeekerStatus {
    pub mode: SeekerMode,
    pub is_locked: bool,
    pub gimbal_angle: f64,
    pub field_of_view: f64,
    pub detection_range: f64,
    pub target_count: usize,
    pub signal_strength: f64,
    pub noise_level: f64,
    pub snr: f64,
}

impl Default for SeekerStatus {
    fn default() -> Self {
        Self {
            mode: SeekerMode::Search,
            is_locked: false,
            gimbal_angle: 0.0,
            field_of_view: 2.0,
            detection_range: 10000.0,
            target_count: 0,
            signal_strength: 0.0,
            noise_level: 0.1,
            snr: 0.0,
        }
    }
}
