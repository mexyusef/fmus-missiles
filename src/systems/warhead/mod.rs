// fmus-missiles: Warhead systems

pub mod fragmentation;
pub mod shaped_charge;
pub mod penetrator;
pub mod thermobaric;
pub mod nuclear;
pub mod kinetic;

use crate::core::traits::WarheadType;
use crate::systems::{Subsystem, SubsystemStatus, BaseSubsystem};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

/// Trait for warhead systems
pub trait WarheadSystem: Subsystem {
    /// Get the warhead type
    fn warhead_type(&self) -> WarheadType;
    
    /// Arm the warhead
    fn arm(&mut self) -> Result<()>;
    
    /// Disarm the warhead
    fn disarm(&mut self) -> Result<()>;
    
    /// Check if warhead is armed
    fn is_armed(&self) -> bool;
    
    /// Detonate the warhead
    fn detonate(&mut self) -> Result<DetonationResult>;
    
    /// Get warhead mass in kg
    fn warhead_mass(&self) -> f64;
    
    /// Get explosive mass in kg
    fn explosive_mass(&self) -> f64;
    
    /// Get lethal radius in meters
    fn lethal_radius(&self) -> f64;
    
    /// Get damage radius in meters
    fn damage_radius(&self) -> f64;
    
    /// Check if warhead is ready to detonate
    fn ready_to_detonate(&self) -> bool;
    
    /// Get safety status
    fn safety_status(&self) -> SafetyStatus;
}

/// Factory for creating warhead systems
pub struct WarheadFactory;

impl WarheadFactory {
    pub fn create(warhead_type: WarheadType, mass: f64) -> Result<Box<dyn WarheadSystem>> {
        match warhead_type {
            WarheadType::Fragmentation => Ok(Box::new(fragmentation::FragmentationWarhead::new(mass))),
            WarheadType::ShapedCharge => Ok(Box::new(shaped_charge::ShapedChargeWarhead::new(mass))),
            WarheadType::Penetrator => Ok(Box::new(penetrator::PenetratorWarhead::new(mass))),
            WarheadType::Thermobaric => Ok(Box::new(thermobaric::ThermobaricWarhead::new(mass))),
            WarheadType::Nuclear => Ok(Box::new(nuclear::NuclearWarhead::new(mass))),
            WarheadType::Kinetic => Ok(Box::new(kinetic::KineticWarhead::new(mass))),
            WarheadType::HighExplosive => Ok(Box::new(fragmentation::FragmentationWarhead::new(mass))),
            WarheadType::EMP => Ok(Box::new(fragmentation::FragmentationWarhead::new(mass))),
            WarheadType::Submunition => Ok(Box::new(fragmentation::FragmentationWarhead::new(mass))),
            WarheadType::FragmentationHE => Ok(Box::new(fragmentation::FragmentationWarhead::new(mass))),
            WarheadType::ArmorPiercing => Ok(Box::new(shaped_charge::ShapedChargeWarhead::new(mass))),
            WarheadType::Custom(_) => Ok(Box::new(fragmentation::FragmentationWarhead::new(mass))),
        }
    }
}

/// Warhead safety status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SafetyStatus {
    Safe,
    Armed,
    ReadyToDetonate,
    Detonated,
    Safed,
    Failed,
}

/// Result of warhead detonation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetonationResult {
    pub warhead_type: WarheadType,
    pub explosive_yield: f64, // TNT equivalent in kg
    pub fragment_count: u32,
    pub fragment_velocity: f64, // m/s
    pub blast_pressure: f64, // kPa
    pub lethal_radius: f64, // meters
    pub damage_radius: f64, // meters
    pub penetration_capability: f64, // mm RHA
    pub thermal_effect: f64, // kJ/m²
    pub electromagnetic_pulse: bool,
    pub radiation_dose: f64, // Gy (for nuclear warheads)
}

impl Default for DetonationResult {
    fn default() -> Self {
        Self {
            warhead_type: WarheadType::Fragmentation,
            explosive_yield: 0.0,
            fragment_count: 0,
            fragment_velocity: 0.0,
            blast_pressure: 0.0,
            lethal_radius: 0.0,
            damage_radius: 0.0,
            penetration_capability: 0.0,
            thermal_effect: 0.0,
            electromagnetic_pulse: false,
            radiation_dose: 0.0,
        }
    }
}

/// Base warhead system implementation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaseWarheadSystem {
    pub base: BaseSubsystem,
    pub warhead_type: WarheadType,
    pub warhead_mass: f64,
    pub explosive_mass: f64,
    pub is_armed: bool,
    pub safety_status: SafetyStatus,
    pub arming_delay: f64, // seconds
    pub time_since_launch: f64,
    pub minimum_arming_distance: f64, // meters
    pub distance_traveled: f64,
    pub self_destruct_timer: Option<f64>,
    pub detonated: bool,
}

impl BaseWarheadSystem {
    pub fn new(name: &str, warhead_type: WarheadType, warhead_mass: f64, explosive_mass: f64) -> Self {
        Self {
            base: BaseSubsystem::new(name, 5.0, warhead_mass, true),
            warhead_type,
            warhead_mass,
            explosive_mass,
            is_armed: false,
            safety_status: SafetyStatus::Safe,
            arming_delay: 2.0, // 2 seconds minimum
            time_since_launch: 0.0,
            minimum_arming_distance: 100.0, // 100 meters minimum
            distance_traveled: 0.0,
            self_destruct_timer: None,
            detonated: false,
        }
    }
    
