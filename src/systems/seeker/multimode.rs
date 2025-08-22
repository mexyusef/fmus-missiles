// fmus-missiles: Multi-mode seeker

use super::{SeekerSystem, BaseSeekerSystem, SeekerOperations};
use crate::core::traits::GuidanceType;
use crate::core::target::Target;
use crate::systems::{Subsystem, SubsystemStatus};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

#[derive(Debug)]
pub struct MultiModeSeeker {
    base: BaseSeekerSystem,
    primary_seeker: Box<dyn SeekerSystem>,
    secondary_seeker: Option<Box<dyn SeekerSystem>>,
    current_mode: SeekerMode,
    auto_switch: bool,
    switch_range: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeekerMode {
    Primary,
    Secondary,
    Dual,
}

impl MultiModeSeeker {
    pub fn new() -> Self {
        Self {
            base: BaseSeekerSystem::new("Multi-Mode Seeker", GuidanceType::MultiMode, 4.0, 50000.0),
            primary_seeker: Box::new(super::active::ActiveRadarSeeker::new()),
            secondary_seeker: Some(Box::new(super::passive::InfraredSeeker::new())),
            current_mode: SeekerMode::Primary,
            auto_switch: true,
            switch_range: 10000.0, // Switch to secondary at 10km
        }
    }
    
    pub fn set_mode(&mut self, mode: SeekerMode) {
        self.current_mode = mode;
    }
    
    fn should_switch_mode(&self, current_position: Vector3<f64>) -> bool {
        if !self.auto_switch {
            return false;
        }
        
        if let Some(target) = &self.base.current_target {
            let range = (target.position() - current_position).magnitude();
            match self.current_mode {
                SeekerMode::Primary => {
                    range <= self.switch_range && self.secondary_seeker.is_some()
                }
                SeekerMode::Secondary => false, // Don't switch back
                SeekerMode::Dual => false, // Already using both
            }
        } else {
            false
        }
    }
}

impl SeekerOperations for MultiModeSeeker {}

impl Subsystem for MultiModeSeeker {
    fn name(&self) -> &str { &self.base.base.name }
    
    fn initialize(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Ready;
        self.primary_seeker.initialize()?;
        if let Some(ref mut secondary) = self.secondary_seeker {
            secondary.initialize()?;
        }
        Ok(()) 
    }
    
    fn update(&mut self, delta_time: f64) -> Result<()> {
        self.primary_seeker.update(delta_time)?;
        if let Some(ref mut secondary) = self.secondary_seeker {
            secondary.update(delta_time)?;
        }
        
        if !self.base.is_locked {
            self.base.execute_search_pattern(delta_time);
        }
        
        Ok(())
    }
    
    fn is_operational(&self) -> bool { 
        self.base.base.can_operate() && 
        (self.primary_seeker.is_operational() || 
         self.secondary_seeker.as_ref().map_or(false, |s| s.is_operational()))
    }
    
    fn status(&self) -> SubsystemStatus { self.base.base.status }
    
    fn shutdown(&mut self) -> Result<()> { 
        self.primary_seeker.shutdown()?;
        if let Some(ref mut secondary) = self.secondary_seeker {
            secondary.shutdown()?;
        }
        self.base.base.status = SubsystemStatus::Offline;
        Ok(()) 
    }
    
    fn health(&self) -> f64 { self.base.base.health }
    
    fn apply_damage(&mut self, damage: f64) { 
        self.base.base.apply_damage(damage);
        self.primary_seeker.apply_damage(damage);
        if let Some(ref mut secondary) = self.secondary_seeker {
            secondary.apply_damage(damage);
        }
    }
    
    fn power_consumption(&self) -> f64 { 
        let mut total = self.base.base.power_consumption + self.primary_seeker.power_consumption();
        
        match self.current_mode {
            SeekerMode::Primary => {},
            SeekerMode::Secondary | SeekerMode::Dual => {
                if let Some(ref secondary) = self.secondary_seeker {
                    total += secondary.power_consumption();
                }
            }
        }
        
        total
    }
    
    fn mass(&self) -> f64 { 
        let mut total = self.base.base.mass + self.primary_seeker.mass();
        if let Some(ref secondary) = self.secondary_seeker {
            total += secondary.mass();
        }
        total
    }
}

impl SeekerSystem for MultiModeSeeker {
    fn seeker_type(&self) -> GuidanceType { GuidanceType::MultiMode }
    
