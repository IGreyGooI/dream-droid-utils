//! Path utilities for dream-droid applications
//!
//! This module provides functions for working with paths related to the project structure,
//! particularly for finding the application root directory in both development and runtime modes.

use std::sync::OnceLock;
use std::{
    env,
    io,
    path::{Path, PathBuf},
};

use get_dir::{FileTarget, GetDir, Target};
use tracing::debug;

// Global cached app root path to avoid repeated lookups
static APP_ROOT: OnceLock<PathBuf> = OnceLock::new();

/// Get the workspace root directory by searching for the `Cargo.lock` file.
///
/// Returns the path if found, or an io error if search fails.
fn get_workspace_root_directory() -> io::Result<PathBuf> {
    debug!("Searching for workspace root by looking for Cargo.lock");
    let result = GetDir::new()
        .targets(vec![Target::File(FileTarget::new("Cargo.lock"))])
        .run_reverse();

    match &result {
        Ok(path) => debug!("Found workspace root: {}", path.display()),
        Err(e) => debug!("Workspace root not found: {}", e),
    }

    result
}

/// Get the absolute application path.
///
/// This function automatically detects whether the application is running in:
/// - **Development mode**: Returns the workspace root (directory containing Cargo.lock)
/// - **Runtime mode**: Returns the directory where the binary is located
///
/// The result is cached after the first call for performance.
///
/// # Examples
///
/// ```no_run
/// use dream_droid_utils::get_absolute_app_path;
///
/// let app_path = get_absolute_app_path();
/// println!("Application root: {}", app_path.display());
/// ```
pub fn get_absolute_app_path() -> PathBuf {
    APP_ROOT
        .get_or_init(|| {
            // First, try to find workspace root (development mode)
            if let Ok(workspace_root) = get_workspace_root_directory() {
                debug!("Running in development mode, using workspace root: {}", workspace_root.display());
                return workspace_root;
            }

            // If no workspace root found, we're in runtime mode
            // Get the directory where the current executable is located
            match env::current_exe() {
                Ok(exe_path) => {
                    if let Some(exe_dir) = exe_path.parent() {
                        let runtime_path = exe_dir.to_path_buf();
                        debug!("Running in runtime mode, using binary location: {}", runtime_path.display());
                        runtime_path
                    } else {
                        debug!("Could not determine parent directory of executable, using current directory");
                        env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
                    }
                }
                Err(e) => {
                    debug!("Could not determine executable path: {}, using current directory", e);
                    env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
                }
            }
        })
        .clone()
}

/// Get a path relative to the application root.
///
/// This is a convenience function that joins the given relative path
/// with the application root path.
///
/// # Examples
///
/// ```no_run
/// use dream_droid_utils::get_app_path;
///
/// let config_path = get_app_path("config/app.toml");
/// println!("Config file: {}", config_path.display());
/// ```
pub fn get_app_path<P: AsRef<Path>>(relative_path: P) -> PathBuf {
    let app_root = get_absolute_app_path();
    let result = app_root.join(relative_path.as_ref());
    debug!("Resolved app path: {}", result.display());
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_absolute_app_path_returns_valid_path() {
        let app_path = get_absolute_app_path();
        assert!(app_path.is_absolute());
        assert!(app_path.exists());
    }

    #[test]
    fn test_get_app_path_joins_correctly() {
        let relative = "test/path";
        let full_path = get_app_path(relative);
        assert!(full_path.ends_with(relative));
    }

    #[test]
    fn test_workspace_root_has_cargo_lock_in_dev_mode() {
        // This test only makes sense in development mode
        if let Ok(root) = get_workspace_root_directory() {
            assert!(root.join("Cargo.lock").exists());
        }
    }
}
