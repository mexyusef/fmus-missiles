// fmus-missiles: Thermobaric warhead

use super::{WarheadSystem, BaseWarheadSystem, WarheadOperations, DetonationResult, SafetyStatus};
use crate::core::traits::WarheadType;
use crate::systems::{Subsystem, SubsystemStatus};
use crate::errors::Result;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThermobaricWarhead {
    base: BaseWarheadSystem,
}

impl ThermobaricWarhead {
    pub fn new(warhead_mass: f64) -> Self {
        Self {
            base: BaseWarheadSystem::new("Thermobaric Warhead", WarheadType::Thermobaric, warhead_mass, warhead_mass * 0.8),
        }
    }
}

impl WarheadOperations for ThermobaricWarhead {}

impl Subsystem for ThermobaricWarhead {
    fn name(&self) -> &str { &self.base.base.name }
    fn initialize(&mut self) -> Result<()> { self.base.base.status = SubsystemStatus::Ready; Ok(()) }
    fn update(&mut self, delta_time: f64) -> Result<()> { self.base.update_arming_state(delta_time, 200.0); Ok(()) }
    fn is_operational(&self) -> bool { self.base.base.can_operate() && !self.base.detonated }
    fn status(&self) -> SubsystemStatus { self.base.base.status }
    fn shutdown(&mut self) -> Result<()> { self.base.safety_status = SafetyStatus::Safed; Ok(()) }
    fn health(&self) -> f64 { self.base.base.health }
    fn apply_damage(&mut self, damage: f64) { self.base.base.apply_damage(damage); }
    fn power_consumption(&self) -> f64 { self.base.base.power_consumption }
    fn mass(&self) -> f64 { self.base.warhead_mass }
}

impl WarheadSystem for ThermobaricWarhead {
    fn warhead_type(&self) -> WarheadType { WarheadType::Thermobaric }
    fn arm(&mut self) -> Result<()> { self.base.is_armed = true; Ok(()) }
    fn disarm(&mut self) -> Result<()> { self.base.is_armed = false; Ok(()) }
    fn is_armed(&self) -> bool { self.base.is_armed }
    fn detonate(&mut self) -> Result<DetonationResult> {
        self.base.detonated = true;
        let mut result = self.base.calculate_basic_effects();
        result.thermal_effect *= 2.0; // Enhanced thermal effects
        Ok(result)
    }
    fn warhead_mass(&self) -> f64 { self.base.warhead_mass }
    fn explosive_mass(&self) -> f64 { self.base.explosive_mass }
    fn lethal_radius(&self) -> f64 { (self.base.explosive_mass / 5.0).sqrt() * 12.0 }
    fn damage_radius(&self) -> f64 { self.lethal_radius() * 3.0 }
    fn ready_to_detonate(&self) -> bool { self.base.is_armed && !self.base.detonated }
    fn safety_status(&self) -> SafetyStatus { self.base.safety_status }
}
