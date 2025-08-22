// fmus-missiles: Propulsion systems

pub mod solid;
pub mod liquid;
pub mod ramjet;
pub mod scramjet;
pub mod hybrid;
pub mod multistage;

use crate::core::traits::PropulsionType;
use crate::systems::{Subsystem, SubsystemStatus, BaseSubsystem};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

/// Trait for propulsion systems
pub trait PropulsionSystem: Subsystem {
    /// Get current thrust in Newtons
    fn current_thrust(&self) -> f64;
    
    /// Get maximum thrust in Newtons
    fn max_thrust(&self) -> f64;
    
    /// Get specific impulse in seconds
    fn specific_impulse(&self) -> f64;
    
    /// Get remaining fuel as percentage (0.0 - 1.0)
    fn fuel_remaining(&self) -> f64;
    
    /// Get burn time remaining in seconds
    fn burn_time_remaining(&self) -> f64;
    
    /// Get total burn time in seconds
    fn total_burn_time(&self) -> f64;
    
    /// Check if propulsion is currently burning
    fn is_burning(&self) -> bool;
    
    /// Start the propulsion system
    fn ignite(&mut self) -> Result<()>;
    
    /// Stop the propulsion system
    fn shutdown_propulsion(&mut self) -> Result<()>;
    
    /// Get thrust vector (direction and magnitude)
    fn thrust_vector(&self) -> Vector3<f64>;
    
    /// Set thrust vector direction (for vectored thrust)
    fn set_thrust_vector(&mut self, direction: Vector3<f64>) -> Result<()>;
    
    /// Get propulsion type
    fn propulsion_type(&self) -> PropulsionType;
    
    /// Get exhaust velocity in m/s
    fn exhaust_velocity(&self) -> f64;
    
    /// Get mass flow rate in kg/s
    fn mass_flow_rate(&self) -> f64;
}

/// Factory for creating propulsion systems
pub struct PropulsionFactory;

impl PropulsionFactory {
    /// Create a propulsion system of the specified type
    pub fn create(propulsion_type: PropulsionType) -> Result<Box<dyn PropulsionSystem>> {
        match propulsion_type {
            PropulsionType::Solid => Ok(Box::new(solid::SolidRocketMotor::new())),
            PropulsionType::Liquid => Ok(Box::new(liquid::LiquidRocketEngine::new())),
            PropulsionType::Ramjet => Ok(Box::new(ramjet::RamjetEngine::new())),
            PropulsionType::Scramjet => Ok(Box::new(scramjet::ScramjetEngine::new())),
            PropulsionType::Hybrid => Ok(Box::new(hybrid::HybridRocketMotor::new())),
            PropulsionType::Turbofan => Ok(Box::new(ramjet::TurbofanEngine::new())),
            PropulsionType::None => Ok(Box::new(NoPropulsion::new())),
            PropulsionType::Turbojet => Ok(Box::new(ramjet::TurbofanEngine::new())),
            PropulsionType::MultiStage => Ok(Box::new(multistage::MultistageRocket::new())),
            PropulsionType::SolidFuel => Ok(Box::new(solid::SolidRocketMotor::new())),
            PropulsionType::TurbojetCruise => Ok(Box::new(ramjet::TurbofanEngine::new())),
            PropulsionType::Custom(_) => Ok(Box::new(NoPropulsion::new())),
        }
    }
}

/// No propulsion system (for glide bombs, etc.)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoPropulsion {
    base: BaseSubsystem,
}

impl NoPropulsion {
    pub fn new() -> Self {
        Self {
            base: BaseSubsystem::new("No Propulsion", 0.0, 0.0, false),
        }
    }
}

impl Subsystem for NoPropulsion {
    fn name(&self) -> &str { &self.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, _delta_time: f64) -> Result<()> { Ok(()) }
    fn is_operational(&self) -> bool { true }
    fn status(&self) -> SubsystemStatus { self.base.status }
    fn shutdown(&mut self) -> Result<()> { 
        self.base.status = SubsystemStatus::Offline;
        Ok(()) 
    }
    fn health(&self) -> f64 { self.base.health }
    fn apply_damage(&mut self, damage: f64) { self.base.apply_damage(damage); }
    fn power_consumption(&self) -> f64 { self.base.power_consumption }
    fn mass(&self) -> f64 { self.base.mass }
}

impl PropulsionSystem for NoPropulsion {
    fn current_thrust(&self) -> f64 { 0.0 }
    fn max_thrust(&self) -> f64 { 0.0 }
    fn specific_impulse(&self) -> f64 { 0.0 }
    fn fuel_remaining(&self) -> f64 { 0.0 }
    fn burn_time_remaining(&self) -> f64 { 0.0 }
    fn total_burn_time(&self) -> f64 { 0.0 }
    fn is_burning(&self) -> bool { false }
    fn ignite(&mut self) -> Result<()> { Ok(()) }
    fn shutdown_propulsion(&mut self) -> Result<()> { Ok(()) }
    fn thrust_vector(&self) -> Vector3<f64> { Vector3::zeros() }
    fn set_thrust_vector(&mut self, _direction: Vector3<f64>) -> Result<()> { Ok(()) }
    fn propulsion_type(&self) -> PropulsionType { PropulsionType::None }
    fn exhaust_velocity(&self) -> f64 { 0.0 }
    fn mass_flow_rate(&self) -> f64 { 0.0 }
}