    /// Update warhead state based on flight time and distance
    pub fn update_arming_state(&mut self, delta_time: f64, velocity: f64) {
        if self.detonated {
            return;
        }
        
        self.time_since_launch += delta_time;
        self.distance_traveled += velocity * delta_time;
        
        // Check arming conditions
        if !self.is_armed && 
           self.time_since_launch >= self.arming_delay && 
           self.distance_traveled >= self.minimum_arming_distance &&
           self.base.can_operate() {
            self.is_armed = true;
            self.safety_status = SafetyStatus::Armed;
        }
        
        // Check self-destruct timer
        if let Some(timer) = self.self_destruct_timer {
            if self.time_since_launch >= timer {
                self.safety_status = SafetyStatus::ReadyToDetonate;
            }
        }
    }
    
    /// Set self-destruct timer
    pub fn set_self_destruct_timer(&mut self, time: f64) {
        self.self_destruct_timer = Some(time);
    }
    
    /// Calculate basic detonation effects
    pub fn calculate_basic_effects(&self) -> DetonationResult {
        let tnt_equivalent = self.explosive_mass * match self.warhead_type {
            WarheadType::Fragmentation => 1.0,
            WarheadType::ShapedCharge => 0.8,
            WarheadType::Penetrator => 0.6,
            WarheadType::Thermobaric => 1.5,
            WarheadType::Nuclear => 1000000.0, // 1 MT per kg (simplified)
            WarheadType::Kinetic => 0.0, // No explosive
            WarheadType::HighExplosive => 1.0,
            WarheadType::EMP => 0.0, // No explosive
            WarheadType::Submunition => 0.8,
            WarheadType::FragmentationHE => 1.2,
            WarheadType::ArmorPiercing => 1.5,
            WarheadType::Custom(_) => 1.0,
        };
        
        let lethal_radius = (tnt_equivalent / 10.0).sqrt() * 5.0; // Simplified calculation
        let damage_radius = lethal_radius * 2.0;
        
        DetonationResult {
            warhead_type: self.warhead_type.clone(),
            explosive_yield: tnt_equivalent,
            fragment_count: (self.explosive_mass * 1000.0) as u32,
            fragment_velocity: 1500.0,
            blast_pressure: tnt_equivalent * 100.0 / (lethal_radius * lethal_radius),
            lethal_radius,
            damage_radius,
            penetration_capability: match self.warhead_type {
                WarheadType::ShapedCharge => self.explosive_mass * 100.0,
                WarheadType::Penetrator => self.warhead_mass * 50.0,
                _ => 10.0,
            },
            thermal_effect: tnt_equivalent * 1000.0,
            electromagnetic_pulse: matches!(self.warhead_type, WarheadType::Nuclear),
            radiation_dose: if matches!(self.warhead_type, WarheadType::Nuclear) {
                tnt_equivalent * 0.001
            } else {
                0.0
            },
        }
    }
}

/// Common warhead operations
pub trait WarheadOperations {
    /// Calculate fragment pattern for fragmentation warheads
    fn calculate_fragment_pattern(&self, fragment_count: u32) -> Vec<Fragment> {
        let mut fragments = Vec::new();
        let angle_step = 360.0 / fragment_count as f64;
        
        for i in 0..fragment_count {
            let angle = i as f64 * angle_step;
            let velocity_variation = 0.8 + rand::random::<f64>() * 0.4; // ±20% variation
            
            fragments.push(Fragment {
                direction: Vector3::new(
                    angle.to_radians().cos(),
                    angle.to_radians().sin(),
                    (rand::random::<f64>() - 0.5) * 0.2, // Small vertical component
                ),
                velocity: 1500.0 * velocity_variation,
                mass: 0.001, // 1 gram fragments
                energy: 0.0,
            });
        }
        
        fragments
    }
    
    /// Calculate blast effects
    fn calculate_blast_effects(&self, explosive_mass: f64, distance: f64) -> BlastEffects {
        let tnt_equivalent = explosive_mass;
        let scaled_distance = distance / tnt_equivalent.powf(1.0/3.0);
        
        // Simplified blast calculations
        let overpressure = if scaled_distance > 0.1 {
            1000.0 / (scaled_distance * scaled_distance)
        } else {
            10000.0
        };
        
        let impulse = overpressure * 0.01;
        let duration = tnt_equivalent.powf(1.0/3.0) / 340.0;
        
        BlastEffects {
            overpressure,
            impulse,
            duration,
            dynamic_pressure: overpressure * 0.5,
        }
    }
}

/// Fragment from fragmentation warhead
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fragment {
    pub direction: Vector3<f64>,
    pub velocity: f64,
    pub mass: f64,
    pub energy: f64,
}

/// Blast effects from explosion
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlastEffects {
    pub overpressure: f64, // kPa
    pub impulse: f64, // kPa·s
    pub duration: f64, // seconds
    pub dynamic_pressure: f64, // kPa
}
