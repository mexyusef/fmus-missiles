// fmus-missiles: Data link systems

use crate::systems::{Subsystem, SubsystemStatus, BaseSubsystem};
use crate::errors::Result;
use serde::{Serialize, Deserialize};

pub trait DataLinkSystem: Subsystem {
    fn send_data(&mut self, data: &[u8]) -> Result<()>;
    fn receive_data(&mut self) -> Result<Vec<u8>>;
    fn is_connected(&self) -> bool;
    fn signal_strength(&self) -> f64;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StandardDataLink {
    base: BaseSubsystem,
    frequency: f64,
    bandwidth: f64,
    range: f64,
    is_connected: bool,
    signal_strength: f64,
}

impl StandardDataLink {
    pub fn new() -> Self {
        Self {
            base: BaseSubsystem::new("Data Link", 25.0, 3.0, false),
            frequency: 2400.0, // MHz
            bandwidth: 10.0, // Mbps
            range: 100000.0, // 100 km
            is_connected: false,
            signal_strength: 0.0,
        }
    }
}

impl Subsystem for StandardDataLink {
    fn name(&self) -> &str { &self.base.name }
    fn initialize(&mut self) -> Result<()> { 
        self.base.status = SubsystemStatus::Ready;
        self.is_connected = true;
        self.signal_strength = 0.8;
        Ok(()) 
    }
    fn update(&mut self, _delta_time: f64) -> Result<()> { 
        // Simulate signal degradation
        if self.is_connected {
            self.signal_strength = 0.7 + rand::random::<f64>() * 0.3;
        }
        Ok(()) 
    }
    fn is_operational(&self) -> bool { self.base.can_operate() && self.is_connected }
    fn status(&self) -> SubsystemStatus { self.base.status }
    fn shutdown(&mut self) -> Result<()> { 
        self.is_connected = false;
        self.base.status = SubsystemStatus::Offline;
        Ok(()) 
    }
    fn health(&self) -> f64 { self.base.health }
    fn apply_damage(&mut self, damage: f64) { 
        self.base.apply_damage(damage);
        if damage > 0.5 {
            self.is_connected = false;
        }
    }
    fn power_consumption(&self) -> f64 { self.base.power_consumption }
    fn mass(&self) -> f64 { self.base.mass }
}

impl DataLinkSystem for StandardDataLink {
    fn send_data(&mut self, _data: &[u8]) -> Result<()> {
        if self.is_connected {
            Ok(())
        } else {
            Err(crate::errors::MissileError::InvalidOperation("Not connected".to_string()).into())
        }
    }
    fn receive_data(&mut self) -> Result<Vec<u8>> {
        if self.is_connected {
            Ok(vec![0x01, 0x02, 0x03]) // Dummy data
        } else {
            Ok(vec![])
        }
    }
    fn is_connected(&self) -> bool { self.is_connected }
    fn signal_strength(&self) -> f64 { self.signal_strength }
}
