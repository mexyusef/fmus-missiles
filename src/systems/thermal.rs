// fmus-missiles: Thermal management systems

use crate::systems::{Subsystem, SubsystemStatus, BaseSubsystem};
use crate::errors::Result;
use serde::{Serialize, Deserialize};

pub trait ThermalSystem: Subsystem {
    fn current_temperature(&self) -> f64;
    fn target_temperature(&self) -> f64;
    fn cooling_capacity(&self) -> f64;
    fn is_overheating(&self) -> bool;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThermalManagementSystem {
    base: BaseSubsystem,
    current_temperature: f64, // Celsius
    target_temperature: f64,
    max_temperature: f64,
    cooling_capacity: f64, // Watts
    heat_generation: f64, // Watts
}

impl ThermalManagementSystem {
    pub fn new() -> Self {
        Self {
            base: BaseSubsystem::new("Thermal Management", 20.0, 4.0, false),
            current_temperature: 20.0, // Room temperature
            target_temperature: 25.0,
            max_temperature: 85.0, // 85°C max
            cooling_capacity: 100.0, // 100W cooling
            heat_generation: 50.0, // 50W heat generation
        }
    }
}

impl Subsystem for ThermalManagementSystem {
    fn name(&self) -> &str { &self.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, delta_time: f64) -> Result<()> {
        // Simple thermal model
        let net_heat = self.heat_generation - self.cooling_capacity * self.base.effectiveness();
        let temperature_change = net_heat * delta_time / 1000.0; // Simplified thermal mass
        
        self.current_temperature += temperature_change;
        
        // Check for overheating
        if self.current_temperature > self.max_temperature {
            self.base.status = SubsystemStatus::Failed;
        }
        
        Ok(())
    }
    fn is_operational(&self) -> bool { 
        self.base.can_operate() && !self.is_overheating()
    }
    fn status(&self) -> SubsystemStatus { self.base.status }
    fn shutdown(&mut self) -> Result<()> { 
        self.base.status = SubsystemStatus::Offline;
        Ok(()) 
    }
    fn health(&self) -> f64 { self.base.health }
    fn apply_damage(&mut self, damage: f64) { 
        self.base.apply_damage(damage);
        self.cooling_capacity *= (1.0 - damage * 0.5).max(0.1);
    }
    fn power_consumption(&self) -> f64 { self.base.power_consumption }
    fn mass(&self) -> f64 { self.base.mass }
}

impl ThermalSystem for ThermalManagementSystem {
    fn current_temperature(&self) -> f64 { self.current_temperature }
    fn target_temperature(&self) -> f64 { self.target_temperature }
    fn cooling_capacity(&self) -> f64 { self.cooling_capacity * self.base.effectiveness() }
    fn is_overheating(&self) -> bool { 
        self.current_temperature > self.max_temperature * 0.9
    }
}
