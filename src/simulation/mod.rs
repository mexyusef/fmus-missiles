// fmus-missiles: Simulation engine

pub mod engine;
pub mod physics;
pub mod environment;
pub mod time;

use crate::errors::Result;
use crate::models::missile::Missile;
use crate::core::traits::MissileSystem;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

/// Main simulation engine
#[derive(Debug)]
pub struct SimulationEngine {
    /// Current simulation time
    pub time: f64,
    
    /// Time step for simulation
    pub time_step: f64,
    
    /// Environment conditions
    pub environment: Environment,
    
    /// List of active missiles
    pub missiles: Vec<Missile>,
    
    /// Simulation state
    pub state: SimulationState,
}

/// Environment conditions for simulation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Environment {
    /// Wind velocity vector (m/s)
    pub wind_velocity: Vector3<f64>,
    
    /// Air density (kg/m³)
    pub air_density: f64,
    
    /// Temperature (Celsius)
    pub temperature: f64,
    
    /// Pressure (Pa)
    pub pressure: f64,
    
    /// Humidity (0.0 - 1.0)
    pub humidity: f64,
    
    /// Gravity vector (m/s²)
    pub gravity: Vector3<f64>,
}

/// Simulation state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SimulationState {
    /// Simulation is stopped
    Stopped,
    
    /// Simulation is running
    Running,
    
    /// Simulation is paused
    Paused,
    
    /// Simulation has completed
    Completed,
    
    /// Simulation has failed
    Failed,
}

impl Default for Environment {
    fn default() -> Self {
        Self {
            wind_velocity: Vector3::zeros(),
            air_density: 1.225, // Sea level
            temperature: 15.0, // ISA standard
            pressure: 101325.0, // Sea level
            humidity: 0.5,
            gravity: Vector3::new(0.0, 0.0, -9.81),
        }
    }
}

impl SimulationEngine {
    /// Create a new simulation engine
    pub fn new() -> Self {
        Self {
            time: 0.0,
            time_step: 0.01, // 10ms
            environment: Environment::default(),
            missiles: Vec::new(),
            state: SimulationState::Stopped,
        }
    }
    
    /// Add a missile to the simulation
    pub fn add_missile(&mut self, missile: Missile) {
        self.missiles.push(missile);
    }
    
    /// Start the simulation
    pub fn start(&mut self) -> Result<()> {
        self.state = SimulationState::Running;
        Ok(())
    }
    
    /// Stop the simulation
    pub fn stop(&mut self) {
        self.state = SimulationState::Stopped;
    }
    
    /// Pause the simulation
    pub fn pause(&mut self) {
        if self.state == SimulationState::Running {
            self.state = SimulationState::Paused;
        }
    }
    
    /// Resume the simulation
    pub fn resume(&mut self) {
        if self.state == SimulationState::Paused {
            self.state = SimulationState::Running;
        }
    }
    
    /// Step the simulation forward by one time step
    pub fn step(&mut self) -> Result<()> {
        if self.state != SimulationState::Running {
            return Ok(());
        }
        
        // Update all missiles
        for missile in &mut self.missiles {
            missile.update(self.time_step)?;
        }
        
        self.time += self.time_step;
        Ok(())
    }
    
    /// Run the simulation for a specified duration
    pub fn run_for(&mut self, duration: f64) -> Result<()> {
        let end_time = self.time + duration;
        
        while self.time < end_time && self.state == SimulationState::Running {
            self.step()?;
        }
        
        Ok(())
    }
    
    /// Get current simulation time
    pub fn current_time(&self) -> f64 {
        self.time
    }
    
    /// Get simulation state
    pub fn state(&self) -> SimulationState {
        self.state
    }
    
    /// Set environment conditions
    pub fn set_environment(&mut self, environment: Environment) {
        self.environment = environment;
    }
    
    /// Get environment conditions
    pub fn environment(&self) -> &Environment {
        &self.environment
    }
}

impl Default for SimulationEngine {
    fn default() -> Self {
        Self::new()
    }
}
