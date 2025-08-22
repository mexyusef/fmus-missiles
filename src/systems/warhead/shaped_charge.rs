// fmus-missiles: Shaped charge warhead

use super::{WarheadSystem, BaseWarheadSystem, WarheadOperations, DetonationResult, SafetyStatus};
use crate::core::traits::WarheadType;
use crate::systems::{Subsystem, SubsystemStatus};
use crate::errors::Result;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShapedChargeWarhead {
    base: BaseWarheadSystem,
    cone_angle: f64,
    liner_material: String,
    penetration_capability: f64,
    jet_velocity: f64,
}

impl ShapedChargeWarhead {
    pub fn new(warhead_mass: f64) -> Self {
        let explosive_mass = warhead_mass * 0.7;
        
        Self {
            base: BaseWarheadSystem::new("Shaped Charge Warhead", WarheadType::ShapedCharge, warhead_mass, explosive_mass),
            cone_angle: 42.0, // degrees
            liner_material: "Copper".to_string(),
            penetration_capability: explosive_mass * 120.0, // mm RHA
            jet_velocity: 8000.0, // m/s
        }
    }
}

impl WarheadOperations for ShapedChargeWarhead {}

impl Subsystem for ShapedChargeWarhead {
    fn name(&self) -> &str { &self.base.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, delta_time: f64) -> Result<()> {
        self.base.update_arming_state(delta_time, 200.0);
        Ok(())
    }
    fn is_operational(&self) -> bool { self.base.base.can_operate() && !self.base.detonated }
    fn status(&self) -> SubsystemStatus { self.base.base.status }
    fn shutdown(&mut self) -> Result<()> { 
        self.base.safety_status = SafetyStatus::Safed;
        self.base.base.status = SubsystemStatus::Offline;
        Ok(()) 
    }
    fn health(&self) -> f64 { self.base.base.health }
    fn apply_damage(&mut self, damage: f64) { self.base.base.apply_damage(damage); }
    fn power_consumption(&self) -> f64 { self.base.base.power_consumption }
    fn mass(&self) -> f64 { self.base.warhead_mass }
}

impl WarheadSystem for ShapedChargeWarhead {
    fn warhead_type(&self) -> WarheadType { WarheadType::ShapedCharge }
    fn arm(&mut self) -> Result<()> {
        if self.base.time_since_launch >= self.base.arming_delay {
            self.base.is_armed = true;
            self.base.safety_status = SafetyStatus::Armed;
            Ok(())
        } else {
            Err(crate::errors::MissileError::InvalidOperation("Arming conditions not met".to_string()).into())
        }
    }
    fn disarm(&mut self) -> Result<()> {
        self.base.is_armed = false;
        self.base.safety_status = SafetyStatus::Safed;
        Ok(())
    }
    fn is_armed(&self) -> bool { self.base.is_armed }
    fn detonate(&mut self) -> Result<DetonationResult> {
        if !self.ready_to_detonate() {
            return Err(crate::errors::MissileError::InvalidOperation("Warhead not ready".to_string()).into());
        }
        
        self.base.detonated = true;
        self.base.safety_status = SafetyStatus::Detonated;
        
        let mut result = self.base.calculate_basic_effects();
        result.penetration_capability = self.penetration_capability;
        result.fragment_velocity = self.jet_velocity;
        
        Ok(result)
    }
    fn warhead_mass(&self) -> f64 { self.base.warhead_mass }
    fn explosive_mass(&self) -> f64 { self.base.explosive_mass }
    fn lethal_radius(&self) -> f64 { 5.0 } // Small lethal radius, focused penetration
    fn damage_radius(&self) -> f64 { 15.0 }
    fn ready_to_detonate(&self) -> bool {
        self.base.is_armed && !self.base.detonated && self.base.base.can_operate()
    }
    fn safety_status(&self) -> SafetyStatus { self.base.safety_status }
}
