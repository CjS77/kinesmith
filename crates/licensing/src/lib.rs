//! Licensing: reads signed license files, checks the developer's signature on them offline, and resolves the edition a print is
//! rendered as.

mod edition;
mod license;
mod license_error;
pub mod signature;

pub use edition::{Edition, watermark_for_version};
pub use license::License;
pub use license_error::LicenseError;
