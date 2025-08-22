// fmus-missiles: Missile implementation

use crate::core::traits::*;
use crate::core::target::Target;
use crate::core::platform::LaunchPlatform;
use crate::errors::{Result, MissileError};
use crate::models::profile::MissileProfile;
use crate::models::telemetry::MissileTelemetry;
use crate::models::specs::MissileSpecs;
use crate::models::constraints::MissileConstraints;
use chrono::{DateTime, Utc};
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};
use std::fmt;
use uuid::Uuid;

/// Main missile representation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Missile {
    /// Unique identifier
    id: String,
    
    /// Friendly name/designation
    name: String,
    
    /// Static specifications
    specs: MissileSpecs,
    
    /// Current telemetry data
    telemetry: MissileTelemetry,
    
    /// Target information (if any)
    target: Option<Target>,
    
    /// Launch platform (if any)
    platform: Option<LaunchPlatform>,
    
    /// Current status
    status: MissileStatus,
    
    /// Time of launch
    launch_time: Option<DateTime<Utc>>,
    
    /// Whether the warhead is armed
    armed: bool,
    
    /// Whether guidance is active
    guidance_active: bool,
    
    /// Whether propulsion is active
    propulsion_active: bool,
    
    /// Reason for neutralization (if applicable)
    neutralization_cause: Option<String>,
    
    /// Performance profile
    profile: MissileProfile,
    
    /// Operational constraints
    constraints: MissileConstraints,
}

/// Builder for creating missiles
#[derive(Debug, Default)]
pub struct MissileBuilder {
    /// Friendly name/designation
    name: Option<String>,
    
    /// Missile role
    role: Option<Role>,
    
    /// Propulsion type
    propulsion_type: Option<PropulsionType>,
    
    /// Guidance type
    guidance_type: Option<GuidanceType>,
    
    /// Warhead type
    warhead_type: Option<WarheadType>,
    
    /// Warhead yield in kg of TNT
    warhead_yield: Option<f64>,
    
    /// Range in kilometers
    range: Option<f64>,
    
    /// Speed in meters per second
    speed: Option<f64>,
    
    /// Mass in kilograms
    mass: Option<f64>,
    
    /// Length in meters
    length: Option<f64>,
    
    /// Diameter in meters
    diameter: Option<f64>,
    
    /// Wing span in meters
    wingspan: Option<f64>,
    
    /// Minimum range in kilometers
    min_range: Option<f64>,
    
    /// Maximum acceleration in G
    max_g: Option<f64>,
    
    /// Maximum altitude in meters
    max_altitude: Option<f64>,
    
    /// Launch platform type
    platform_type: Option<Vec<String>>,
    
    /// Additional specs
    additional_specs: std::collections::HashMap<String, String>,
}

impl MissileBuilder {
    /// Set the missile name
    pub fn name<S: Into<String>>(mut self, name: S) -> Self {
        self.name = Some(name.into());
        self
    }
    
    /// Set the missile role
    pub fn role(mut self, role: Role) -> Self {
        self.role = Some(role);
        self
    }
    
    /// Set the propulsion type
    pub fn propulsion(mut self, propulsion_type: PropulsionType) -> Self {
        self.propulsion_type = Some(propulsion_type);
        self
    }
    
    /// Set the guidance type
    pub fn guidance(mut self, guidance_type: GuidanceType) -> Self {
        self.guidance_type = Some(guidance_type);
        self
    }
    
    /// Set the warhead type
    pub fn warhead(mut self, warhead_type: WarheadType) -> Self {
        self.warhead_type = Some(warhead_type);
        self
    }
    
    /// Set the warhead yield
    pub fn warhead_yield(mut self, yield_kg: f64) -> Self {
        self.warhead_yield = Some(yield_kg);
        self
    }
    
    /// Set the range in kilometers
    pub fn range(mut self, range_km: f64) -> Self {
        self.range = Some(range_km);
        self
    }
    
    /// Set the speed in meters per second
    pub fn speed(mut self, speed_mps: f64) -> Self {
        self.speed = Some(speed_mps);
        self
    }
    
