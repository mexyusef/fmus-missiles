// fmus-missiles: Solid rocket motor implementation

use super::{PropulsionSystem, BasePropulsionSystem, PropulsionParameters};
use crate::core::traits::PropulsionType;
use crate::systems::{Subsystem, SubsystemStatus};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

/// Solid rocket motor implementation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SolidRocketMotor {
    base: BasePropulsionSystem,
    
    /// Grain configuration
    grain_config: GrainConfiguration,
    
    /// Nozzle configuration
    nozzle_config: NozzleConfiguration,
    
    /// Whether the motor has been ignited (solid motors can't be restarted)
    has_been_ignited: bool,
}

/// Solid propellant grain configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrainConfiguration {
    /// Grain type
    pub grain_type: GrainType,
    
    /// Burning surface area in m²
    pub burning_surface_area: f64,
    
    /// Propellant density in kg/m³
    pub propellant_density: f64,
    
    /// Burn rate coefficient
    pub burn_rate_coefficient: f64,
    
    /// Pressure exponent
    pub pressure_exponent: f64,
}

/// Types of solid propellant grains
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GrainType {
    /// End-burning grain
    EndBurning,
    
    /// Radial burning grain
    RadialBurning,
    
    /// Star-shaped grain
    Star,
    
    /// Wagon wheel grain
    WagonWheel,
    
    /// Finocyl grain
    Finocyl,
}

/// Nozzle configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NozzleConfiguration {
    /// Throat area in m²
    pub throat_area: f64,
    
    /// Exit area in m²
    pub exit_area: f64,
    
    /// Expansion ratio
    pub expansion_ratio: f64,
    
    /// Nozzle efficiency
    pub efficiency: f64,
    
    /// Whether thrust vectoring is available
    pub thrust_vectoring: bool,
    
    /// Maximum vector angle in degrees
    pub max_vector_angle: f64,
}

impl SolidRocketMotor {
    /// Create a new solid rocket motor
    pub fn new() -> Self {
        let parameters = PropulsionParameters {
            max_thrust: 15000.0,
            specific_impulse: 250.0,
            fuel_mass: 45.0,
            burn_time: 8.0,
            thrust_curve: vec![
                (0.0, 1.0),   // Full thrust at ignition
                (2.0, 0.95),  // Slight decrease
                (6.0, 0.8),   // Gradual decrease
                (8.0, 0.0),   // Burnout
            ],
            thrust_vectoring: false,
            max_vector_angle: 0.0,
        };
        
        let grain_config = GrainConfiguration {
            grain_type: GrainType::Star,
            burning_surface_area: 0.1,
            propellant_density: 1800.0,
            burn_rate_coefficient: 0.01,
            pressure_exponent: 0.3,
        };
        
        let nozzle_config = NozzleConfiguration {
            throat_area: 0.005,
            exit_area: 0.02,
            expansion_ratio: 4.0,
            efficiency: 0.95,
            thrust_vectoring: false,
            max_vector_angle: 0.0,
        };
        
        Self {
            base: BasePropulsionSystem::new("Solid Rocket Motor", PropulsionType::Solid, parameters),
            grain_config,
            nozzle_config,
            has_been_ignited: false,
        }
    }
    
    /// Create a solid rocket motor with thrust vectoring
    pub fn new_with_thrust_vectoring(max_vector_angle: f64) -> Self {
        let mut motor = Self::new();
        motor.nozzle_config.thrust_vectoring = true;
        motor.nozzle_config.max_vector_angle = max_vector_angle;
        motor.base.parameters.thrust_vectoring = true;
        motor.base.parameters.max_vector_angle = max_vector_angle;
        motor
    }
    
    /// Create a high-performance solid rocket motor
    pub fn new_high_performance() -> Self {
        let parameters = PropulsionParameters {
            max_thrust: 25000.0,
            specific_impulse: 280.0,
            fuel_mass: 60.0,
            burn_time: 12.0,
            thrust_curve: vec![
                (0.0, 1.0),
                (3.0, 0.98),
                (9.0, 0.85),
                (12.0, 0.0),
            ],
            thrust_vectoring: false,
            max_vector_angle: 0.0,
        };
        
        let grain_config = GrainConfiguration {
            grain_type: GrainType::Finocyl,
            burning_surface_area: 0.15,
            propellant_density: 1850.0,
            burn_rate_coefficient: 0.012,
            pressure_exponent: 0.35,
        };
        
        let nozzle_config = NozzleConfiguration {
            throat_area: 0.007,
            exit_area: 0.028,
            expansion_ratio: 4.0,
            efficiency: 0.97,
            thrust_vectoring: false,
            max_vector_angle: 0.0,
        };
        
        Self {
            base: BasePropulsionSystem::new("High-Performance SRM", PropulsionType::Solid, parameters),
            grain_config,
            nozzle_config,
            has_been_ignited: false,
        }
    }
    
    /// Calculate chamber pressure
    fn chamber_pressure(&self) -> f64 {
        if !self.base.is_burning {
            return 0.0;
        }
        
        // Simplified pressure calculation based on burn rate and throat area
        let burn_rate = self.grain_config.burn_rate_coefficient * 
                       self.grain_config.burning_surface_area;
        let mass_generation_rate = burn_rate * self.grain_config.propellant_density;
        
        // Pressure from mass flow through nozzle throat
        let throat_velocity = 300.0; // Approximate sonic velocity
        mass_generation_rate / (self.nozzle_config.throat_area * throat_velocity / 1000.0)
    }
    
