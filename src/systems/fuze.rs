// fmus-missiles: Fuze systems

use crate::systems::{Subsystem, SubsystemStatus, BaseSubsystem};
use crate::errors::Result;
use serde::{Serialize, Deserialize};

pub trait FuzeSystem: Subsystem {
    fn arm(&mut self) -> Result<()>;
    fn is_armed(&self) -> bool;
    fn should_detonate(&self, range_to_target: f64) -> bool;
    fn set_proximity_range(&mut self, range: f64);
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProximityFuze {
    base: BaseSubsystem,
    is_armed: bool,
    proximity_range: f64,
    radar_frequency: f64,
    sensitivity: f64,
}

impl ProximityFuze {
    pub fn new() -> Self {
        Self {
            base: BaseSubsystem::new("Proximity Fuze", 10.0, 1.0, true),
            is_armed: false,
            proximity_range: 8.0, // meters
            radar_frequency: 24.0, // GHz
            sensitivity: 0.8,
        }
    }
}

impl Subsystem for ProximityFuze {
    fn name(&self) -> &str { &self.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, _delta_time: f64) -> Result<()> { Ok(()) }
    fn is_operational(&self) -> bool { self.base.can_operate() }
    fn status(&self) -> SubsystemStatus { self.base.status }
    fn shutdown(&mut self) -> Result<()> { 
        self.is_armed = false;
        self.base.status = SubsystemStatus::Offline;
        Ok(()) 
    }
    fn health(&self) -> f64 { self.base.health }
    fn apply_damage(&mut self, damage: f64) { 
        self.base.apply_damage(damage);
        self.sensitivity *= (1.0 - damage * 0.3).max(0.1);
    }
    fn power_consumption(&self) -> f64 { self.base.power_consumption }
    fn mass(&self) -> f64 { self.base.mass }
}

impl FuzeSystem for ProximityFuze {
    fn arm(&mut self) -> Result<()> {
        if self.is_operational() {
            self.is_armed = true;
            Ok(())
        } else {
            Err(crate::errors::MissileError::InvalidOperation("Fuze not operational".to_string()).into())
        }
    }
    fn is_armed(&self) -> bool { self.is_armed }
    fn should_detonate(&self, range_to_target: f64) -> bool {
        self.is_armed && range_to_target <= self.proximity_range * self.sensitivity
    }
    fn set_proximity_range(&mut self, range: f64) {
        self.proximity_range = range.max(1.0).min(50.0);
    }
}