    /// Set the mass in kilograms
    pub fn mass(mut self, mass_kg: f64) -> Self {
        self.mass = Some(mass_kg);
        self
    }
    
    /// Set the length in meters
    pub fn length(mut self, length_m: f64) -> Self {
        self.length = Some(length_m);
        self
    }
    
    /// Set the diameter in meters
    pub fn diameter(mut self, diameter_m: f64) -> Self {
        self.diameter = Some(diameter_m);
        self
    }
    
    /// Set the wingspan in meters
    pub fn wingspan(mut self, wingspan_m: f64) -> Self {
        self.wingspan = Some(wingspan_m);
        self
    }
    
    /// Set the minimum range in kilometers
    pub fn min_range(mut self, min_range_km: f64) -> Self {
        self.min_range = Some(min_range_km);
        self
    }
    
    /// Set the maximum acceleration in G
    pub fn max_g(mut self, max_g: f64) -> Self {
        self.max_g = Some(max_g);
        self
    }
    
    /// Set the maximum altitude in meters
    pub fn max_altitude(mut self, max_altitude_m: f64) -> Self {
        self.max_altitude = Some(max_altitude_m);
        self
    }
    
    /// Add a platform type
    pub fn platform_type<S: Into<String>>(mut self, platform_type: S) -> Self {
        if self.platform_type.is_none() {
            self.platform_type = Some(Vec::new());
        }
        
        if let Some(ref mut platform_types) = self.platform_type {
            platform_types.push(platform_type.into());
        }
        
        self
    }
    
    /// Add an additional spec
    pub fn additional_spec<K: Into<String>, V: Into<String>>(mut self, key: K, value: V) -> Self {
        self.additional_specs.insert(key.into(), value.into());
        self
    }
    
    /// Build the missile
    pub fn build(self) -> Result<Missile> {
        // Validate required fields
        let name = self.name.ok_or_else(|| MissileError::ConfigurationError("Missile name is required".to_string()))?;
        let role = self.role.ok_or_else(|| MissileError::ConfigurationError("Missile role is required".to_string()))?;
        let propulsion_type = self.propulsion_type.ok_or_else(|| MissileError::ConfigurationError("Propulsion type is required".to_string()))?;
        let guidance_type = self.guidance_type.ok_or_else(|| MissileError::ConfigurationError("Guidance type is required".to_string()))?;
        let warhead_type = self.warhead_type.ok_or_else(|| MissileError::ConfigurationError("Warhead type is required".to_string()))?;
        
        // Set defaults for optional fields
        let warhead_yield = self.warhead_yield.unwrap_or(100.0);
        let range = self.range.unwrap_or(50.0);
        let speed = self.speed.unwrap_or(1000.0);
        let mass = self.mass.unwrap_or(200.0);
        let length = self.length.unwrap_or(3.5);
        let diameter = self.diameter.unwrap_or(0.3);
        let wingspan = self.wingspan.unwrap_or(0.5);
        let min_range = self.min_range.unwrap_or(1.0);
        let max_g = self.max_g.unwrap_or(30.0);
        let max_altitude = self.max_altitude.unwrap_or(20000.0);
        
        // Create specs
        let specs = MissileSpecs {
            role,
            propulsion_type,
            guidance_type,
            warhead_type,
            warhead_yield: Some(warhead_yield),
            range,
            speed,
            mass,
            length,
            diameter,
            wingspan,
            min_range: Some(min_range),
            max_g: Some(max_g),
            max_altitude: Some(max_altitude),
            platform_types: self.platform_type.unwrap_or_default(),
            additional_specs: self.additional_specs,
        };
        
        // Create initial telemetry
        let telemetry = MissileTelemetry {
            position: Vector3::zeros(),
            velocity: Vector3::zeros(),
            acceleration: Vector3::zeros(),
            orientation: Vector3::zeros(),
            angular_velocity: Vector3::zeros(),
            current_altitude: 0.0,
            target_distance: None,
            fuel_remaining: 1.0,
            time_since_launch: None,
        };
        
        // Create profile
        let profile = MissileProfile::default();
        
        // Create constraints
        let constraints = MissileConstraints::default();
        
        // Create the missile
        Ok(Missile {
            id: Uuid::new_v4().to_string(),
            name,
            specs,
            telemetry,
            target: None,
            platform: None,
            status: MissileStatus::Ready,
            launch_time: None,
            armed: false,
            guidance_active: false,
            propulsion_active: false,
            neutralization_cause: None,
            profile,
            constraints,
        })
    }
}

