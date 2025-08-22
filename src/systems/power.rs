// fmus-missiles: Power systems

use crate::systems::{Subsystem, SubsystemStatus, BaseSubsystem};
use crate::errors::Result;
use serde::{Serialize, Deserialize};

pub trait PowerSystem: Subsystem {
    fn available_power(&self) -> f64;
    fn power_consumption(&self) -> f64;
    fn battery_level(&self) -> f64;
    fn estimated_runtime(&self) -> f64;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatteryPowerSystem {
    base: BaseSubsystem,
    battery_capacity: f64, // Wh
    current_charge: f64, // Wh
    max_output_power: f64, // W
    current_consumption: f64, // W
}

impl BatteryPowerSystem {
    pub fn new() -> Self {
        Self {
            base: BaseSubsystem::new("Battery Power", 0.0, 8.0, true),
            battery_capacity: 500.0, // 500 Wh
            current_charge: 500.0,
            max_output_power: 1000.0, // 1 kW
            current_consumption: 0.0,
        }
    }
}

impl Subsystem for BatteryPowerSystem {
    fn name(&self) -> &str { &self.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, delta_time: f64) -> Result<()> {
        // Discharge battery based on consumption
        let energy_consumed = self.current_consumption * delta_time / 3600.0; // Convert to Wh
        self.current_charge = (self.current_charge - energy_consumed).max(0.0);
        
        if self.current_charge <= 0.0 {
            self.base.status = SubsystemStatus::Failed;
        }
        
        Ok(())
    }
    fn is_operational(&self) -> bool { 
        self.base.can_operate() && self.current_charge > 0.0
    }
    fn status(&self) -> SubsystemStatus { self.base.status }
    fn shutdown(&mut self) -> Result<()> { 
        self.base.status = SubsystemStatus::Offline;
        Ok(()) 
    }
    fn health(&self) -> f64 { self.base.health }
    fn apply_damage(&mut self, damage: f64) { 
        self.base.apply_damage(damage);
        self.max_output_power *= (1.0 - damage * 0.4).max(0.2);
    }
    fn power_consumption(&self) -> f64 { 0.0 } // Power system doesn't consume power from itself
    fn mass(&self) -> f64 { self.base.mass }
}

impl PowerSystem for BatteryPowerSystem {
    fn available_power(&self) -> f64 {
        if self.is_operational() {
            (self.max_output_power - self.current_consumption).max(0.0) * self.base.effectiveness()
        } else {
            0.0
        }
    }
    fn power_consumption(&self) -> f64 { self.current_consumption }
    fn battery_level(&self) -> f64 { 
        if self.battery_capacity > 0.0 {
            self.current_charge / self.battery_capacity
        } else {
            0.0
        }
    }
    fn estimated_runtime(&self) -> f64 {
        if self.current_consumption > 0.0 {
            self.current_charge / self.current_consumption * 3600.0 // Convert to seconds
        } else {
            f64::INFINITY
        }
    }
}
