// fmus-missiles: Macros for convenient missile creation

/// Create a missile with the given properties
///
/// # Example
///
/// ```
/// use fmus_missiles::prelude::*;
///
/// let sam = missile! {
///     name: "SA-2 Guideline",
///     role: SurfaceToAir,
///     propulsion: Solid,
///     guidance: SemiActiveRadar,
///     warhead: Fragmentation(215.0),
///     range_km: 40,
///     speed: Mach(3.5),
/// };
/// ```
#[macro_export]
macro_rules! missile {
    (
        name: $name:expr,
        role: $role:ident,
        propulsion: $propulsion:ident,
        guidance: $guidance:ident,
        warhead: $warhead:ident$(($yield:expr))?,
        range_km: $range:expr,
        speed: Mach($speed:expr),
        $($extra_field:ident: $extra_value:expr),*
    ) => {
        {
            use $crate::core::traits::{Role, PropulsionType, GuidanceType, WarheadType};
            
            let mut builder = $crate::models::missile::Missile::builder()
                .name($name)
                .role(Role::$role)
                .propulsion(PropulsionType::$propulsion)
                .guidance(GuidanceType::$guidance)
                .warhead(WarheadType::$warhead)
                $(
                    .warhead_yield($yield)
                )?
                .range($range as f64)
                .speed($speed as f64 * 340.29); // Mach to m/s conversion
                
            $(
                builder = builder.$extra_field($extra_value);
            )*
                
            builder.build().expect("Failed to build missile")
        }
    };
} 