// fmus-missiles: Missile registry database

use crate::models::missile::Missile;
use crate::models::specs::MissileSpecs;
use crate::errors::{Result, MissileError};
use crate::config::Config;
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::fs;
use std::sync::{Arc, RwLock};

/// Registry entry for a missile type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissileRegistryEntry {
    /// Unique identifier for this missile type
    pub id: String,
    
    /// Friendly name/designation
    pub name: String,
    
    /// NATO designation code (if any)
    pub nato_code: Option<String>,
    
    /// Alternative names/designations
    pub alt_names: Vec<String>,
    
    /// Country of origin
    pub country: String,
    
    /// Technical specifications
    pub specs: MissileSpecs,
    
    /// Year entered service
    pub year_introduced: Option<u32>,
    
    /// Tags for categorization/searching
    pub tags: Vec<String>,
    
    /// Path to data file
    pub data_path: Option<PathBuf>,
}

/// Repository of all known missile types
#[derive(Debug)]
pub struct MissileRegistry {
    /// Map of missile ID/name to registry entry
    entries: RwLock<HashMap<String, MissileRegistryEntry>>,
    
    /// Base path for data files
    data_path: PathBuf,
    
    /// Whether all data has been loaded
    fully_loaded: RwLock<bool>,
}

impl MissileRegistry {
    /// Create a new empty registry
    pub fn new(data_path: PathBuf) -> Self {
        Self {
            entries: RwLock::new(HashMap::new()),
            data_path,
            fully_loaded: RwLock::new(false),
        }
    }
    
    /// Create a registry using the default data path
    pub fn default() -> Self {
        let config = Config::global();
        Self::new(config.catalog_path.clone())
    }
    
    /// Create a missile from the registry by name or ID
    pub fn create_missile(&self, name: &str) -> Result<Missile> {
        // Ensure the entry exists
        let entry = self.get_entry(name)?;
        
        // Build the missile from the entry
        Missile::builder()
            .name(entry.name.clone())
            .role(entry.specs.role)
            .propulsion(entry.specs.propulsion_type)
            .guidance(entry.specs.guidance_type)
            .warhead(entry.specs.warhead_type)
            .warhead_yield(entry.specs.warhead_yield.unwrap_or(1.0))
            .range(entry.specs.range)
            .speed(entry.specs.speed)
            .mass(entry.specs.mass)
            .length(entry.specs.length)
            .diameter(entry.specs.diameter)
            .wingspan(entry.specs.wingspan)
            .min_range(entry.specs.min_range.unwrap_or(0.0))
            .max_g(entry.specs.max_g.unwrap_or(10.0))
            .max_altitude(entry.specs.max_altitude.unwrap_or(10000.0))
            .build()
    }
    
    /// Get a registry entry by name or ID
    pub fn get_entry(&self, name: &str) -> Result<MissileRegistryEntry> {
        // Look up the entry in the registry
        let entries = self.entries.read().map_err(|_| {
            MissileError::DataError("Failed to acquire read lock on missile registry".to_string())
        })?;
        
        // Check if we have an exact match
        if let Some(entry) = entries.get(name) {
            return Ok(entry.clone());
        }
        
        // Check for case-insensitive match on name
        for (_, entry) in entries.iter() {
            if entry.name.to_lowercase() == name.to_lowercase() {
                return Ok(entry.clone());
            }
            
            // Check NATO code
            if let Some(ref nato_code) = entry.nato_code {
                if nato_code.to_lowercase() == name.to_lowercase() {
                    return Ok(entry.clone());
                }
            }
            
            // Check alt names
            for alt_name in &entry.alt_names {
                if alt_name.to_lowercase() == name.to_lowercase() {
                    return Ok(entry.clone());
                }
            }
        }
        
        // If we get here, the missile wasn't found
        Err(MissileError::not_found(name))
    }
    
    /// Add a new entry to the registry
    pub fn add_entry(&self, entry: MissileRegistryEntry) -> Result<()> {
        let mut entries = self.entries.write().map_err(|_| {
            MissileError::DataError("Failed to acquire write lock on missile registry".to_string())
        })?;
        
        // Add the entry, using both ID and name as keys
        entries.insert(entry.id.clone(), entry.clone());
        entries.insert(entry.name.clone(), entry);
        
        Ok(())
    }
    
    /// Load a registry entry from a JSON file
    pub fn load_entry_from_file<P: AsRef<Path>>(&self, path: P) -> Result<MissileRegistryEntry> {
        let content = fs::read_to_string(path)
            .map_err(|e| MissileError::DataError(format!("Failed to read missile data file: {}", e)))?;
        
        let entry: MissileRegistryEntry = serde_json::from_str(&content)
            .map_err(|e| MissileError::DataError(format!("Failed to parse missile data: {}", e)))?;
        
        Ok(entry)
    }
    
