// fmus-missiles: Sample missile data for testing and demos

use crate::catalog::registry::MissileRegistryEntry;
use crate::models::specs::MissileSpecs;
use crate::core::traits::{Role, PropulsionType, GuidanceType, WarheadType};

/// Generate a set of sample missile registry entries for testing
pub fn sample_entries() -> Vec<MissileRegistryEntry> {
    vec![
        MissileRegistryEntry {
            id: "aim-9".to_string(),
            name: "AIM-9 Sidewinder".to_string(),
            nato_code: Some("AIM-9".to_string()),
            alt_names: vec!["Sidewinder".to_string()],
            country: "United States".to_string(),
            specs: MissileSpecs {
                role: Role::AirToAir,
                propulsion_type: PropulsionType::SolidFuel,
                guidance_type: GuidanceType::InfraredHoming,
                warhead_type: WarheadType::HighExplosive,
                warhead_yield: Some(9.4), // kg
                range: 18.0, // km
                speed: 850.0, // m/s (Mach 2.5)
                mass: 85.3, // kg
                length: 2.85, // m
                diameter: 0.127, // m
                wingspan: 0.63, // m
                min_range: Some(0.5), // km
                max_g: Some(30.0),
                max_altitude: Some(18000.0), // m
                additional_specs: std::collections::HashMap::new(),
                platform_types: vec![],
            },
            year_introduced: Some(1956),
            tags: vec!["short-range".to_string(), "ir".to_string(), "dogfight".to_string()],
            data_path: None,
        },
        MissileRegistryEntry {
            id: "aim-120".to_string(),
            name: "AIM-120 AMRAAM".to_string(),
            nato_code: Some("AIM-120".to_string()),
            alt_names: vec!["AMRAAM".to_string(), "Slammer".to_string()],
            country: "United States".to_string(),
            specs: MissileSpecs {
                role: Role::AirToAir,
                propulsion_type: PropulsionType::SolidFuel,
                guidance_type: GuidanceType::ActiveRadar,
                warhead_type: WarheadType::FragmentationHE,
                warhead_yield: Some(22.0), // kg
                range: 110.0, // km (AMRAAM-D)
                speed: 1372.0, // m/s (Mach 4)
                mass: 152.0, // kg
                length: 3.65, // m
                diameter: 0.178, // m
                wingspan: 0.52, // m
                min_range: Some(2.0), // km
                max_g: Some(40.0),
                max_altitude: Some(20000.0), // m
                additional_specs: std::collections::HashMap::new(),
                platform_types: vec![],
            },
            year_introduced: Some(1991),
            tags: vec!["medium-range".to_string(), "bvr".to_string(), "active-radar".to_string()],
            data_path: None,
        },
        MissileRegistryEntry {
            id: "agm-65".to_string(),
            name: "AGM-65 Maverick".to_string(),
            nato_code: Some("AGM-65".to_string()),
            alt_names: vec!["Maverick".to_string()],
            country: "United States".to_string(),
            specs: MissileSpecs {
                role: Role::AirToGround,
                propulsion_type: PropulsionType::SolidFuel,
                guidance_type: GuidanceType::ElectroOptical,
                warhead_type: WarheadType::ArmorPiercing,
                warhead_yield: Some(57.0), // kg
                range: 28.0, // km
                speed: 340.0, // m/s (Mach 1.0)
                mass: 210.0, // kg
                length: 2.49, // m
                diameter: 0.305, // m
                wingspan: 0.71, // m
                min_range: Some(0.5), // km
                max_g: Some(15.0),
                max_altitude: None,
                additional_specs: std::collections::HashMap::new(),
                platform_types: vec![],
            },
            year_introduced: Some(1972),
            tags: vec!["air-to-surface".to_string(), "anti-tank".to_string(), "tv-guided".to_string()],
            data_path: None,
        },
        MissileRegistryEntry {
            id: "kh-29".to_string(),
            name: "Kh-29 Kedge".to_string(),
            nato_code: Some("AS-14 Kedge".to_string()),
            alt_names: vec!["Kedge".to_string()],
            country: "Russia".to_string(),
            specs: MissileSpecs {
                role: Role::AirToGround,
                propulsion_type: PropulsionType::SolidFuel,
                guidance_type: GuidanceType::LaserGuided,
                warhead_type: WarheadType::HighExplosive,
                warhead_yield: Some(320.0), // kg
                range: 30.0, // km
                speed: 312.0, // m/s (Mach 0.9)
                mass: 660.0, // kg
                length: 3.87, // m
                diameter: 0.38, // m
                wingspan: 1.1, // m
                min_range: Some(3.0), // km
                max_g: Some(8.0),
                max_altitude: None,
                additional_specs: std::collections::HashMap::new(),
                platform_types: vec![],
            },
            year_introduced: Some(1980),
            tags: vec!["air-to-surface".to_string(), "standoff".to_string(), "laser-guided".to_string()],
            data_path: None,
        },
        MissileRegistryEntry {
            id: "bgm-109".to_string(),
            name: "BGM-109 Tomahawk".to_string(),
            nato_code: Some("BGM-109".to_string()),
            alt_names: vec!["Tomahawk".to_string(), "TLAM".to_string()],
            country: "United States".to_string(),
            specs: MissileSpecs {
                role: Role::SurfaceToSurface,
                propulsion_type: PropulsionType::TurbojetCruise,
                guidance_type: GuidanceType::TerrainMatching,
                warhead_type: WarheadType::HighExplosive,
                warhead_yield: Some(450.0), // kg
                range: 2500.0, // km
                speed: 250.0, // m/s (Mach 0.75)
                mass: 1590.0, // kg
                length: 5.56, // m
                diameter: 0.52, // m
                wingspan: 2.67, // m
                min_range: Some(100.0), // km
                max_g: Some(3.0),
                max_altitude: Some(30.0), // m (terrain-following)
                additional_specs: std::collections::HashMap::new(),
                platform_types: vec![],
            },
            year_introduced: Some(1983),
            tags: vec!["cruise-missile".to_string(), "land-attack".to_string(), "naval".to_string()],
            data_path: None,
        },
        MissileRegistryEntry {
            id: "3m-54".to_string(),
            name: "3M-54 Kalibr".to_string(),
            nato_code: Some("SS-N-27 Sizzler".to_string()),
            alt_names: vec!["Kalibr".to_string(), "Club".to_string(), "Sizzler".to_string()],
            country: "Russia".to_string(),
            specs: MissileSpecs {
                role: Role::SurfaceToSurface,
                propulsion_type: PropulsionType::TurbojetCruise,
                guidance_type: GuidanceType::SatelliteNavigation,
                warhead_type: WarheadType::HighExplosive,
                warhead_yield: Some(450.0), // kg
                range: 2500.0, // km
                speed: 270.0, // m/s (Mach 0.8 cruise)
                mass: 2300.0, // kg
                length: 8.22, // m
                diameter: 0.533, // m
                wingspan: 3.1, // m
                min_range: Some(50.0), // km
                max_g: Some(12.0), // terminal phase
                max_altitude: Some(20.0), // m (sea-skimming)
                additional_specs: std::collections::HashMap::new(),
                platform_types: vec![],
            },
            year_introduced: Some(1994),
            tags: vec!["cruise-missile".to_string(), "naval".to_string(), "land-attack".to_string()],
            data_path: None,
        },
        MissileRegistryEntry {
            id: "9k720".to_string(),
            name: "9K720 Iskander".to_string(),
            nato_code: Some("SS-26 Stone".to_string()),
            alt_names: vec!["Iskander".to_string(), "Stone".to_string()],
            country: "Russia".to_string(),
            specs: MissileSpecs {
                role: Role::SurfaceToSurface,
                propulsion_type: PropulsionType::SolidFuel,
                guidance_type: GuidanceType::SatelliteNavigation,
                warhead_type: WarheadType::HighExplosive,
                warhead_yield: Some(480.0), // kg
                range: 500.0, // km
                speed: 2100.0, // m/s (Mach 6)
                mass: 3800.0, // kg
                length: 7.3, // m
                diameter: 0.92, // m
                wingspan: 1.9, // m
                min_range: Some(50.0), // km
                max_g: Some(30.0),
                max_altitude: Some(50000.0), // m
                additional_specs: std::collections::HashMap::new(),
                platform_types: vec![],
            },
            year_introduced: Some(2006),
            tags: vec!["ballistic".to_string(), "tactical".to_string(), "short-range".to_string()],
            data_path: None,
        },
        MissileRegistryEntry {
            id: "exocet".to_string(),
            name: "MM40 Exocet".to_string(),
            nato_code: Some("Exocet".to_string()),
            alt_names: vec!["Exocet".to_string()],
            country: "France".to_string(),
            specs: MissileSpecs {
                role: Role::AntiShip,
                propulsion_type: PropulsionType::SolidFuel,
                guidance_type: GuidanceType::ActiveRadar,
                warhead_type: WarheadType::HighExplosive,
                warhead_yield: Some(165.0), // kg
                range: 180.0, // km (Block 3)
                speed: 309.0, // m/s (Mach 0.9)
                mass: 780.0, // kg
                length: 5.9, // m
                diameter: 0.35, // m
                wingspan: 1.1, // m
                min_range: Some(5.0), // km
                max_g: Some(15.0),
                max_altitude: Some(15.0), // m (sea-skimming)
                additional_specs: std::collections::HashMap::new(),
                platform_types: vec![],
            },
            year_introduced: Some(1975),
            tags: vec!["anti-ship".to_string(), "sea-skimming".to_string(), "naval".to_string()],
            data_path: None,
        },
    ]
}

/// Load the sample missiles into the registry for testing and demos
pub fn load_samples(registry: &crate::catalog::registry::MissileRegistry) -> crate::errors::Result<()> {
    for entry in sample_entries() {
        registry.add_entry(entry)?;
    }
    Ok(())
} 