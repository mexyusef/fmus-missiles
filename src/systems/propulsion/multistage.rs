// fmus-missiles: Multi-stage propulsion implementation

use super::{PropulsionSystem, PropulsionParameters};
use crate::core::traits::PropulsionType;
use crate::systems::{Subsystem, SubsystemStatus, BaseSubsystem};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MultistageRocket {
    base: BaseSubsystem,
    stages: Vec<Stage>,
    current_stage: usize,
    total_stages: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stage {
    pub name: String,
    pub propulsion_type: PropulsionType,
    pub parameters: PropulsionParameters,
    pub fuel_remaining: f64,
    pub burn_time_elapsed: f64,
    pub is_burning: bool,
    pub is_jettisoned: bool,
    pub stage_mass: f64,
}

impl MultistageRocket {
    pub fn new() -> Self {
        let stage1 = Stage {
            name: "Booster Stage".to_string(),
            propulsion_type: PropulsionType::Solid,
            parameters: PropulsionParameters {
                max_thrust: 50000.0,
                specific_impulse: 240.0,
                fuel_mass: 200.0,
                burn_time: 60.0,
                thrust_curve: vec![(0.0, 1.0), (1.0, 0.8)],
                thrust_vectoring: false,
                max_vector_angle: 0.0,
            },
            fuel_remaining: 1.0,
            burn_time_elapsed: 0.0,
            is_burning: false,
            is_jettisoned: false,
            stage_mass: 250.0,
        };
        
        let stage2 = Stage {
            name: "Sustainer Stage".to_string(),
            propulsion_type: PropulsionType::Solid,
            parameters: PropulsionParameters {
                max_thrust: 15000.0,
                specific_impulse: 280.0,
                fuel_mass: 80.0,
                burn_time: 120.0,
                thrust_curve: vec![(0.0, 1.0), (1.0, 1.0)],
                thrust_vectoring: true,
                max_vector_angle: 15.0,
            },
            fuel_remaining: 1.0,
            burn_time_elapsed: 0.0,
            is_burning: false,
            is_jettisoned: false,
            stage_mass: 120.0,
        };
        
        Self {
            base: BaseSubsystem::new("Multistage Rocket", 150.0, 370.0, true),
            stages: vec![stage1, stage2],
            current_stage: 0,
            total_stages: 2,
        }
    }
    
    pub fn add_stage(&mut self, stage: Stage) {
        self.stages.push(stage);
        self.total_stages = self.stages.len();
    }
    
    pub fn jettison_current_stage(&mut self) -> Result<()> {
        if self.current_stage >= self.stages.len() {
            return Err(crate::errors::MissileError::InvalidOperation(
                "No more stages to jettison".to_string()
            ).into());
        }
        
        self.stages[self.current_stage].is_jettisoned = true;
        self.stages[self.current_stage].is_burning = false;
        
        // Reduce mass
        self.base.mass -= self.stages[self.current_stage].stage_mass;
        
        // Move to next stage
        self.current_stage += 1;
        
        Ok(())
    }
    
    fn current_stage_mut(&mut self) -> Option<&mut Stage> {
        if self.current_stage < self.stages.len() {
            Some(&mut self.stages[self.current_stage])
        } else {
            None
        }
    }
    
    fn current_stage(&self) -> Option<&Stage> {
        if self.current_stage < self.stages.len() {
            Some(&self.stages[self.current_stage])
        } else {
            None
        }
    }
}

impl Subsystem for MultistageRocket {
    fn name(&self) -> &str { &self.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, delta_time: f64) -> Result<()> {
        if let Some(stage) = self.current_stage_mut() {
            if stage.is_burning {
                stage.burn_time_elapsed += delta_time;
                
                // Calculate fuel consumption
                let mass_flow_rate = stage.parameters.max_thrust / (stage.parameters.specific_impulse * 9.81);
                let fuel_consumed = mass_flow_rate * delta_time / stage.parameters.fuel_mass;
                stage.fuel_remaining = (stage.fuel_remaining - fuel_consumed).max(0.0);
                
                // Check if stage is depleted
                if stage.fuel_remaining <= 0.0 || stage.burn_time_elapsed >= stage.parameters.burn_time {
                    stage.is_burning = false;
                    
                    // Auto-jettison if not the last stage
                    if self.current_stage < self.total_stages - 1 {
                        self.jettison_current_stage()?;
                    }
                }
            }
        }
        Ok(())
    }
    fn is_operational(&self) -> bool { 
        self.base.can_operate() && self.current_stage < self.total_stages
    }
    fn status(&self) -> SubsystemStatus { self.base.status }
    fn shutdown(&mut self) -> Result<()> { 
        if let Some(stage) = self.current_stage_mut() {
            stage.is_burning = false;
        }
        self.base.status = SubsystemStatus::Offline;
        Ok(()) 
    }
    fn health(&self) -> f64 { self.base.health }
    fn apply_damage(&mut self, damage: f64) { self.base.apply_damage(damage); }
    fn power_consumption(&self) -> f64 { self.base.power_consumption }
    fn mass(&self) -> f64 { 
        let mut total_mass = 0.0;
        for (i, stage) in self.stages.iter().enumerate() {
            if i >= self.current_stage && !stage.is_jettisoned {
                total_mass += stage.stage_mass;
                total_mass += stage.parameters.fuel_mass * stage.fuel_remaining;
            }
        }
        total_mass
    }
}

impl PropulsionSystem for MultistageRocket {
    fn current_thrust(&self) -> f64 { 
        if let Some(stage) = self.current_stage() {
            if stage.is_burning {
                stage.parameters.max_thrust * self.base.effectiveness()
            } else {
                0.0
            }
        } else {
            0.0
        }
    }
    fn max_thrust(&self) -> f64 { 
        if let Some(stage) = self.current_stage() {
            stage.parameters.max_thrust
        } else {
            0.0
        }
    }
    fn specific_impulse(&self) -> f64 { 
        if let Some(stage) = self.current_stage() {
            stage.parameters.specific_impulse
        } else {
            0.0
        }
    }
    fn fuel_remaining(&self) -> f64 { 
        if let Some(stage) = self.current_stage() {
            stage.fuel_remaining
        } else {
            0.0
        }
    }
    fn burn_time_remaining(&self) -> f64 { 
        if let Some(stage) = self.current_stage() {
            (stage.parameters.burn_time - stage.burn_time_elapsed).max(0.0)
        } else {
            0.0
        }
    }
    fn total_burn_time(&self) -> f64 { 
        self.stages.iter().map(|s| s.parameters.burn_time).sum()
    }
    fn is_burning(&self) -> bool { 
        if let Some(stage) = self.current_stage() {
            stage.is_burning
        } else {
            false
        }
    }
    fn ignite(&mut self) -> Result<()> {
        if let Some(stage) = self.current_stage_mut() {
            stage.is_burning = true;
            self.base.status = SubsystemStatus::Active;
            Ok(())
        } else {
            Err(crate::errors::MissileError::InvalidOperation(
                "No stages available for ignition".to_string()
            ).into())
        }
    }
    fn shutdown_propulsion(&mut self) -> Result<()> {
        if let Some(stage) = self.current_stage_mut() {
            stage.is_burning = false;
        }
        self.base.status = SubsystemStatus::Standby;
        Ok(())
    }
    fn thrust_vector(&self) -> Vector3<f64> { 
        Vector3::new(self.current_thrust(), 0.0, 0.0)
    }
    fn set_thrust_vector(&mut self, _direction: Vector3<f64>) -> Result<()> {
        // Only available on stages with thrust vectoring
        Ok(())
    }
    fn propulsion_type(&self) -> PropulsionType { 
        if let Some(stage) = self.current_stage() {
            stage.propulsion_type.clone()
        } else {
            PropulsionType::None
        }
    }
    fn exhaust_velocity(&self) -> f64 { self.specific_impulse() * 9.81 }
    fn mass_flow_rate(&self) -> f64 {
        if self.is_burning() {
            self.current_thrust() / self.exhaust_velocity()
        } else {
            0.0
        }
    }
}
