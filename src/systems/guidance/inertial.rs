// fmus-missiles: Inertial guidance system

use super::{GuidanceSystem, BaseGuidanceSystem};
use crate::core::traits::GuidanceType;
use crate::core::target::Target;
use crate::systems::{Subsystem, SubsystemStatus};
use crate::errors::Result;
use nalgebra::Vector3;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InertialGuidance {
    base: BaseGuidanceSystem,
    
    /// Inertial measurement unit
    imu: InertialMeasurementUnit,
    
    /// Navigation computer
    nav_computer: NavigationComputer,
    
    /// Pre-programmed waypoints
    waypoints: Vec<Vector3<f64>>,
    
    /// Current waypoint index
    current_waypoint: usize,
    
    /// Waypoint tolerance in meters
    waypoint_tolerance: f64,
    
    /// Initial position (launch point)
    initial_position: Vector3<f64>,
    
    /// Target position (if known)
    target_position: Option<Vector3<f64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InertialMeasurementUnit {
    /// Accelerometer bias error (m/s²)
    accel_bias: Vector3<f64>,
    
    /// Gyroscope bias error (rad/s)
    gyro_bias: Vector3<f64>,
    
    /// Accelerometer noise level
    accel_noise: f64,
    
    /// Gyroscope noise level
    gyro_noise: f64,
    
    /// Current acceleration measurement
    measured_acceleration: Vector3<f64>,
    
    /// Current angular velocity measurement
    measured_angular_velocity: Vector3<f64>,
    
    /// IMU quality factor (0.0 - 1.0)
    quality: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NavigationComputer {
    /// Estimated position
    position: Vector3<f64>,
    
    /// Estimated velocity
    velocity: Vector3<f64>,
    
    /// Estimated acceleration
    acceleration: Vector3<f64>,
    
    /// Position error covariance
    position_error: f64,
    
    /// Velocity error covariance
    velocity_error: f64,
    
    /// Navigation update rate
    update_rate: f64,
    
    /// Time since last update
    last_update_time: f64,
}

impl InertialGuidance {
    pub fn new() -> Self {
        let imu = InertialMeasurementUnit {
            accel_bias: Vector3::new(0.01, 0.01, 0.01), // 0.01 m/s² bias
            gyro_bias: Vector3::new(0.001, 0.001, 0.001), // 0.001 rad/s bias
            accel_noise: 0.005,
            gyro_noise: 0.0005,
            measured_acceleration: Vector3::zeros(),
            measured_angular_velocity: Vector3::zeros(),
            quality: 0.95,
        };
        
        let nav_computer = NavigationComputer {
            position: Vector3::zeros(),
            velocity: Vector3::zeros(),
            acceleration: Vector3::zeros(),
            position_error: 1.0, // 1 meter initial error
            velocity_error: 0.1, // 0.1 m/s initial error
            update_rate: 100.0, // 100 Hz
            last_update_time: 0.0,
        };
        
        Self {
            base: BaseGuidanceSystem::new("Inertial Guidance", GuidanceType::Inertial, 100000.0, 0.85),
            imu,
            nav_computer,
            waypoints: Vec::new(),
            current_waypoint: 0,
            waypoint_tolerance: 50.0, // 50 meters
            initial_position: Vector3::zeros(),
            target_position: None,
        }
    }
    
    /// Set waypoints for the missile to follow
    pub fn set_waypoints(&mut self, waypoints: Vec<Vector3<f64>>) {
        self.waypoints = waypoints;
        self.current_waypoint = 0;
    }
    
    /// Add a waypoint
    pub fn add_waypoint(&mut self, waypoint: Vector3<f64>) {
        self.waypoints.push(waypoint);
    }
    
    /// Initialize navigation at launch
    pub fn initialize_navigation(&mut self, initial_position: Vector3<f64>, initial_velocity: Vector3<f64>) {
        self.initial_position = initial_position;
        self.nav_computer.position = initial_position;
        self.nav_computer.velocity = initial_velocity;
        self.nav_computer.acceleration = Vector3::zeros();
        self.nav_computer.position_error = 1.0;
        self.nav_computer.velocity_error = 0.1;
    }
    
    /// Update navigation solution
    fn update_navigation(&mut self, delta_time: f64, true_acceleration: Vector3<f64>) {
        // Simulate IMU measurements with noise and bias
        let noise_accel = Vector3::new(
            (rand::random::<f64>() - 0.5) * self.imu.accel_noise,
            (rand::random::<f64>() - 0.5) * self.imu.accel_noise,
            (rand::random::<f64>() - 0.5) * self.imu.accel_noise,
        );
        
        self.imu.measured_acceleration = true_acceleration + self.imu.accel_bias + noise_accel;
        
        // Navigation integration (simplified)
        let corrected_acceleration = self.imu.measured_acceleration - self.imu.accel_bias;
        
        // Update velocity and position
        self.nav_computer.velocity += corrected_acceleration * delta_time;
        self.nav_computer.position += self.nav_computer.velocity * delta_time + 
                                     0.5 * corrected_acceleration * delta_time * delta_time;
        
        // Update error estimates (simplified error growth)
        self.nav_computer.position_error += 0.001 * delta_time; // Error grows over time
        self.nav_computer.velocity_error += 0.0001 * delta_time;
        
        // Apply health factor to accuracy
        let health_factor = self.base.base.effectiveness();
        self.nav_computer.position_error /= health_factor;
        self.nav_computer.velocity_error /= health_factor;
        
        self.nav_computer.last_update_time += delta_time;
    }
    
    /// Get current waypoint
    fn current_waypoint_position(&self) -> Option<Vector3<f64>> {
        if self.current_waypoint < self.waypoints.len() {
            Some(self.waypoints[self.current_waypoint])
        } else {
            self.target_position
        }
    }
    
    /// Check if current waypoint is reached
    fn waypoint_reached(&self) -> bool {
        if let Some(waypoint) = self.current_waypoint_position() {
            let distance = (waypoint - self.nav_computer.position).magnitude();
            distance <= self.waypoint_tolerance
        } else {
            false
        }
    }
    
    /// Advance to next waypoint
    fn advance_waypoint(&mut self) {
        if self.current_waypoint < self.waypoints.len() {
            self.current_waypoint += 1;
        }
    }
}

impl Subsystem for InertialGuidance {
    fn name(&self) -> &str { &self.base.base.name }
    
    fn initialize(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Ready;
        Ok(()) 
    }
    
    fn update(&mut self, delta_time: f64) -> Result<()> {
        // Update navigation (in real system, this would use actual IMU data)
        let gravity = Vector3::new(0.0, 0.0, -9.81);
        self.update_navigation(delta_time, gravity);
        
        // Check waypoint progress
        if self.waypoint_reached() {
            self.advance_waypoint();
        }
        
        Ok(())
    }
    
    fn is_operational(&self) -> bool { 
        self.base.base.can_operate() && self.imu.quality > 0.1
    }
    
    fn status(&self) -> SubsystemStatus { self.base.base.status }
    
    fn shutdown(&mut self) -> Result<()> { 
        self.base.base.status = SubsystemStatus::Offline;
        Ok(()) 
    }
    
    fn health(&self) -> f64 { self.base.base.health }
    
    fn apply_damage(&mut self, damage: f64) { 
        self.base.base.apply_damage(damage);
        
        // Damage affects IMU quality
        self.imu.quality *= (1.0 - damage * 0.5).max(0.0);
        
        // Increase bias errors with damage
        let bias_increase = damage * 0.01;
        self.imu.accel_bias += Vector3::new(bias_increase, bias_increase, bias_increase);
        self.imu.gyro_bias += Vector3::new(bias_increase * 0.1, bias_increase * 0.1, bias_increase * 0.1);
    }
    
    fn power_consumption(&self) -> f64 { self.base.base.power_consumption }
    fn mass(&self) -> f64 { self.base.base.mass }
}

impl GuidanceSystem for InertialGuidance {
    fn guidance_type(&self) -> GuidanceType { GuidanceType::Inertial }
    
    fn set_target(&mut self, target: Target) -> Result<()> {
        self.base.target = Some(target.clone());
        self.target_position = Some(target.position());
        self.base.is_locked = true;
        Ok(())
    }
    
    fn target(&self) -> Option<&Target> { self.base.target.as_ref() }
    
    fn calculate_guidance(&mut self, current_position: Vector3<f64>, current_velocity: Vector3<f64>) -> Result<Vector3<f64>> {
        // Update navigation state
        self.nav_computer.position = current_position;
        self.nav_computer.velocity = current_velocity;
        
        // Determine target position (waypoint or final target)
        let target_pos = if let Some(waypoint) = self.current_waypoint_position() {
            waypoint
        } else {
            return Ok(Vector3::zeros()); // No target
        };
        
        // Calculate guidance command to target/waypoint
        let range_vector = target_pos - current_position;
        let range = range_vector.magnitude();
        
        if range < 1.0 {
            return Ok(Vector3::zeros());
        }
        
        // Simple proportional guidance to waypoint/target
        let desired_velocity = range_vector.normalize() * 200.0; // 200 m/s desired speed
        let velocity_error = desired_velocity - current_velocity;
        
        // Proportional guidance gain
        let guidance_command = velocity_error * self.base.guidance_gain;
        
        // Apply accuracy and health factors
        let accuracy_factor = self.base.accuracy * self.imu.quality * self.base.base.effectiveness();
        
        Ok(guidance_command * accuracy_factor)
    }
    
    fn is_locked(&self) -> bool { self.base.is_locked }
    
    fn accuracy(&self) -> f64 { 
        self.base.accuracy * self.imu.quality * (1.0 / (1.0 + self.nav_computer.position_error))
    }
    
    fn max_range(&self) -> f64 { self.base.max_range }
    
    fn target_in_range(&self, current_position: Vector3<f64>) -> bool {
        if let Some(target_pos) = self.target_position {
            let range = (target_pos - current_position).magnitude();
            range <= self.max_range()
        } else {
            true // Waypoint navigation doesn't have range limits
        }
    }
    
    fn update_rate(&self) -> f64 { self.nav_computer.update_rate }
    
    fn reset(&mut self) -> Result<()> {
        self.base.target = None;
        self.base.is_locked = false;
        self.target_position = None;
        self.current_waypoint = 0;
        self.nav_computer.position = self.initial_position;
        self.nav_computer.velocity = Vector3::zeros();
        self.nav_computer.acceleration = Vector3::zeros();
        self.nav_computer.position_error = 1.0;
        self.nav_computer.velocity_error = 0.1;
        Ok(())
    }
}
