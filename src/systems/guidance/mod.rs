// fmus-missiles: Guidance systems

pub mod inertial;
pub mod gps;
pub mod terrain;
pub mod laser;
pub mod ir;
pub mod radar;
pub mod optical;
pub mod acoustic;
pub mod command;

use crate::core::traits::GuidanceType;
use crate::core::target::Target;
use crate::systems::{Subsystem, SubsystemStatus, BaseSubsystem};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

/// Trait for guidance systems
pub trait GuidanceSystem: Subsystem {
    /// Get the guidance type
    fn guidance_type(&self) -> GuidanceType;
    
    /// Set the target for guidance
    fn set_target(&mut self, target: Target) -> Result<()>;
    
    /// Get the current target
    fn target(&self) -> Option<&Target>;
    
    /// Calculate guidance commands (acceleration vector)
    fn calculate_guidance(&mut self, current_position: Vector3<f64>, current_velocity: Vector3<f64>) -> Result<Vector3<f64>>;
    
    /// Check if guidance is locked onto target
    fn is_locked(&self) -> bool;
    
    /// Get guidance accuracy (0.0 - 1.0)
    fn accuracy(&self) -> f64;
    
    /// Get maximum guidance range in meters
    fn max_range(&self) -> f64;
    
    /// Check if target is within guidance range
    fn target_in_range(&self, current_position: Vector3<f64>) -> bool;
    
    /// Get guidance update rate in Hz
    fn update_rate(&self) -> f64;
    
    /// Reset guidance system
    fn reset(&mut self) -> Result<()>;
}

/// Factory for creating guidance systems
pub struct GuidanceFactory;

impl GuidanceFactory {
    pub fn create(guidance_type: GuidanceType) -> Result<Box<dyn GuidanceSystem>> {
        match guidance_type {
            GuidanceType::Inertial => Ok(Box::new(inertial::InertialGuidance::new())),
            GuidanceType::GPS => Ok(Box::new(gps::GPSGuidance::new())),
            GuidanceType::TerrainMatching => Ok(Box::new(terrain::TerrainMatchingGuidance::new())),
            GuidanceType::Laser => Ok(Box::new(laser::LaserGuidance::new())),
            GuidanceType::Infrared => Ok(Box::new(ir::InfraredGuidance::new())),
            GuidanceType::ActiveRadar => Ok(Box::new(radar::ActiveRadarGuidance::new())),
            GuidanceType::SemiActiveRadar => Ok(Box::new(radar::SemiActiveRadarGuidance::new())),
            GuidanceType::ElectroOptical => Ok(Box::new(optical::ElectroOpticalGuidance::new())),
            GuidanceType::Acoustic => Ok(Box::new(acoustic::AcousticGuidance::new())),
            GuidanceType::Command => Ok(Box::new(command::CommandGuidance::new())),
            GuidanceType::Wire => Ok(Box::new(command::WireGuidance::new())),
            GuidanceType::Passive => Ok(Box::new(radar::PassiveRadarGuidance::new())),
            GuidanceType::MultiMode => Ok(Box::new(MultiModeGuidance::new())),
            GuidanceType::InfraredHoming => Ok(Box::new(ir::InfraredGuidance::new())),
            GuidanceType::LaserGuided => Ok(Box::new(optical::ElectroOpticalGuidance::new())),
            GuidanceType::SatelliteNavigation => Ok(Box::new(gps::GPSGuidance::new())),
            GuidanceType::Custom(_) => Ok(Box::new(inertial::InertialGuidance::new())),
        }
    }
}

/// Base guidance system implementation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaseGuidanceSystem {
    pub base: BaseSubsystem,
    pub guidance_type: GuidanceType,
    pub target: Option<Target>,
    pub is_locked: bool,
    pub accuracy: f64,
    pub max_range: f64,
    pub update_rate: f64,
    pub last_guidance_update: f64,
    pub guidance_gain: f64,
    pub navigation_constant: f64,
}

impl BaseGuidanceSystem {
    pub fn new(name: &str, guidance_type: GuidanceType, max_range: f64, accuracy: f64) -> Self {
        Self {
            base: BaseSubsystem::new(name, 50.0, 5.0, true),
            guidance_type,
            target: None,
            is_locked: false,
            accuracy,
            max_range,
            update_rate: 10.0, // 10 Hz default
            last_guidance_update: 0.0,
            guidance_gain: 3.0,
            navigation_constant: 3.0,
        }
    }
    
    /// Proportional navigation guidance law
    pub fn proportional_navigation(
        &self,
        missile_pos: Vector3<f64>,
        missile_vel: Vector3<f64>,
        target_pos: Vector3<f64>,
        target_vel: Vector3<f64>,
    ) -> Vector3<f64> {
        let range_vector = target_pos - missile_pos;
        let range = range_vector.magnitude();
        
        if range < 1.0 {
            return Vector3::zeros();
        }
        
        let line_of_sight = range_vector.normalize();
        let relative_velocity = target_vel - missile_vel;
        let closing_velocity = -relative_velocity.dot(&line_of_sight);
        
        if closing_velocity <= 0.0 {
            return Vector3::zeros();
        }
        
        // Line of sight rate
        let los_rate = (relative_velocity - relative_velocity.dot(&line_of_sight) * line_of_sight) / range;
        
        // Proportional navigation command
        let acceleration_command = self.navigation_constant * closing_velocity * los_rate;
        
        acceleration_command * self.accuracy * self.base.effectiveness()
    }
    
    /// Check if target is within range and field of view
    pub fn target_accessible(&self, missile_pos: Vector3<f64>, target_pos: Vector3<f64>) -> bool {
        let range = (target_pos - missile_pos).magnitude();
        range <= self.max_range
    }
}

