// fmus-missiles: Time management for simulation

use serde::{Serialize, Deserialize};
use std::time::{Duration, Instant};

/// Time manager for simulation
#[derive(Debug, Clone)]
pub struct TimeManager {
    /// Simulation start time
    start_time: Instant,
    
    /// Current simulation time (seconds)
    current_time: f64,
    
    /// Time scale factor (1.0 = real time)
    time_scale: f64,
    
    /// Fixed time step (seconds)
    fixed_time_step: Option<f64>,
    
    /// Maximum time step (seconds)
    max_time_step: f64,
    
    /// Accumulated time for fixed step
    accumulated_time: f64,
}

impl TimeManager {
    /// Create a new time manager
    pub fn new() -> Self {
        Self {
            start_time: Instant::now(),
            current_time: 0.0,
            time_scale: 1.0,
            fixed_time_step: None,
            max_time_step: 0.1, // 100ms max
            accumulated_time: 0.0,
        }
    }
    
    /// Set time scale (1.0 = real time, 2.0 = 2x speed, 0.5 = half speed)
    pub fn set_time_scale(&mut self, scale: f64) {
        self.time_scale = scale.max(0.0);
    }
    
    /// Set fixed time step for deterministic simulation
    pub fn set_fixed_time_step(&mut self, time_step: Option<f64>) {
        self.fixed_time_step = time_step;
    }
    
    /// Get current simulation time
    pub fn current_time(&self) -> f64 {
        self.current_time
    }
    
    /// Get elapsed real time since start
    pub fn elapsed_real_time(&self) -> Duration {
        self.start_time.elapsed()
    }
    
    /// Calculate time step for next update
    pub fn calculate_time_step(&mut self, real_delta_time: f64) -> Option<f64> {
        let scaled_delta = real_delta_time * self.time_scale;
        
        if let Some(fixed_step) = self.fixed_time_step {
            // Fixed time step mode
            self.accumulated_time += scaled_delta;
            
            if self.accumulated_time >= fixed_step {
                self.accumulated_time -= fixed_step;
                self.current_time += fixed_step;
                Some(fixed_step)
            } else {
                None
            }
        } else {
            // Variable time step mode
            let time_step = scaled_delta.min(self.max_time_step);
            self.current_time += time_step;
            Some(time_step)
        }
    }
    
    /// Reset time manager
    pub fn reset(&mut self) {
        self.start_time = Instant::now();
        self.current_time = 0.0;
        self.accumulated_time = 0.0;
    }
    
    /// Get time statistics
    pub fn statistics(&self) -> TimeStatistics {
        TimeStatistics {
            current_time: self.current_time,
            real_elapsed: self.elapsed_real_time(),
            time_scale: self.time_scale,
            fixed_time_step: self.fixed_time_step,
        }
    }
}

impl Default for TimeManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Time statistics
#[derive(Debug, Clone)]
pub struct TimeStatistics {
    pub current_time: f64,
    pub real_elapsed: Duration,
    pub time_scale: f64,
    pub fixed_time_step: Option<f64>,
}

/// Time configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeConfig {
    /// Time scale factor
    pub time_scale: f64,
    
    /// Fixed time step (None for variable)
    pub fixed_time_step: Option<f64>,
    
    /// Maximum time step
    pub max_time_step: f64,
}

impl Default for TimeConfig {
    fn default() -> Self {
        Self {
            time_scale: 1.0,
            fixed_time_step: Some(0.01), // 10ms default
            max_time_step: 0.1,
        }
    }
}
