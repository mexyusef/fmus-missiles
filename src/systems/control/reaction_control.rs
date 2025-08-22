// fmus-missiles: Reaction control system

use super::{ControlSystem, ControlGains};
use crate::systems::{Subsystem, SubsystemStatus, BaseSubsystem};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReactionControlSystem {
    base: BaseSubsystem,
    control_gains: ControlGains,
    max_authority: f64,
    response_time: f64,
    thrusters: Vec<Thruster>,
    propellant_remaining: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Thruster {
    pub name: String,
    pub position: Vector3<f64>,
    pub direction: Vector3<f64>,
    pub thrust: f64,
    pub is_firing: bool,
    pub fuel_consumption_rate: f64,
}

impl ReactionControlSystem {
    pub fn new() -> Self {
        let thrusters = vec![
            Thruster {
                name: "RCS +X".to_string(),
                position: Vector3::new(0.0, 0.1, 0.0),
                direction: Vector3::new(1.0, 0.0, 0.0),
                thrust: 100.0,
                is_firing: false,
                fuel_consumption_rate: 0.01,
            },
            Thruster {
                name: "RCS -X".to_string(),
                position: Vector3::new(0.0, -0.1, 0.0),
                direction: Vector3::new(-1.0, 0.0, 0.0),
                thrust: 100.0,
                is_firing: false,
                fuel_consumption_rate: 0.01,
            },
            Thruster {
                name: "RCS +Y".to_string(),
                position: Vector3::new(0.0, 0.0, 0.1),
                direction: Vector3::new(0.0, 1.0, 0.0),
                thrust: 100.0,
                is_firing: false,
                fuel_consumption_rate: 0.01,
            },
            Thruster {
                name: "RCS -Y".to_string(),
                position: Vector3::new(0.0, 0.0, -0.1),
                direction: Vector3::new(0.0, -1.0, 0.0),
                thrust: 100.0,
                is_firing: false,
                fuel_consumption_rate: 0.01,
            },
        ];
        
        Self {
            base: BaseSubsystem::new("Reaction Control", 15.0, 5.0, false),
            control_gains: ControlGains::default(),
            max_authority: 15.0,
            response_time: 0.01, // Very fast response
            thrusters,
            propellant_remaining: 1.0,
        }
    }
}

impl Subsystem for ReactionControlSystem {
    fn name(&self) -> &str { &self.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, delta_time: f64) -> Result<()> {
        // Consume propellant for firing thrusters
        let total_consumption: f64 = self.thrusters.iter()
            .filter(|t| t.is_firing)
            .map(|t| t.fuel_consumption_rate)
            .sum();
        
        self.propellant_remaining = (self.propellant_remaining - total_consumption * delta_time).max(0.0);
        
        // Turn off thrusters
        for thruster in &mut self.thrusters {
            thruster.is_firing = false;
        }
        
        Ok(())
    }
    fn is_operational(&self) -> bool { 
        self.base.can_operate() && self.propellant_remaining > 0.01
    }
    fn status(&self) -> SubsystemStatus { self.base.status }
    fn shutdown(&mut self) -> Result<()> { 
        self.base.status = SubsystemStatus::Offline;
        Ok(()) 
    }
    fn health(&self) -> f64 { self.base.health }
    fn apply_damage(&mut self, damage: f64) { 
        self.base.apply_damage(damage);
        // Damage can disable individual thrusters
        for thruster in &mut self.thrusters {
            if rand::random::<f64>() < damage * 0.3 {
                thruster.thrust *= 0.5;
            }
        }
    }
    fn power_consumption(&self) -> f64 { self.base.power_consumption }
    fn mass(&self) -> f64 { self.base.mass }
}

impl ControlSystem for ReactionControlSystem {
    fn apply_control(&mut self, command: Vector3<f64>) -> Result<Vector3<f64>> {
        if !self.is_operational() {
            return Ok(Vector3::zeros());
        }
        
        // Simple thruster allocation
        let threshold = 0.1;
        
        if command.x > threshold {
            self.thrusters[0].is_firing = true; // +X thruster
        } else if command.x < -threshold {
            self.thrusters[1].is_firing = true; // -X thruster
        }
        
        if command.y > threshold {
            self.thrusters[2].is_firing = true; // +Y thruster
        } else if command.y < -threshold {
            self.thrusters[3].is_firing = true; // -Y thruster
        }
        
        // Calculate total thrust vector
        let mut total_thrust = Vector3::zeros();
        for thruster in &self.thrusters {
            if thruster.is_firing {
                total_thrust += thruster.direction * thruster.thrust * self.base.effectiveness();
            }
        }
        
        Ok(total_thrust)
    }
    
    fn max_control_authority(&self) -> f64 { 
        if self.propellant_remaining > 0.01 {
            self.max_authority
        } else {
            0.0
        }
    }
    fn response_time(&self) -> f64 { self.response_time }
    fn is_responsive(&self) -> bool { self.is_operational() }
    fn effectiveness(&self) -> f64 { 
        self.base.effectiveness() * self.propellant_remaining
    }
    fn set_gains(&mut self, gains: ControlGains) -> Result<()> {
        self.control_gains = gains;
        Ok(())
    }
    fn surface_positions(&self) -> Vec<f64> {
        self.thrusters.iter().map(|t| if t.is_firing { 1.0 } else { 0.0 }).collect()
    }
}
