// fmus-missiles: Environment simulation

use super::Environment;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

/// Weather conditions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeatherConditions {
    /// Wind speed (m/s)
    pub wind_speed: f64,
    
    /// Wind direction (degrees from north)
    pub wind_direction: f64,
    
    /// Visibility (meters)
    pub visibility: f64,
    
    /// Cloud cover (0.0 - 1.0)
    pub cloud_cover: f64,
    
    /// Precipitation type
    pub precipitation: PrecipitationType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrecipitationType {
    None,
    Rain,
    Snow,
    Hail,
    Fog,
}

impl Default for WeatherConditions {
    fn default() -> Self {
        Self {
            wind_speed: 0.0,
            wind_direction: 0.0,
            visibility: 10000.0, // 10 km
            cloud_cover: 0.0,
            precipitation: PrecipitationType::None,
        }
    }
}

impl WeatherConditions {
    /// Convert wind to velocity vector
    pub fn wind_velocity_vector(&self) -> Vector3<f64> {
        let angle_rad = self.wind_direction.to_radians();
        Vector3::new(
            self.wind_speed * angle_rad.sin(),
            self.wind_speed * angle_rad.cos(),
            0.0,
        )
    }
}

/// Terrain model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerrainModel {
    /// Terrain type
    pub terrain_type: TerrainType,
    
    /// Average elevation (meters)
    pub average_elevation: f64,
    
    /// Terrain roughness factor
    pub roughness: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TerrainType {
    Ocean,
    Plains,
    Hills,
    Mountains,
    Desert,
    Forest,
    Urban,
}

impl Default for TerrainModel {
    fn default() -> Self {
        Self {
            terrain_type: TerrainType::Plains,
            average_elevation: 0.0,
            roughness: 0.1,
        }
    }
}

/// Environment factory for creating different scenarios
pub struct EnvironmentFactory;

impl EnvironmentFactory {
    /// Create standard sea level environment
    pub fn sea_level() -> Environment {
        Environment::default()
    }
    
    /// Create high altitude environment
    pub fn high_altitude() -> Environment {
        Environment {
            air_density: 0.4, // Reduced air density
            temperature: -40.0, // Cold temperature
            pressure: 26500.0, // Reduced pressure
            ..Environment::default()
        }
    }
    
    /// Create arctic environment
    pub fn arctic() -> Environment {
        Environment {
            temperature: -30.0,
            humidity: 0.2,
            wind_velocity: Vector3::new(10.0, 5.0, 0.0),
            ..Environment::default()
        }
    }
    
    /// Create desert environment
    pub fn desert() -> Environment {
        Environment {
            temperature: 45.0,
            humidity: 0.1,
            air_density: 1.1, // Slightly reduced due to heat
            ..Environment::default()
        }
    }
    
    /// Create stormy environment
    pub fn stormy() -> Environment {
        Environment {
            wind_velocity: Vector3::new(25.0, 15.0, 5.0),
            humidity: 0.9,
            temperature: 10.0,
            pressure: 98000.0, // Low pressure
            ..Environment::default()
        }
    }
}
