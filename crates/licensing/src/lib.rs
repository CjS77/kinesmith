//! Licensing: reads signed license files and checks the developer's signature on them offline.

mod license;
mod license_error;
pub mod signature;

pub use license::License;
pub use license_error::LicenseError;