impl Missile {
    /// Create a new missile builder
    pub fn builder() -> MissileBuilder {
        MissileBuilder::default()
    }
    
    /// Create a missile from specifications
    pub fn from_specs(name: &str, specs: MissileSpecs) -> Result<Self> {
        Ok(Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.to_string(),
            specs,
            telemetry: MissileTelemetry::default(),
            target: None,
            platform: None,
            status: MissileStatus::Ready,
            launch_time: None,
            armed: false,
            guidance_active: false,
            propulsion_active: false,
            neutralization_cause: None,
            profile: MissileProfile::default(),
            constraints: MissileConstraints::default(),
        })
    }

    /// Create a missile from a catalog entry by name
    pub fn from_catalog(name: &str) -> Result<Self> {
        // In a real implementation, this would look up the missile in the catalog
        // For now, just return an error
        Err(MissileError::not_found(name))
    }
    
    /// Set the launch platform
    pub fn on_platform(mut self, platform: LaunchPlatform) -> Self {
        self.platform = Some(platform);
        self
    }
    
    /// Set the target
    pub fn with_target(mut self, target: Target) -> Self {
        self.target = Some(target);
        self
    }
    
    /// Configure the missile with a closure
    pub fn configure<F>(mut self, f: F) -> Self
    where
        F: FnOnce(&mut Self)
    {
        f(&mut self);
        self
    }
    
    /// Set the warhead fuse delay
    pub fn set_fuse_delay(&mut self, _delay: f64) {
        // In a real implementation, this would configure the warhead fuse
    }
    
    /// Enable the data link
    pub fn enable_datalink(&mut self) {
        // In a real implementation, this would enable the data link
    }
    
    /// Get the specs for this missile
    pub fn specs(&self) -> &MissileSpecs {
        &self.specs
    }
    
    /// Get the current telemetry data
    pub fn telemetry(&self) -> &MissileTelemetry {
        &self.telemetry
    }
    
    /// Assess damage to the target
    pub fn assess_damage(&self) -> f64 {
        // In a real implementation, this would calculate damage based on
        // warhead type, yield, distance from target, etc.
        if self.has_hit_target() {
            0.9 // 90% damage for a direct hit
        } else {
            0.0 // No damage if not hit
        }
    }
}

// Implement MissileSystem trait for Missile
impl MissileSystem for Missile {
    fn id(&self) -> &str {
        &self.id
    }
    
    fn name(&self) -> &str {
        &self.name
    }
    
    fn role(&self) -> Role {
        self.specs.role.clone()
    }
    
    fn status(&self) -> MissileStatus {
        self.status
    }
    
    fn set_status(&mut self, status: MissileStatus) {
        self.status = status;
    }
    
    fn max_range(&self) -> f64 {
        self.specs.range
    }
    
    fn min_range(&self) -> f64 {
        self.specs.min_range.unwrap_or(0.0)
    }
    
    fn is_active(&self) -> bool {
        matches!(self.status, MissileStatus::Active | MissileStatus::TargetLocked)
    }
    
    fn has_hit_target(&self) -> bool {
        self.status == MissileStatus::TargetHit
    }
    
    fn is_neutralized(&self) -> bool {
        self.status == MissileStatus::Neutralized
    }
    
    fn neutralization_cause(&self) -> Option<String> {
        self.neutralization_cause.clone()
    }
    