    /// Load all entries from the data directory
    pub fn load_all(&self) -> Result<()> {
        let data_dir = &self.data_path;
        
        // Ensure the directory exists
        if !data_dir.exists() {
            return Err(MissileError::DataError(format!("Missile data directory not found: {:?}", data_dir)));
        }
        
        // Walk the directory and load all JSON files
        self.load_directory(data_dir)?;
        
        // Mark as fully loaded
        let mut fully_loaded = self.fully_loaded.write().map_err(|_| {
            MissileError::DataError("Failed to acquire write lock on fully_loaded flag".to_string())
        })?;
        *fully_loaded = true;
        
        Ok(())
    }
    
    /// Load all entries from a directory recursively
    fn load_directory(&self, dir: &Path) -> Result<()> {
        // Ensure the directory exists
        if !dir.exists() || !dir.is_dir() {
            return Err(MissileError::DataError(format!("Directory not found: {:?}", dir)));
        }
        
        // Read the directory
        let entries = fs::read_dir(dir)
            .map_err(|e| MissileError::DataError(format!("Failed to read directory: {}", e)))?;
        
        // Process each entry
        for entry in entries {
            let entry = entry.map_err(|e| MissileError::DataError(format!("Failed to read directory entry: {}", e)))?;
            let path = entry.path();
            
            if path.is_dir() {
                // Recursively load subdirectories
                self.load_directory(&path)?;
            } else if path.extension().map_or(false, |ext| ext == "json") {
                // Load JSON files
                match self.load_entry_from_file(&path) {
                    Ok(entry) => {
                        self.add_entry(entry)?;
                    }
                    Err(e) => {
                        // Log the error but continue
                        eprintln!("Failed to load missile data from {:?}: {}", path, e);
                    }
                }
            }
        }
        
        Ok(())
    }
    
    /// Check if a missile exists in the registry
    pub fn exists(&self, name: &str) -> bool {
        match self.get_entry(name) {
            Ok(_) => true,
            Err(_) => false,
        }
    }
    
    /// Get all entries in the registry
    pub fn all_entries(&self) -> Result<Vec<MissileRegistryEntry>> {
        let entries = self.entries.read().map_err(|_| {
            MissileError::DataError("Failed to acquire read lock on missile registry".to_string())
        })?;
        
        // Collect unique entries (we may have duplicates since we store by ID and name)
        let mut unique_entries = HashMap::new();
        for entry in entries.values() {
            unique_entries.insert(entry.id.clone(), entry.clone());
        }
        
        Ok(unique_entries.into_values().collect())
    }
    
    /// Search for missiles matching criteria
    pub fn search(&self, query: &str) -> Result<Vec<MissileRegistryEntry>> {
        let entries = self.entries.read().map_err(|_| {
            MissileError::DataError("Failed to acquire read lock on missile registry".to_string())
        })?;
        
        let query = query.to_lowercase();
        let mut results = Vec::new();
        
        for entry in entries.values() {
            // Check various fields for matches
            if entry.name.to_lowercase().contains(&query) ||
               entry.id.to_lowercase().contains(&query) ||
               entry.nato_code.as_ref().map_or(false, |code| code.to_lowercase().contains(&query)) ||
               entry.country.to_lowercase().contains(&query) ||
               entry.alt_names.iter().any(|name| name.to_lowercase().contains(&query)) ||
               entry.tags.iter().any(|tag| tag.to_lowercase().contains(&query))
            {
                results.push(entry.clone());
            }
        }
        
        Ok(results)
    }
    
    /// Filter missiles by role
    pub fn by_role(&self, role: crate::core::traits::Role) -> Result<Vec<MissileRegistryEntry>> {
        let entries = self.entries.read().map_err(|_| {
            MissileError::DataError("Failed to acquire read lock on missile registry".to_string())
        })?;
        
        let mut results = Vec::new();
        
        for entry in entries.values() {
            if entry.specs.role == role {
                results.push(entry.clone());
            }
        }
        
        Ok(results)
    }
    
    /// Get the global missile registry instance
    pub fn global() -> &'static Arc<Self> {
        &GLOBAL_REGISTRY
    }
}

// Global registry instance
lazy_static::lazy_static! {
    static ref GLOBAL_REGISTRY: Arc<MissileRegistry> = Arc::new(MissileRegistry::default());
}

// Initialize the registry
pub fn init() -> Result<()> {
    let config = Config::global();
    
    // If configured to preload, load all entries
    if config.preload_catalog {
        MissileRegistry::global().load_all()?;
    }
    
    Ok(())
} 