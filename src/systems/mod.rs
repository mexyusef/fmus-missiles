// fmus-missiles: Internal missile subsystems

pub mod propulsion;
pub mod guidance;
pub mod seeker;
pub mod control;
pub mod warhead;
pub mod data_link;
pub mod fuze;
pub mod power;
pub mod thermal;

// Re-export subsystem components
pub use self::propulsion::*;
pub use self::guidance::*;
pub use self::seeker::*;
pub use self::control::*;
pub use self::warhead::*;
pub use self::data_link::*;
pub use self::fuze::*;
pub use self::power::*;
pub use self::thermal::*;

use crate::errors::Result;
use serde::{Serialize, Deserialize};

/// Trait for all missile subsystems
pub trait Subsystem: std::fmt::Debug + Send + Sync {
    /// Get the name of this subsystem
    fn name(&self) -> &str;
    
    /// Initialize the subsystem
    fn initialize(&mut self) -> Result<()>;
    
    /// Update the subsystem for the given time step
    fn update(&mut self, delta_time: f64) -> Result<()>;
    
    /// Check if the subsystem is operational
    fn is_operational(&self) -> bool;
    
    /// Get the current status of the subsystem
    fn status(&self) -> SubsystemStatus;
    
    /// Shutdown the subsystem
    fn shutdown(&mut self) -> Result<()>;
    
    /// Get subsystem health (0.0 = failed, 1.0 = perfect)
    fn health(&self) -> f64;
    
    /// Apply damage to the subsystem
    fn apply_damage(&mut self, damage: f64);
    
    /// Get power consumption in watts
    fn power_consumption(&self) -> f64;
    
    /// Get mass in kilograms
    fn mass(&self) -> f64;
}

/// Status of a missile subsystem
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SubsystemStatus {
    /// Subsystem is offline/not initialized
    Offline,
    
    /// Subsystem is initializing
    Initializing,
    
    /// Subsystem is operational and ready
    Ready,
    
    /// Subsystem is actively operating
    Active,
    
    /// Subsystem is in standby mode
    Standby,
    
    /// Subsystem has failed
    Failed,
    
    /// Subsystem is in maintenance mode
    Maintenance,
    
    /// Subsystem is shutting down
    ShuttingDown,
}

impl Default for SubsystemStatus {
    fn default() -> Self {
        SubsystemStatus::Offline
    }
}

/// Base implementation for common subsystem functionality
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaseSubsystem {
    /// Name of the subsystem
    pub name: String,
    
    /// Current status
    pub status: SubsystemStatus,
    
    /// Health level (0.0 - 1.0)
    pub health: f64,
    
    /// Power consumption in watts
    pub power_consumption: f64,
    
    /// Mass in kilograms
    pub mass: f64,
    
    /// Time since last update
    pub last_update: f64,
    
    /// Whether the subsystem is critical for mission success
    pub is_critical: bool,
}

impl BaseSubsystem {
    /// Create a new base subsystem
    pub fn new(name: &str, power_consumption: f64, mass: f64, is_critical: bool) -> Self {
        Self {
            name: name.to_string(),
            status: SubsystemStatus::Offline,
            health: 1.0,
            power_consumption,
            mass,
            last_update: 0.0,
            is_critical,
        }
    }
    
    /// Apply damage to the subsystem
    pub fn apply_damage(&mut self, damage: f64) {
        self.health = (self.health - damage).max(0.0);
        
        if self.health <= 0.0 {
            self.status = SubsystemStatus::Failed;
        } else if self.health < 0.3 && self.is_critical {
            // Critical subsystems become unreliable when heavily damaged
            if rand::random::<f64>() < 0.1 {
                self.status = SubsystemStatus::Failed;
            }
        }
    }
    
    /// Check if the subsystem can operate
    pub fn can_operate(&self) -> bool {
        self.health > 0.1 && self.status != SubsystemStatus::Failed
    }
    
    /// Get effectiveness based on health
    pub fn effectiveness(&self) -> f64 {
        if self.health <= 0.0 {
            0.0
        } else if self.health < 0.5 {
            self.health * 0.8 // Reduced effectiveness when damaged
        } else {
            self.health
        }
    }
}

/// Factory for creating subsystems
pub struct SubsystemFactory;

impl SubsystemFactory {
    /// Create a propulsion system
    pub fn create_propulsion(
        propulsion_type: crate::core::traits::PropulsionType
    ) -> Result<Box<dyn propulsion::PropulsionSystem>> {
        propulsion::PropulsionFactory::create(propulsion_type)
    }
    
    /// Create a guidance system
    pub fn create_guidance(
        guidance_type: crate::core::traits::GuidanceType
    ) -> Result<Box<dyn guidance::GuidanceSystem>> {
        guidance::GuidanceFactory::create(guidance_type)
    }
    
    /// Create a seeker system
    pub fn create_seeker(
        seeker_type: crate::core::traits::GuidanceType
    ) -> Result<Box<dyn seeker::SeekerSystem>> {
        seeker::SeekerFactory::create(seeker_type)
    }
    
    /// Create a control system
    pub fn create_control() -> Result<Box<dyn control::ControlSystem>> {
        Ok(Box::new(control::StandardControlSystem::new()))
    }
    