    fn update(&mut self, delta_time: f64) -> Result<()> {
        // Only update if the missile is active
        if !self.is_active() {
            return Ok(());
        }
        
        // Update guidance, propulsion, and telemetry
        self.update_guidance(delta_time)?;
        self.update_propulsion(delta_time)?;
        self.update_telemetry(delta_time)?;
        
        // Update target if available
        if let Some(ref mut target) = self.target {
            target.update(delta_time);
        }
        
        // Check if the missile has hit the target
        if let Some(distance) = self.distance_to_target() {
            if distance < 5.0 { // 5 meters is considered a hit
                self.set_status(MissileStatus::TargetHit);
                if self.is_armed() {
                    self.detonate()?;
                }
            }
        }
        
        Ok(())
    }

    fn assess_damage(&self) -> f64 {
        // Calculate damage based on warhead type and yield
        let base_damage = self.specs.warhead_yield.unwrap_or(1.0);
        match self.specs.warhead_type {
            WarheadType::Fragmentation => base_damage * 1.2,
            WarheadType::ShapedCharge => base_damage * 2.0,
            WarheadType::Thermobaric => base_damage * 1.5,
            WarheadType::Nuclear => base_damage * 100.0,
            WarheadType::Kinetic => base_damage * 0.8,
            _ => base_damage,
        }
    }
}

// Implement the Guided trait for Missile
impl Guided for Missile {
    fn guidance_type(&self) -> GuidanceType {
        self.specs.guidance_type.clone()
    }
    
    fn lock_target(&mut self, target: &Target) -> Result<()> {
        // In a real implementation, this would check if the target is within range,
        // if the guidance system can lock onto this type of target, etc.
        if !self.is_ready_for_launch() {
            return Err(MissileError::target_lock_failure("Missile is not ready for launch"));
        }
        
        self.target = Some(target.clone());
        self.set_status(MissileStatus::TargetLocked);
        Ok(())
    }
    
    fn has_target_lock(&self) -> bool {
        self.target.is_some() && self.status == MissileStatus::TargetLocked
    }
    
    fn update_guidance(&mut self, _delta_time: f64) -> Result<()> {
        // In a real implementation, this would update the guidance system,
        // calculate new heading, etc.
        Ok(())
    }
    
    fn max_guidance_range(&self) -> f64 {
        // In a real implementation, this would depend on the guidance type
        self.specs.range * 1000.0 // Convert to meters
    }
}

// Implement the Propelled trait for Missile
impl Propelled for Missile {
    fn propulsion_type(&self) -> PropulsionType {
        self.specs.propulsion_type.clone()
    }
    
    fn current_thrust(&self) -> f64 {
        // In a real implementation, this would calculate based on
        // fuel remaining, altitude, etc.
        if self.is_propulsion_active() {
            20000.0 // Newtons
        } else {
            0.0
        }
    }
    
    fn max_thrust(&self) -> f64 {
        // In a real implementation, this would depend on the propulsion type
        20000.0 // Newtons
    }
    
    fn remaining_burn_time(&self) -> f64 {
        // In a real implementation, this would calculate based on
        // fuel remaining and burn rate
        self.telemetry.fuel_remaining * 60.0 // seconds
    }
    
    fn update_propulsion(&mut self, delta_time: f64) -> Result<()> {
        // In a real implementation, this would update fuel consumption,
        // calculate thrust, etc.
        if self.is_propulsion_active() {
            self.telemetry.fuel_remaining = (self.telemetry.fuel_remaining - 0.1 * delta_time).max(0.0);
            
            if self.telemetry.fuel_remaining <= 0.0 {
                self.deactivate_propulsion()?;
            }
        }
        
        Ok(())
    }
    
    fn is_propulsion_active(&self) -> bool {
        self.propulsion_active
    }
    
    fn activate_propulsion(&mut self) -> Result<()> {
        if self.telemetry.fuel_remaining > 0.0 {
            self.propulsion_active = true;
            Ok(())
        } else {
            Err(MissileError::PropulsionFailure("No fuel remaining".to_string()))
        }
    }
    
    fn deactivate_propulsion(&mut self) -> Result<()> {
        self.propulsion_active = false;
        Ok(())
    }
}

// Implement the Armed trait for Missile
impl Armed for Missile {
    fn warhead_type(&self) -> WarheadType {
        self.specs.warhead_type.clone()
    }
    