    /// Calculate nozzle efficiency based on expansion ratio
    fn nozzle_efficiency(&self) -> f64 {
        self.nozzle_config.efficiency * self.base.base.effectiveness()
    }
}

impl Subsystem for SolidRocketMotor {
    fn name(&self) -> &str {
        &self.base.base.name
    }
    
    fn initialize(&mut self) -> Result<()> {
        self.base.base.status = SubsystemStatus::Ready;
        Ok(())
    }
    
    fn update(&mut self, delta_time: f64) -> Result<()> {
        if self.base.is_burning {
            self.base.update_fuel_consumption(delta_time);
            
            // Update burning surface area (decreases as propellant burns)
            let fuel_consumed = 1.0 - self.base.fuel_remaining;
            self.grain_config.burning_surface_area *= (1.0 - fuel_consumed * 0.1).max(0.1);
        }
        
        Ok(())
    }
    
    fn is_operational(&self) -> bool {
        self.base.base.can_operate() && 
        (self.base.fuel_remaining > 0.0 || !self.has_been_ignited)
    }
    
    fn status(&self) -> SubsystemStatus {
        self.base.base.status
    }
    
    fn shutdown(&mut self) -> Result<()> {
        // Solid rockets cannot be shut down once ignited
        if self.base.is_burning {
            return Err(crate::errors::MissileError::InvalidOperation(
                "Cannot shutdown solid rocket motor while burning".to_string()
            ).into());
        }
        
        self.base.base.status = SubsystemStatus::Offline;
        Ok(())
    }
    
    fn health(&self) -> f64 {
        self.base.base.health
    }
    
    fn apply_damage(&mut self, damage: f64) {
        self.base.base.apply_damage(damage);
        
        // Damage to solid motor can cause catastrophic failure
        if self.base.base.health < 0.5 && self.base.is_burning {
            // Risk of explosion or thrust loss
            if rand::random::<f64>() < 0.2 {
                self.base.is_burning = false;
                self.base.base.status = SubsystemStatus::Failed;
            }
        }
    }
    
    fn power_consumption(&self) -> f64 {
        self.base.base.power_consumption
    }
    
    fn mass(&self) -> f64 {
        // Mass decreases as fuel is consumed
        let fuel_mass = self.base.parameters.fuel_mass * self.base.fuel_remaining;
        self.base.base.mass - self.base.parameters.fuel_mass + fuel_mass
    }
}

impl PropulsionSystem for SolidRocketMotor {
    fn current_thrust(&self) -> f64 {
        self.base.calculate_current_thrust() * self.nozzle_efficiency()
    }
    
    fn max_thrust(&self) -> f64 {
        self.base.parameters.max_thrust
    }
    
    fn specific_impulse(&self) -> f64 {
        self.base.parameters.specific_impulse * self.nozzle_efficiency()
    }
    
    fn fuel_remaining(&self) -> f64 {
        self.base.fuel_remaining
    }
    
    fn burn_time_remaining(&self) -> f64 {
        if self.base.is_burning {
            (self.base.parameters.burn_time - self.base.burn_time_elapsed).max(0.0)
        } else {
            self.base.parameters.burn_time
        }
    }
    
    fn total_burn_time(&self) -> f64 {
        self.base.parameters.burn_time
    }
    
    fn is_burning(&self) -> bool {
        self.base.is_burning
    }
    
    fn ignite(&mut self) -> Result<()> {
        if self.has_been_ignited {
            return Err(crate::errors::MissileError::InvalidOperation(
                "Solid rocket motor can only be ignited once".to_string()
            ).into());
        }
        
        if !self.is_operational() {
            return Err(crate::errors::MissileError::InvalidOperation(
                "Solid rocket motor is not operational".to_string()
            ).into());
        }
        
        self.base.is_burning = true;
        self.has_been_ignited = true;
        self.base.base.status = SubsystemStatus::Active;
        self.base.burn_time_elapsed = 0.0;
        
        Ok(())
    }
    
    fn shutdown_propulsion(&mut self) -> Result<()> {
        // Cannot shutdown solid rocket once ignited
        if self.base.is_burning {
            return Err(crate::errors::MissileError::InvalidOperation(
                "Cannot shutdown solid rocket motor while burning".to_string()
            ).into());
        }
        
        Ok(())
    }
    
    fn thrust_vector(&self) -> Vector3<f64> {
        self.base.thrust_vector_direction * self.current_thrust()
    }
    
    fn set_thrust_vector(&mut self, direction: Vector3<f64>) -> Result<()> {
        if !self.nozzle_config.thrust_vectoring {
            return Err(crate::errors::MissileError::InvalidOperation(
                "Thrust vectoring not available on this motor".to_string()
            ).into());
        }
        
        let angle = direction.angle(&Vector3::new(1.0, 0.0, 0.0)).to_degrees();
        if angle > self.nozzle_config.max_vector_angle {
            return Err(crate::errors::MissileError::InvalidOperation(
                format!("Thrust vector angle {} exceeds maximum {}", 
                       angle, self.nozzle_config.max_vector_angle)
            ).into());
        }
        
        self.base.thrust_vector_direction = direction.normalize();
        Ok(())
    }
    
    fn propulsion_type(&self) -> PropulsionType {
        PropulsionType::Solid
    }
    
    fn exhaust_velocity(&self) -> f64 {
        self.specific_impulse() * 9.81
    }
    
    fn mass_flow_rate(&self) -> f64 {
        if self.base.is_burning {
            self.current_thrust() / self.exhaust_velocity()
        } else {
            0.0
        }
    }
}
