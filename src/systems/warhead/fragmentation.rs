// fmus-missiles: Fragmentation warhead

use super::{WarheadSystem, BaseWarheadSystem, WarheadOperations, DetonationResult, SafetyStatus};
use crate::core::traits::WarheadType;
use crate::systems::{Subsystem, SubsystemStatus};
use crate::errors::Result;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FragmentationWarhead {
    base: BaseWarheadSystem,
    fragment_count: u32,
    fragment_mass: f64,
    fragment_velocity: f64,
    casing_material: String,
    preformed_fragments: bool,
}

impl FragmentationWarhead {
    pub fn new(warhead_mass: f64) -> Self {
        let explosive_mass = warhead_mass * 0.6; // 60% explosive, 40% casing
        
        Self {
            base: BaseWarheadSystem::new("Fragmentation Warhead", WarheadType::Fragmentation, warhead_mass, explosive_mass),
            fragment_count: (warhead_mass * 2000.0) as u32, // 2000 fragments per kg
            fragment_mass: 0.001, // 1 gram per fragment
            fragment_velocity: 1500.0, // m/s
            casing_material: "Steel".to_string(),
            preformed_fragments: false,
        }
    }
    
    pub fn new_preformed(warhead_mass: f64) -> Self {
        let mut warhead = Self::new(warhead_mass);
        warhead.preformed_fragments = true;
        warhead.fragment_velocity = 1800.0; // Higher velocity for preformed fragments
        warhead.fragment_count = (warhead_mass * 1500.0) as u32; // Fewer but more effective
        warhead
    }
}

impl WarheadOperations for FragmentationWarhead {}

impl Subsystem for FragmentationWarhead {
    fn name(&self) -> &str { &self.base.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, delta_time: f64) -> Result<()> {
        self.base.update_arming_state(delta_time, 200.0); // Assume 200 m/s velocity
        Ok(())
    }
    fn is_operational(&self) -> bool { 
        self.base.base.can_operate() && !self.base.detonated
    }
    fn status(&self) -> SubsystemStatus { self.base.base.status }
    fn shutdown(&mut self) -> Result<()> { 
        self.base.safety_status = SafetyStatus::Safed;
        self.base.base.status = SubsystemStatus::Offline;
        Ok(()) 
    }
    fn health(&self) -> f64 { self.base.base.health }
    fn apply_damage(&mut self, damage: f64) { 
        self.base.base.apply_damage(damage);
        if damage > 0.8 {
            // High damage might cause premature detonation
            if rand::random::<f64>() < 0.1 {
                self.base.safety_status = SafetyStatus::ReadyToDetonate;
            }
        }
    }
    fn power_consumption(&self) -> f64 { self.base.base.power_consumption }
    fn mass(&self) -> f64 { self.base.warhead_mass }
}

impl WarheadSystem for FragmentationWarhead {
    fn warhead_type(&self) -> WarheadType { WarheadType::Fragmentation }
    
    fn arm(&mut self) -> Result<()> {
        if self.base.time_since_launch >= self.base.arming_delay &&
           self.base.distance_traveled >= self.base.minimum_arming_distance {
            self.base.is_armed = true;
            self.base.safety_status = SafetyStatus::Armed;
            Ok(())
        } else {
            Err(crate::errors::MissileError::InvalidOperation(
                "Arming conditions not met".to_string()
            ).into())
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
            return Err(crate::errors::MissileError::InvalidOperation(
                "Warhead not ready to detonate".to_string()
            ).into());
        }
        
        self.base.detonated = true;
        self.base.safety_status = SafetyStatus::Detonated;
        
        let mut result = self.base.calculate_basic_effects();
        
        // Fragmentation-specific effects
        result.fragment_count = self.fragment_count;
        result.fragment_velocity = self.fragment_velocity;
        
        if self.preformed_fragments {
            result.fragment_velocity *= 1.2;
            result.lethal_radius *= 1.1;
        }
        
        Ok(result)
    }
    
    fn warhead_mass(&self) -> f64 { self.base.warhead_mass }
    fn explosive_mass(&self) -> f64 { self.base.explosive_mass }
    
    fn lethal_radius(&self) -> f64 {
        let base_radius = (self.base.explosive_mass / 10.0).sqrt() * 8.0;
        if self.preformed_fragments {
            base_radius * 1.1
        } else {
            base_radius
        }
    }
    
    fn damage_radius(&self) -> f64 { self.lethal_radius() * 2.5 }
    
    fn ready_to_detonate(&self) -> bool {
        self.base.is_armed && 
        !self.base.detonated && 
        self.base.base.can_operate() &&
        matches!(self.base.safety_status, SafetyStatus::Armed | SafetyStatus::ReadyToDetonate)
    }
    
    fn safety_status(&self) -> SafetyStatus { self.base.safety_status }
}
