// fmus-missiles: Penetrator warhead

use super::{WarheadSystem, BaseWarheadSystem, WarheadOperations, DetonationResult, SafetyStatus};
use crate::core::traits::WarheadType;
use crate::systems::{Subsystem, SubsystemStatus};
use crate::errors::Result;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PenetratorWarhead {
    base: BaseWarheadSystem,
    penetrator_material: String,
    kinetic_energy: f64,
}

impl PenetratorWarhead {
    pub fn new(warhead_mass: f64) -> Self {
        Self {
            base: BaseWarheadSystem::new("Penetrator Warhead", WarheadType::Penetrator, warhead_mass, warhead_mass * 0.3),
            penetrator_material: "Tungsten".to_string(),
            kinetic_energy: warhead_mass * 1000.0,
        }
    }
}

impl WarheadOperations for PenetratorWarhead {}

impl Subsystem for PenetratorWarhead {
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

impl WarheadSystem for PenetratorWarhead {
    fn warhead_type(&self) -> WarheadType { WarheadType::Penetrator }
    fn arm(&mut self) -> Result<()> { self.base.is_armed = true; Ok(()) }
    fn disarm(&mut self) -> Result<()> { self.base.is_armed = false; Ok(()) }
    fn is_armed(&self) -> bool { self.base.is_armed }
    fn detonate(&mut self) -> Result<DetonationResult> {
        self.base.detonated = true;
        Ok(self.base.calculate_basic_effects())
    }
    fn warhead_mass(&self) -> f64 { self.base.warhead_mass }
    fn explosive_mass(&self) -> f64 { self.base.explosive_mass }
    fn lethal_radius(&self) -> f64 { 2.0 }
    fn damage_radius(&self) -> f64 { 8.0 }
    fn ready_to_detonate(&self) -> bool { self.base.is_armed && !self.base.detonated }
    fn safety_status(&self) -> SafetyStatus { self.base.safety_status }
}
