// fmus-missiles: Terrain matching guidance

use super::{GuidanceSystem, BaseGuidanceSystem};
use crate::core::traits::GuidanceType;
use crate::core::target::Target;
use crate::systems::{Subsystem, SubsystemStatus};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerrainMatchingGuidance {
    base: BaseGuidanceSystem,
    terrain_database: Vec<TerrainPoint>,
    current_altitude: f64,
    desired_altitude: f64,
    terrain_following_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerrainPoint {
    pub position: Vector3<f64>,
    pub elevation: f64,
}

impl TerrainMatchingGuidance {
    pub fn new() -> Self {
        Self {
            base: BaseGuidanceSystem::new("Terrain Matching", GuidanceType::TerrainMatching, 50000.0, 0.8),
            terrain_database: Vec::new(),
            current_altitude: 0.0,
            desired_altitude: 100.0, // 100m above ground
            terrain_following_enabled: true,
        }
    }
}

impl Subsystem for TerrainMatchingGuidance {
    fn name(&self) -> &str { &self.base.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    fn update(&mut self, _delta_time: f64) -> Result<()> { Ok(()) }
    fn is_operational(&self) -> bool { self.base.base.can_operate() }
    fn status(&self) -> SubsystemStatus { self.base.base.status }
    fn shutdown(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Offline;
        Ok(()) 
    }
    fn health(&self) -> f64 { self.base.base.health }
    fn apply_damage(&mut self, damage: f64) { self.base.base.apply_damage(damage); }
    fn power_consumption(&self) -> f64 { self.base.base.power_consumption }
    fn mass(&self) -> f64 { self.base.base.mass }
}

impl GuidanceSystem for TerrainMatchingGuidance {
    fn guidance_type(&self) -> GuidanceType { GuidanceType::TerrainMatching }
    fn set_target(&mut self, target: Target) -> Result<()> {
        self.base.target = Some(target);
        self.base.is_locked = true;
        Ok(())
    }
    fn target(&self) -> Option<&Target> { self.base.target.as_ref() }
    fn calculate_guidance(&mut self, current_position: Vector3<f64>, current_velocity: Vector3<f64>) -> Result<Vector3<f64>> {
        if let Some(target) = &self.base.target {
            let target_pos = target.position();
            Ok(self.base.proportional_navigation(current_position, current_velocity, target_pos, Vector3::zeros()))
        } else {
            Ok(Vector3::zeros())
        }
    }
    fn is_locked(&self) -> bool { self.base.is_locked }
    fn accuracy(&self) -> f64 { self.base.accuracy }
    fn max_range(&self) -> f64 { self.base.max_range }
    fn target_in_range(&self, current_position: Vector3<f64>) -> bool {
        self.base.target_accessible(current_position, self.base.target.as_ref().map_or(Vector3::zeros(), |t| t.position()))
    }
    fn update_rate(&self) -> f64 { self.base.update_rate }
    fn reset(&mut self) -> Result<()> {
        self.base.target = None;
        self.base.is_locked = false;
        Ok(())
    }
}