    fn warhead_yield(&self) -> f64 {
        self.specs.warhead_yield.unwrap_or(1.0)
    }
    
    fn effective_radius(&self) -> f64 {
        // In a real implementation, this would depend on the warhead type and yield
        let yield_value = self.specs.warhead_yield.unwrap_or(1.0);
        match self.specs.warhead_type {
            WarheadType::Fragmentation => yield_value.sqrt() * 10.0,
            WarheadType::ShapedCharge => 10.0,
            WarheadType::Thermobaric => yield_value.sqrt() * 15.0,
            WarheadType::Nuclear => yield_value.powf(1.0/3.0) * 500.0,
            _ => yield_value.sqrt() * 5.0,
        }
    }
    
    fn arm(&mut self) -> Result<()> {
        self.armed = true;
        Ok(())
    }
    
    fn disarm(&mut self) -> Result<()> {
        self.armed = false;
        Ok(())
    }
    
    fn is_armed(&self) -> bool {
        self.armed
    }
    
    fn detonate(&mut self) -> Result<()> {
        if !self.is_armed() {
            return Err(MissileError::LaunchFailure("Warhead not armed".to_string()));
        }

        // In a real implementation, this would handle the detonation effects
        self.set_status(MissileStatus::TargetHit);
        Ok(())
    }

}

// Implement the Launchable trait for Missile
impl Launchable for Missile {
    fn set_platform(&mut self, platform: LaunchPlatform) -> Result<()> {
        self.platform = Some(platform);
        Ok(())
    }
    
    fn platform(&self) -> Option<&LaunchPlatform> {
        self.platform.as_ref()
    }
    
    fn is_ready_for_launch(&self) -> bool {
        self.platform.is_some() && self.status == MissileStatus::Ready
    }
    
    fn pre_launch_check(&mut self) -> Result<()> {
        // In a real implementation, this would check various systems
        if self.platform.is_none() {
            return Err(MissileError::PreLaunchCheckFailure("No launch platform assigned".to_string()));
        }
        
        // Check if the platform can launch
        if let Some(ref mut platform) = self.platform {
            if !platform.can_launch() {
                return Err(MissileError::PreLaunchCheckFailure("Platform cannot launch".to_string()));
            }
        }
        
        Ok(())
    }
    
    fn launch(&mut self) -> Result<()> {
        if !self.is_ready_for_launch() {
            return Err(MissileError::LaunchFailure("Missile not ready for launch".to_string()));
        }
        
        if self.target.is_none() {
            return Err(MissileError::LaunchFailure("No target assigned".to_string()));
        }
        
        // Do the launch
        if let Some(ref mut platform) = self.platform {
            if !platform.launch_missile() {
                return Err(MissileError::LaunchFailure("Platform failed to launch missile".to_string()));
            }
        }
        
        // Set the initial velocity based on the platform's velocity and orientation
        if let Some(ref platform) = self.platform {
            self.telemetry.position = platform.position();
            self.telemetry.velocity = platform.velocity() + Vector3::new(0.0, 0.0, 50.0); // Add initial upward velocity
            self.telemetry.orientation = platform.orientation();
        }
        
        // Activate systems
        self.arm()?;
        self.activate_propulsion()?;
        self.guidance_active = true;
        
        // Update status and record launch time
        self.set_status(MissileStatus::Active);
        self.launch_time = Some(Utc::now());
        
        Ok(())
    }
    
    fn launch_time(&self) -> Option<DateTime<Utc>> {
        self.launch_time
    }
}

// Implement the Telemetry trait for Missile
impl Telemetry for Missile {
    fn position(&self) -> Vector3<f64> {
        self.telemetry.position
    }
    
    fn velocity(&self) -> Vector3<f64> {
        self.telemetry.velocity
    }
    
    fn acceleration(&self) -> Vector3<f64> {
        self.telemetry.acceleration
    }
    
    fn orientation(&self) -> Vector3<f64> {
        self.telemetry.orientation
    }
    
    fn angular_velocity(&self) -> Vector3<f64> {
        self.telemetry.angular_velocity
    }
    
    fn altitude(&self) -> f64 {
        self.telemetry.current_altitude
    }
    
