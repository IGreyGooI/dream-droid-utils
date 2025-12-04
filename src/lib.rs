//! Utility functions for dream-droid applications
//!
//! This crate provides common utility functions used across dream-droid projects.
//! All public functions are re-exported at the crate root level for easier access.

mod logging;
mod paths;

// Re-export all public functions from logging module
pub use logging::{init_test_logging, init_test_logging_with_filter};

// Re-export all public functions from paths module
pub use paths::{get_absolute_app_path, get_app_path};

// Re-export directories crate for convenient access to standard directories
pub use dirs::*;
