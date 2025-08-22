# FMUS-Missiles

A Rust library for missile modeling, simulation, and analysis.

## Overview

`fmus-missiles` provides a rich, powerful API for working with missile systems across all domains. It's designed to be human-oriented with exceptional developer experience, while offering comprehensive functionality for detailed missile modeling and simulation.

## Features

- **Complete Missile Lifecycle**: From design to deployment to impact analysis
- **Comprehensive Missile Database**: 200+ predefined missile types with detailed specifications
- **Advanced Physics Simulation**: Realistic trajectory modeling with environmental factors
- **Integration**: Seamless connections with other FMUS modules (radar, EW, combat)
- **Visualization**: Tools for rendering flight paths, engagement zones, and more
- **Countermeasures**: Model defensive capabilities against missiles
- **Extensible**: Plugin system for specialized capabilities

## Quick Start

```rust
use fmus_missiles::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create a missile from the catalog
    let mut missile = Missile::from_catalog("AIM-120D");
    
    // Configure it for launch
    missile
        .on_platform(aircraft("F-35A"))
        .with_target(Target::aircraft("Su-35").at_position(Pos3::new(50.0, 30.0, 5000.0)))
        .configure(|m| {
            m.set_fuse_delay(0.5);
            m.enable_datalink();
        });
    
    // Launch sequence
    missile.pre_launch_check()?;
    missile.lock_target()?;
    missile.launch()?;
    
    // Track missile
    while missile.is_active() {
        let telemetry = missile.update_telemetry();
        println!("Position: {:?}, Speed: {:.1} Mach", 
                 missile.position(), 
                 missile.speed().as_mach());
        
        if missile.has_hit_target() {
            println!("Target hit! Damage assessment: {:?}", missile.assess_damage());
            break;
        }
    }
    
    Ok(())
}
```

## Documentation

See the [full API documentation](https://docs.rs/fmus-missiles) for detailed usage information.

- [Missile Catalog](https://docs.rs/fmus-missiles/latest/fmus_missiles/catalog/index.html)
- [Simulation Guide](https://docs.rs/fmus-missiles/latest/fmus_missiles/simulation/index.html)
- [Integration with other FMUS modules](https://docs.rs/fmus-missiles/latest/fmus_missiles/integration/index.html)

## License

MIT.
