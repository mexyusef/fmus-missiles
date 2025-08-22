// fmus-missiles: Demo for the missile registry

use fmus_missiles::catalog::{MissileRegistry, MissileRegistryEntry};
use fmus_missiles::catalog::sample_data;
use fmus_missiles::core::traits::Role;
use fmus_missiles::errors::Result;

fn main() -> Result<()> {
    println!("FMUS Missile Registry Demo");
    println!("==========================\n");
    
    // Create a registry with sample data
    let registry = MissileRegistry::default();
    
    // Load the sample missiles
    sample_data::load_samples(&registry)?;
    
    // Get and display all entries
    let all_missiles = registry.all_entries()?;
    
    println!("Registry contains {} missile types\n", all_missiles.len());
    
    // Search for missiles
    println!("SEARCH DEMO:");
    println!("-----------");
    search_demo(&registry, "sidewinder")?;
    search_demo(&registry, "cruise")?;
    search_demo(&registry, "russia")?;
    println!();
    
    // Filter by role
    println!("FILTER BY ROLE DEMO:");
    println!("-------------------");
    role_filter_demo(&registry, Role::AirToAir)?;
    role_filter_demo(&registry, Role::AntiShip)?;
    println!();
    
    // Missile details
    println!("MISSILE DETAILS DEMO:");
    println!("--------------------");
    missile_details_demo(&registry, "aim-9")?;
    missile_details_demo(&registry, "tomahawk")?;
    println!();
    
    // Create a missile
    println!("MISSILE CREATION DEMO:");
    println!("---------------------");
    let aim9 = registry.create_missile("aim-9")?;
    println!("Created missile: {}", aim9.name());
    println!("- Role: {:?}", aim9.role());
    println!("- Guidance: {:?}", aim9.guidance());
    println!("- Range: {} km", aim9.range());
    println!();
    
    println!("Demo completed successfully!");
    Ok(())
}

// Search demo function
fn search_demo(registry: &MissileRegistry, query: &str) -> Result<()> {
    println!("\nSearching for '{}':", query);
    let results = registry.search(query)?;
    
    if results.is_empty() {
        println!("No results found");
    } else {
        println!("Found {} matches:", results.len());
        for (i, entry) in results.iter().enumerate() {
            println!("  {}. {} ({})", i+1, entry.name, entry.country);
        }
    }
    
    Ok(())
}

// Role filter demo
fn role_filter_demo(registry: &MissileRegistry, role: Role) -> Result<()> {
    println!("\nMissiles with role {:?}:", role);
    let results = registry.by_role(role)?;
    
    if results.is_empty() {
        println!("No missiles with this role");
    } else {
        for (i, entry) in results.iter().enumerate() {
            println!("  {}. {} ({})", i+1, entry.name, entry.country);
        }
    }
    
    Ok(())
}

// Missile details demo
fn missile_details_demo(registry: &MissileRegistry, name: &str) -> Result<()> {
    println!("\nDetails for '{}':", name);
    let entry = registry.get_entry(name)?;
    
    println!("  Name: {}", entry.name);
    if let Some(code) = &entry.nato_code {
        println!("  NATO Code: {}", code);
    }
    println!("  Country: {}", entry.country);
    if let Some(year) = entry.year_introduced {
        println!("  Introduced: {}", year);
    }
    println!("  Role: {:?}", entry.specs.role);
    println!("  Guidance: {:?}", entry.specs.guidance_type);
    println!("  Propulsion: {:?}", entry.specs.propulsion_type);
    println!("  Warhead: {:?}", entry.specs.warhead_type);
    if let Some(yield_kg) = entry.specs.warhead_yield {
        println!("  Warhead Yield: {} kg", yield_kg);
    }
    println!("  Range: {} km", entry.specs.range);
    println!("  Speed: {} m/s", entry.specs.speed);
    println!("  Mass: {} kg", entry.specs.mass);
    println!("  Dimensions: {}m x {}m (wingspan: {}m)", 
             entry.specs.length, 
             entry.specs.diameter,
             entry.specs.wingspan);
    
    Ok(())
} 