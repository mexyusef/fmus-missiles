// fmus-missiles: Core module for fundamental abstractions

pub mod traits;
pub mod missile;
pub mod target;
pub mod platform;
pub mod macros;

// Re-export core components
pub use self::traits::*;
pub use self::missile::*;
pub use self::target::*;
pub use self::platform::*; 