    fn search(&mut self) -> Result<Vec<Target>> {
        let mut targets = Vec::new();
        
        match self.current_mode {
            SeekerMode::Primary => {
                targets.extend(self.primary_seeker.search()?);
            }
            SeekerMode::Secondary => {
                if let Some(ref mut secondary) = self.secondary_seeker {
                    targets.extend(secondary.search()?);
                }
            }
            SeekerMode::Dual => {
                targets.extend(self.primary_seeker.search()?);
                if let Some(ref mut secondary) = self.secondary_seeker {
                    targets.extend(secondary.search()?);
                }
            }
        }
        
        Ok(targets)
    }
    
    fn lock_target(&mut self, target: &Target) -> Result<()> {
        self.base.current_target = Some(target.clone());
        
        match self.current_mode {
            SeekerMode::Primary => {
                self.primary_seeker.lock_target(target)?;
            }
            SeekerMode::Secondary => {
                if let Some(ref mut secondary) = self.secondary_seeker {
                    secondary.lock_target(target)?;
                }
            }
            SeekerMode::Dual => {
                self.primary_seeker.lock_target(target)?;
                if let Some(ref mut secondary) = self.secondary_seeker {
                    let _ = secondary.lock_target(target); // Don't fail if secondary can't lock
                }
            }
        }
        
        self.base.is_locked = true;
        Ok(())
    }
    
    fn track_target(&mut self) -> Result<Option<Vector3<f64>>> {
        match self.current_mode {
            SeekerMode::Primary => {
                self.primary_seeker.track_target()
            }
            SeekerMode::Secondary => {
                if let Some(ref mut secondary) = self.secondary_seeker {
                    secondary.track_target()
                } else {
                    Ok(None)
                }
            }
            SeekerMode::Dual => {
                // Use primary, fall back to secondary
                let primary_result = self.primary_seeker.track_target()?;
                if primary_result.is_some() {
                    Ok(primary_result)
                } else if let Some(ref mut secondary) = self.secondary_seeker {
                    secondary.track_target()
                } else {
                    Ok(None)
                }
            }
        }
    }
    
    fn is_locked(&self) -> bool { 
        match self.current_mode {
            SeekerMode::Primary => self.primary_seeker.is_locked(),
            SeekerMode::Secondary => {
                self.secondary_seeker.as_ref().map_or(false, |s| s.is_locked())
            }
            SeekerMode::Dual => {
                self.primary_seeker.is_locked() || 
                self.secondary_seeker.as_ref().map_or(false, |s| s.is_locked())
            }
        }
    }
    
    fn current_target(&self) -> Option<&Target> { self.base.current_target.as_ref() }
    
    fn field_of_view(&self) -> f64 { 
        match self.current_mode {
            SeekerMode::Primary => self.primary_seeker.field_of_view(),
            SeekerMode::Secondary => {
                self.secondary_seeker.as_ref().map_or(0.0, |s| s.field_of_view())
            }
            SeekerMode::Dual => {
                // Return the wider FOV
                let primary_fov = self.primary_seeker.field_of_view();
                let secondary_fov = self.secondary_seeker.as_ref().map_or(0.0, |s| s.field_of_view());
                primary_fov.max(secondary_fov)
            }
        }
    }
    
    fn max_detection_range(&self) -> f64 { 
        match self.current_mode {
            SeekerMode::Primary => self.primary_seeker.max_detection_range(),
            SeekerMode::Secondary => {
                self.secondary_seeker.as_ref().map_or(0.0, |s| s.max_detection_range())
            }
            SeekerMode::Dual => {
                // Return the longer range
                let primary_range = self.primary_seeker.max_detection_range();
                let secondary_range = self.secondary_seeker.as_ref().map_or(0.0, |s| s.max_detection_range());
                primary_range.max(secondary_range)
            }
        }
    }
    
    fn gimbal_limits(&self) -> f64 { self.base.gimbal_limits }
    fn gimbal_angle(&self) -> f64 { self.base.current_gimbal_angle }
    
    fn set_gimbal_angle(&mut self, angle: f64) -> Result<()> {
        if angle.abs() <= self.base.gimbal_limits {
            self.base.current_gimbal_angle = angle;
            self.primary_seeker.set_gimbal_angle(angle)?;
            if let Some(ref mut secondary) = self.secondary_seeker {
                let _ = secondary.set_gimbal_angle(angle); // Don't fail if secondary can't move
            }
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
        self.current_mode = SeekerMode::Primary;
        
        self.primary_seeker.reset_to_search()?;
        if let Some(ref mut secondary) = self.secondary_seeker {
            secondary.reset_to_search()?;
        }
        
        Ok(())
    }
}
