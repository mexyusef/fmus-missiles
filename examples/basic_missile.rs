// fmus-missiles: Basic missile example

use fmus_missiles::prelude::*;
use nalgebra::Vector3;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("FMUS-Missiles Basic Example");
    println!("===========================");
    
    // Create a basic air-to-air missile
    let mut missile = AirToAirMissile::create_default("AIM-120 AMRAAM")?;
    
    println!("Created missile: {}", missile.name());
    println!("Role: {:?}", missile.specs().role);
    println!("Propulsion: {:?}", missile.specs().propulsion);
    println!("Guidance: {:?}", missile.specs().guidance);
    println!("Warhead: {:?}", missile.specs().warhead);
    println!("Max Range: {:.1} km", missile.specs().max_range);
    println!("Max Speed: {:.1} m/s (~Mach {:.1})", 
             missile.specs().max_speed, 
             missile.specs().max_speed / 340.29);
    
    // Initialize missile systems
    println!("\nInitializing missile systems...");
    missile.initialize()?;
    
    // Set a target
    let target_position = Vector3::new(50000.0, 10000.0, 8000.0); // 50km away
    let target_velocity = Vector3::new(-200.0, 0.0, 0.0); // Moving towards us
    let target = Target::new(
        "Enemy Fighter",
        TargetType::Aircraft,
        target_position,
        target_velocity,
    );
    
    println!("Target set: {} at position ({:.1}, {:.1}, {:.1}) km", 
             target.name(),
             target_position.x / 1000.0,
             target_position.y / 1000.0, 
             target_position.z / 1000.0);
    
    // Set target for missile
    missile.set_target(target)?;
    
    // Launch missile
    let launch_position = Vector3::new(0.0, 0.0, 8000.0); // 8km altitude
    let launch_velocity = Vector3::new(300.0, 0.0, 0.0); // 300 m/s forward
    
    println!("\nLaunching missile...");
    missile.launch(launch_position, launch_velocity)?;
    
    // Simulate missile flight for a few seconds
    println!("\nSimulating missile flight:");
    let mut time = 0.0;
    let dt = 0.1; // 100ms time steps
    
    for step in 0..100 { // 10 seconds of simulation
        time += dt;
        
        // Update missile
        missile.update(dt)?;
        
        let state = missile.state();
        let range_to_target = (state.position - target_position).magnitude();
        
        // Print status every second
        if step % 10 == 0 {
            println!("T+{:.1}s: Position ({:.0}, {:.0}, {:.0})m, Speed {:.0} m/s, Range to target {:.0}m",
                     time,
                     state.position.x,
                     state.position.y,
                     state.position.z,
                     state.velocity.magnitude(),
                     range_to_target);
        }
        
        // Check if missile has reached target
        if range_to_target < 10.0 {
            println!("\nTarget reached! Detonating warhead...");
            
            // Detonate warhead
            if let Some(warhead) = missile.warhead_mut() {
                if warhead.ready_to_detonate() {
                    let result = warhead.detonate()?;
                    println!("Warhead detonated!");
                    println!("  Type: {:?}", result.warhead_type);
                    println!("  Explosive yield: {:.1} kg TNT equivalent", result.explosive_yield);
                    println!("  Lethal radius: {:.1} m", result.lethal_radius);
                    println!("  Fragment count: {}", result.fragment_count);
                    break;
                }
            }
        }
        
        // Check if missile is out of fuel
        if let Some(propulsion) = missile.propulsion() {
            if propulsion.fuel_remaining() <= 0.0 {
                println!("\nMissile out of fuel!");
                break;
            }
        }
    }
    
    println!("\nSimulation complete.");
    
    Ok(())
}
