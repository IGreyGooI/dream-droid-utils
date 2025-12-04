//! Logging utilities for the LLM Services project
//!
//! This module provides utilities for setting up and managing logging.

use std::io::stdout;


/// Initialize tracing for tests with default settings
///
/// This function should be called at the beginning of tests to ensure
/// that tracing output is captured properly and displayed in real-time.
/// Logs will be output immediately to stdout, which is helpful for debugging
/// tests that hang or deadlock.
pub fn init_test_logging() {
    init_test_logging_with_filter(None);
}

/// Initialize tracing for tests with customizable filter
///
/// This function allows you to specify a custom filter for test logging.
///
/// # Arguments
///
/// * `custom_filter` - Optional custom filter string. If None, uses environment variable
///   RUST_LOG or defaults to "debug". Examples:
///   - Some("info") - Show info level and above
///   - Some("llm_services_agent=debug,llm_services_core=trace") - Module-specific levels
///   - Some("debug,hyper=info,tokio=warn") - Mixed levels with dependency filtering
///   - None - Use RUST_LOG environment variable or default to "info"
///
/// # Examples
///
/// ```rust
/// // Use default logging (debug level)
/// llm_services::utils::init_test_logging();
///
/// // Use custom filter to show only info and above
/// llm_services::utils::init_test_logging_with_filter(Some("info"));
///
/// // Show debug for your crate, but only warnings for dependencies
/// llm_services::utils::init_test_logging_with_filter(
///     Some("debug,hyper=warn,tokio=warn,reqwest=warn")
/// );
///
/// // Show trace level for specific modules
/// llm_services::utils::init_test_logging_with_filter(
///     Some("llm_services_agent=trace,llm_services_orchestration=debug")
/// );
/// ```
pub fn init_test_logging_with_filter(custom_filter: Option<&str>) {
    use tracing::subscriber::set_global_default;
    use tracing_subscriber::{fmt, EnvFilter};

    // Skip initialization if already done to avoid duplicate initialization
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(|| {
        // Create the environment filter based on custom_filter parameter
        let env_filter = match custom_filter {
            Some(filter_str) => {
                // Use the provided custom filter string
                EnvFilter::try_new(filter_str)
                    .unwrap_or_else(|e| {
                        eprintln!("Invalid filter '{}': {}. Using default 'info'", filter_str, e);
                        EnvFilter::new("info")
                    })
            }
            None => {
                // Use environment variable or default to "info"
                EnvFilter::try_from_default_env()
                    .unwrap_or_else(|_| EnvFilter::new("info"))
            }
        };

        let subscriber = fmt::fmt()
            .with_env_filter(env_filter)
            .with_writer(stdout) // Use stdout for immediate output
            .with_ansi(true) // Enable ANSI colors for better readability
            .with_target(true) // Show the target (module path)
            .with_thread_ids(false) // Don't show thread IDs to reduce noise
            .with_file(true) // Show file names for debugging
            .with_line_number(true) // Show line numbers for debugging
            .finish();

        // Set the subscriber as the global default
        match set_global_default(subscriber) {
            Ok(_) => {
                let filter_desc = custom_filter.unwrap_or("default (from RUST_LOG or 'info')");
                eprintln!("Test logging initialized with filter: {}", filter_desc);
            }
            Err(e) => eprintln!("Failed to set global default subscriber: {}", e),
        }
    });
}