    /// Create a warhead system
    pub fn create_warhead(
        warhead_type: crate::core::traits::WarheadType,
        mass: f64
    ) -> Result<Box<dyn warhead::WarheadSystem>> {
        warhead::WarheadFactory::create(warhead_type, mass)
    }
}

/// Integrated missile systems manager
#[derive(Debug)]
pub struct MissileSystemsManager {
    /// Propulsion subsystem
    pub propulsion: Option<Box<dyn propulsion::PropulsionSystem>>,
    
    /// Guidance subsystem
    pub guidance: Option<Box<dyn guidance::GuidanceSystem>>,
    
    /// Seeker subsystem
    pub seeker: Option<Box<dyn seeker::SeekerSystem>>,
    
    /// Control subsystem
    pub control: Option<Box<dyn control::ControlSystem>>,
    
    /// Warhead subsystem
    pub warhead: Option<Box<dyn warhead::WarheadSystem>>,
    
    /// Data link subsystem
    pub data_link: Option<Box<dyn data_link::DataLinkSystem>>,
    
    /// Fuze subsystem
    pub fuze: Option<Box<dyn fuze::FuzeSystem>>,
    
    /// Power subsystem
    pub power: Option<Box<dyn power::PowerSystem>>,
    
    /// Thermal management subsystem
    pub thermal: Option<Box<dyn thermal::ThermalSystem>>,
}

impl MissileSystemsManager {
    /// Create a new systems manager
    pub fn new() -> Self {
        Self {
            propulsion: None,
            guidance: None,
            seeker: None,
            control: None,
            warhead: None,
            data_link: None,
            fuze: None,
            power: None,
            thermal: None,
        }
    }
    
    /// Initialize all subsystems
    pub fn initialize_all(&mut self) -> Result<()> {
        if let Some(ref mut propulsion) = self.propulsion {
            propulsion.initialize()?;
        }
        if let Some(ref mut guidance) = self.guidance {
            guidance.initialize()?;
        }
        if let Some(ref mut seeker) = self.seeker {
            seeker.initialize()?;
        }
        if let Some(ref mut control) = self.control {
            control.initialize()?;
        }
        if let Some(ref mut warhead) = self.warhead {
            warhead.initialize()?;
        }
        if let Some(ref mut data_link) = self.data_link {
            data_link.initialize()?;
        }
        if let Some(ref mut fuze) = self.fuze {
            fuze.initialize()?;
        }
        if let Some(ref mut power) = self.power {
            power.initialize()?;
        }
        if let Some(ref mut thermal) = self.thermal {
            thermal.initialize()?;
        }
        
        Ok(())
    }
    
    /// Update all subsystems
    pub fn update_all(&mut self, delta_time: f64) -> Result<()> {
        if let Some(ref mut propulsion) = self.propulsion {
            propulsion.update(delta_time)?;
        }
        if let Some(ref mut guidance) = self.guidance {
            guidance.update(delta_time)?;
        }
        if let Some(ref mut seeker) = self.seeker {
            seeker.update(delta_time)?;
        }
        if let Some(ref mut control) = self.control {
            control.update(delta_time)?;
        }
        if let Some(ref mut warhead) = self.warhead {
            warhead.update(delta_time)?;
        }
        if let Some(ref mut data_link) = self.data_link {
            data_link.update(delta_time)?;
        }
        if let Some(ref mut fuze) = self.fuze {
            fuze.update(delta_time)?;
        }
        if let Some(ref mut power) = self.power {
            power.update(delta_time)?;
        }
        if let Some(ref mut thermal) = self.thermal {
            thermal.update(delta_time)?;
        }
        
        Ok(())
    }
    
    /// Check if all critical systems are operational
    pub fn all_critical_systems_operational(&self) -> bool {
        // Check critical systems
        if let Some(ref propulsion) = self.propulsion {
            if !propulsion.is_operational() {
                return false;
            }
        }
        if let Some(ref guidance) = self.guidance {
            if !guidance.is_operational() {
                return false;
            }
        }
        if let Some(ref control) = self.control {
            if !control.is_operational() {
                return false;
            }
        }
        
        true
    }
    
    /// Get total power consumption
    pub fn total_power_consumption(&self) -> f64 {
        let mut total = 0.0;
        
        if let Some(ref propulsion) = self.propulsion {
            total += propulsion.power_consumption();
        }
        if let Some(ref guidance) = self.guidance {
            total += guidance.power_consumption();
        }
        if let Some(ref seeker) = self.seeker {
            total += seeker.power_consumption();
        }
        if let Some(ref control) = self.control {
            total += control.power_consumption();
        }
        if let Some(ref warhead) = self.warhead {
            total += warhead.power_consumption();
        }
        if let Some(ref data_link) = self.data_link {
            total += data_link.power_consumption();
        }
        if let Some(ref fuze) = self.fuze {
            total += fuze.power_consumption();
        }
        if let Some(ref thermal) = self.thermal {
            total += thermal.power_consumption();
        }
        
        total
    }
}

impl Default for MissileSystemsManager {
    fn default() -> Self {
        Self::new()
    }
}
