// fmus-missiles: Plugin system for extensibility

use std::any::Any;
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, RwLock};
use crate::errors::{Result, MissileError};

/// Trait that all plugins must implement
pub trait Plugin: Send + Sync {
    /// Get the name of this plugin
    fn name(&self) -> &str;
    
    /// Get the version of this plugin
    fn version(&self) -> &str;
    
    /// Initialize the plugin
    fn initialize(&mut self) -> Result<()>;
    
    /// Shut down the plugin
    fn shutdown(&mut self) -> Result<()>;
    
    /// Get a specific capability from this plugin
    fn capability(&self, name: &str) -> Option<&dyn Any>;
    
    /// Get the plugin as Any for downcasting
    fn as_any(&self) -> &dyn Any;
}

/// Registry of loaded plugins
#[derive(Default)]
pub struct PluginRegistry {
    plugins: RwLock<HashMap<String, Arc<RwLock<Box<dyn Plugin>>>>>,
}

impl PluginRegistry {
    /// Create a new empty plugin registry
    pub fn new() -> Self {
        Self {
            plugins: RwLock::new(HashMap::new()),
        }
    }
    
    /// Register a plugin
    pub fn register(&self, plugin: Box<dyn Plugin>) -> Result<()> {
        let name = plugin.name().to_string();
        let mut plugins = self.plugins.write().map_err(|_| {
            MissileError::PluginError("Failed to acquire write lock on plugin registry".to_string())
        })?;
        
        if plugins.contains_key(&name) {
            return Err(MissileError::PluginError(format!("Plugin '{}' is already registered", name)));
        }
        
        plugins.insert(name, Arc::new(RwLock::new(plugin)));
        Ok(())
    }
    
    /// Get a plugin by name
    pub fn get(&self, name: &str) -> Option<Arc<RwLock<Box<dyn Plugin>>>> {
        if let Ok(plugins) = self.plugins.read() {
            plugins.get(name).cloned()
        } else {
            None
        }
    }
    
    /// Load a plugin from a dynamic library
    #[cfg(feature = "dynamic-plugins")]
    pub fn load_from_path<P: AsRef<Path>>(&self, _path: P) -> Result<()> {
        // Dynamic loading would be implemented here
        // Requires the `libloading` crate and a more complex setup
        
        Err(MissileError::PluginError(
            "Dynamic plugin loading is not implemented in this version".to_string()
        ))
    }
    
    /// Initialize all registered plugins
    pub fn initialize_all(&self) -> Result<()> {
        let plugins = self.plugins.read().map_err(|_| {
            MissileError::PluginError("Failed to acquire read lock on plugin registry".to_string())
        })?;
        
        for (name, plugin) in plugins.iter() {
            let mut plugin_lock = plugin.write().map_err(|_| {
                MissileError::PluginError(format!("Failed to acquire write lock on plugin '{}'", name))
            })?;
            
            plugin_lock.initialize().map_err(|e| {
                MissileError::PluginError(format!("Failed to initialize plugin '{}': {}", name, e))
            })?;
        }
        
        Ok(())
    }
    
    /// Shut down all registered plugins
    pub fn shutdown_all(&self) -> Result<()> {
        let plugins = self.plugins.read().map_err(|_| {
            MissileError::PluginError("Failed to acquire read lock on plugin registry".to_string())
        })?;
        
        for (name, plugin) in plugins.iter() {
            let mut plugin_lock = plugin.write().map_err(|_| {
                MissileError::PluginError(format!("Failed to acquire write lock on plugin '{}'", name))
            })?;
            
            plugin_lock.shutdown().map_err(|e| {
                MissileError::PluginError(format!("Failed to shut down plugin '{}': {}", name, e))
            })?;
        }
        
        Ok(())
    }
    
    /// Get the global plugin registry instance
    pub fn global() -> &'static Self {
        &GLOBAL_REGISTRY
    }
}

// Global plugin registry instance
lazy_static::lazy_static! {
    static ref GLOBAL_REGISTRY: PluginRegistry = PluginRegistry {
        plugins: RwLock::new(HashMap::new()),
    };
}

/// Initialize the plugin system
pub fn init() -> Result<()> {
    // In a real implementation, we might scan for plugins here
    // or set up additional plugin infrastructure
    Ok(())
} 