    fn speed(&self) -> f64 {
        self.telemetry.velocity.magnitude()
    }
    
    fn distance_to_target(&self) -> Option<f64> {
        self.telemetry.target_distance
    }
    
    fn update_telemetry(&mut self, delta_time: f64) -> Result<()> {
        // In a real implementation, this would do real physics simulation
        
        // Simple physics: position += velocity * time
        self.telemetry.position += self.telemetry.velocity * delta_time;
        
        // If propulsion is active, accelerate in the direction of orientation
        if self.is_propulsion_active() {
            // Create a unit vector in the direction of orientation
            let heading_rad = self.telemetry.orientation.x.to_radians();
            let pitch_rad = self.telemetry.orientation.y.to_radians();
            
            let direction = Vector3::new(
                heading_rad.cos() * pitch_rad.cos(),
                heading_rad.sin() * pitch_rad.cos(),
                pitch_rad.sin()
            ).normalize();
            
            // Calculate acceleration based on thrust and mass
            let accel_magnitude = self.current_thrust() / self.specs.mass;
            let acceleration = direction * accel_magnitude;
            
            // Update velocity
            self.telemetry.velocity += acceleration * delta_time;
            self.telemetry.acceleration = acceleration;
        } else {
            // If no propulsion, just apply gravity
            self.telemetry.velocity.z -= 9.81 * delta_time;
            self.telemetry.acceleration = Vector3::new(0.0, 0.0, -9.81);
        }
        
        // Update altitude
        self.telemetry.current_altitude = self.telemetry.position.z;
        
        // If we have a target, update distance to target
        if let Some(ref target) = self.target {
            let target_pos = target.position();
            let distance = (target_pos - self.telemetry.position).magnitude();
            self.telemetry.target_distance = Some(distance);
        }
        
        // Update time since launch
        if let Some(launch_time) = self.launch_time {
            let now = Utc::now();
            let duration = now.signed_duration_since(launch_time);
            self.telemetry.time_since_launch = Some(duration.num_seconds() as f64);
        }
        
        Ok(())
    }
}

// Additional methods for Missile
impl Missile {
    /// Get missile status
    pub fn missile_status(&self) -> &MissileStatus {
        &self.status
    }

    /// Check if missile has detonated
    pub fn has_detonated(&self) -> bool {
        matches!(self.status, MissileStatus::Detonated)
    }

    /// Set maximum G limit
    pub fn set_max_g_limit(&mut self, max_g: f64) {
        self.specs.max_g = Some(max_g);
    }

    /// Set terminal guidance range
    pub fn set_terminal_guidance_range(&mut self, range: f64) {
        // Store in additional specs for now
        self.specs.additional_specs.insert("terminal_guidance_range".to_string(), range.to_string());
    }

    /// Set proximity fuse range
    pub fn set_proximity_fuse_range(&mut self, range: f64) {
        self.specs.additional_specs.insert("proximity_fuse_range".to_string(), range.to_string());
    }

    /// Set terrain following capability
    pub fn set_terrain_following(&mut self, enabled: bool) {
        self.specs.additional_specs.insert("terrain_following".to_string(), enabled.to_string());
    }

    /// Set sea skimming capability
    pub fn set_sea_skimming(&mut self, enabled: bool) {
        self.specs.additional_specs.insert("sea_skimming".to_string(), enabled.to_string());
    }

    /// Set passive seeker mode
    pub fn set_passive_seeker(&mut self, enabled: bool) {
        self.specs.additional_specs.insert("passive_seeker".to_string(), enabled.to_string());
    }

    /// Set guidance active
    pub fn set_guidance_active(&mut self, active: bool) {
        self.specs.additional_specs.insert("guidance_active".to_string(), active.to_string());
    }

    /// Set seeker active
    pub fn set_seeker_active(&mut self, active: bool) {
        self.specs.additional_specs.insert("seeker_active".to_string(), active.to_string());
    }
}

impl fmt::Display for Missile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Missile[{}]: {} ({:?}, {:?})", self.id, self.name, self.specs.role, self.status)
    }
} 