/// Multi-mode guidance system that can switch between different guidance types
#[derive(Debug)]
pub struct MultiModeGuidance {
    base: BaseGuidanceSystem,
    primary_guidance: Box<dyn GuidanceSystem>,
    secondary_guidance: Option<Box<dyn GuidanceSystem>>,
    current_mode: GuidanceMode,
    switch_range: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuidanceMode {
    Primary,
    Secondary,
}

impl MultiModeGuidance {
    pub fn new() -> Self {
        Self {
            base: BaseGuidanceSystem::new("Multi-Mode Guidance", GuidanceType::MultiMode, 50000.0, 0.9),
            primary_guidance: Box::new(inertial::InertialGuidance::new()),
            secondary_guidance: Some(Box::new(ir::InfraredGuidance::new())),
            current_mode: GuidanceMode::Primary,
            switch_range: 5000.0, // Switch to secondary at 5km
        }
    }
    
    pub fn set_primary_guidance(&mut self, guidance: Box<dyn GuidanceSystem>) {
        self.primary_guidance = guidance;
    }
    
    pub fn set_secondary_guidance(&mut self, guidance: Option<Box<dyn GuidanceSystem>>) {
        self.secondary_guidance = guidance;
    }
    
    fn should_switch_mode(&self, current_position: Vector3<f64>) -> bool {
        if let Some(target) = &self.base.target {
            let range = (target.position() - current_position).magnitude();
            match self.current_mode {
                GuidanceMode::Primary => {
                    range <= self.switch_range && self.secondary_guidance.is_some()
                }
                GuidanceMode::Secondary => false, // Don't switch back
            }
        } else {
            false
        }
    }
}

impl Subsystem for MultiModeGuidance {
    fn name(&self) -> &str { &self.base.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Ready;
        self.primary_guidance.initialize()?;
        if let Some(ref mut secondary) = self.secondary_guidance {
            secondary.initialize()?;
        }
        Ok(()) 
    }
    fn update(&mut self, delta_time: f64) -> Result<()> {
        self.primary_guidance.update(delta_time)?;
        if let Some(ref mut secondary) = self.secondary_guidance {
            secondary.update(delta_time)?;
        }
        Ok(())
    }
    fn is_operational(&self) -> bool { 
        self.base.base.can_operate() && self.primary_guidance.is_operational()
    }
    fn status(&self) -> SubsystemStatus { self.base.base.status }
    fn shutdown(&mut self) -> Result<()> { 
        self.primary_guidance.shutdown()?;
        if let Some(ref mut secondary) = self.secondary_guidance {
            secondary.shutdown()?;
        }
        self.base.base.status = SubsystemStatus::Offline;
        Ok(()) 
    }
    fn health(&self) -> f64 { self.base.base.health }
    fn apply_damage(&mut self, damage: f64) { 
        self.base.base.apply_damage(damage);
        self.primary_guidance.apply_damage(damage);
        if let Some(ref mut secondary) = self.secondary_guidance {
            secondary.apply_damage(damage);
        }
    }
    fn power_consumption(&self) -> f64 { 
        let mut total = self.base.base.power_consumption + self.primary_guidance.power_consumption();
        if let Some(ref secondary) = self.secondary_guidance {
            total += secondary.power_consumption();
        }
        total
    }
    fn mass(&self) -> f64 { 
        let mut total = self.base.base.mass + self.primary_guidance.mass();
        if let Some(ref secondary) = self.secondary_guidance {
            total += secondary.mass();
        }
        total
    }
}

impl GuidanceSystem for MultiModeGuidance {
    fn guidance_type(&self) -> GuidanceType { GuidanceType::MultiMode }
    fn set_target(&mut self, target: Target) -> Result<()> {
        self.base.target = Some(target.clone());
        self.primary_guidance.set_target(target.clone())?;
        if let Some(ref mut secondary) = self.secondary_guidance {
            secondary.set_target(target)?;
        }
        Ok(())
    }
    fn target(&self) -> Option<&Target> { self.base.target.as_ref() }
    fn calculate_guidance(&mut self, current_position: Vector3<f64>, current_velocity: Vector3<f64>) -> Result<Vector3<f64>> {
        // Check if we should switch modes
        if self.should_switch_mode(current_position) {
            self.current_mode = GuidanceMode::Secondary;
        }
        
        match self.current_mode {
            GuidanceMode::Primary => {
                self.primary_guidance.calculate_guidance(current_position, current_velocity)
            }
            GuidanceMode::Secondary => {
                if let Some(ref mut secondary) = self.secondary_guidance {
                    secondary.calculate_guidance(current_position, current_velocity)
                } else {
                    self.primary_guidance.calculate_guidance(current_position, current_velocity)
                }
            }
        }
    }
    fn is_locked(&self) -> bool { 
        match self.current_mode {
            GuidanceMode::Primary => self.primary_guidance.is_locked(),
            GuidanceMode::Secondary => {
                self.secondary_guidance.as_ref().map_or(false, |s| s.is_locked())
            }
        }
    }
    fn accuracy(&self) -> f64 { self.base.accuracy }
    fn max_range(&self) -> f64 { self.base.max_range }
    fn target_in_range(&self, current_position: Vector3<f64>) -> bool {
        if let Some(target) = &self.base.target {
            let range = (target.position() - current_position).magnitude();
            range <= self.max_range()
        } else {
            false
        }
    }
    fn update_rate(&self) -> f64 { self.base.update_rate }
    fn reset(&mut self) -> Result<()> {
        self.base.target = None;
        self.base.is_locked = false;
        self.current_mode = GuidanceMode::Primary;
        self.primary_guidance.reset()?;
        if let Some(ref mut secondary) = self.secondary_guidance {
            secondary.reset()?;
        }
        Ok(())
    }
}