/// Common propulsion parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropulsionParameters {
    /// Maximum thrust in Newtons
    pub max_thrust: f64,
    
    /// Specific impulse in seconds
    pub specific_impulse: f64,
    
    /// Total fuel mass in kg
    pub fuel_mass: f64,
    
    /// Burn time in seconds
    pub burn_time: f64,
    
    /// Thrust curve (time, thrust_percentage)
    pub thrust_curve: Vec<(f64, f64)>,
    
    /// Whether thrust vectoring is available
    pub thrust_vectoring: bool,
    
    /// Maximum thrust vector angle in degrees
    pub max_vector_angle: f64,
}

impl Default for PropulsionParameters {
    fn default() -> Self {
        Self {
            max_thrust: 10000.0,
            specific_impulse: 250.0,
            fuel_mass: 50.0,
            burn_time: 10.0,
            thrust_curve: vec![(0.0, 1.0), (1.0, 0.0)],
            thrust_vectoring: false,
            max_vector_angle: 0.0,
        }
    }
}

/// Base propulsion system implementation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BasePropulsionSystem {
    /// Base subsystem
    pub base: BaseSubsystem,
    
    /// Propulsion parameters
    pub parameters: PropulsionParameters,
    
    /// Current fuel remaining (0.0 - 1.0)
    pub fuel_remaining: f64,
    
    /// Time since ignition
    pub burn_time_elapsed: f64,
    
    /// Whether the engine is currently burning
    pub is_burning: bool,
    
    /// Current thrust vector direction
    pub thrust_vector_direction: Vector3<f64>,
    
    /// Propulsion type
    pub propulsion_type: PropulsionType,
}

impl BasePropulsionSystem {
    pub fn new(name: &str, propulsion_type: PropulsionType, parameters: PropulsionParameters) -> Self {
        Self {
            base: BaseSubsystem::new(name, 100.0, parameters.fuel_mass + 20.0, true),
            parameters,
            fuel_remaining: 1.0,
            burn_time_elapsed: 0.0,
            is_burning: false,
            thrust_vector_direction: Vector3::new(1.0, 0.0, 0.0), // Forward
            propulsion_type,
        }
    }
    
    /// Get current thrust based on thrust curve and fuel remaining
    pub fn calculate_current_thrust(&self) -> f64 {
        if !self.is_burning || self.fuel_remaining <= 0.0 {
            return 0.0;
        }
        
        // Interpolate thrust from curve
        let thrust_percentage = self.interpolate_thrust_curve(self.burn_time_elapsed);
        
        // Apply fuel remaining factor
        let fuel_factor = if self.fuel_remaining < 0.1 {
            self.fuel_remaining / 0.1 // Reduce thrust as fuel runs low
        } else {
            1.0
        };
        
        // Apply health factor
        let health_factor = self.base.effectiveness();
        
        self.parameters.max_thrust * thrust_percentage * fuel_factor * health_factor
    }
    
    /// Interpolate thrust curve at given time
    fn interpolate_thrust_curve(&self, time: f64) -> f64 {
        if self.parameters.thrust_curve.is_empty() {
            return 1.0;
        }
        
        // Find the two points to interpolate between
        for i in 0..self.parameters.thrust_curve.len() - 1 {
            let (t1, thrust1) = self.parameters.thrust_curve[i];
            let (t2, thrust2) = self.parameters.thrust_curve[i + 1];
            
            if time >= t1 && time <= t2 {
                if t2 == t1 {
                    return thrust1;
                }
                
                let factor = (time - t1) / (t2 - t1);
                return thrust1 + factor * (thrust2 - thrust1);
            }
        }
        
        // If time is beyond the curve, return the last value
        self.parameters.thrust_curve.last().map(|(_, thrust)| *thrust).unwrap_or(0.0)
    }
    
    /// Update fuel consumption
    pub fn update_fuel_consumption(&mut self, delta_time: f64) {
        if !self.is_burning {
            return;
        }
        
        self.burn_time_elapsed += delta_time;
        
        // Calculate fuel consumption based on mass flow rate
        let mass_flow_rate = self.calculate_current_thrust() / (self.parameters.specific_impulse * 9.81);
        let fuel_consumed = mass_flow_rate * delta_time / self.parameters.fuel_mass;
        
        self.fuel_remaining = (self.fuel_remaining - fuel_consumed).max(0.0);
        
        // Stop burning if out of fuel or burn time exceeded
        if self.fuel_remaining <= 0.0 || self.burn_time_elapsed >= self.parameters.burn_time {
            self.is_burning = false;
            self.base.status = SubsystemStatus::Standby;
        }
    }
}
