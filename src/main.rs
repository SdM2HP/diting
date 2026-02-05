mod config;
mod logger;
mod monitor;

use anyhow::Result;
use config::Config;
use monitor::Monitor;
use std::thread::sleep;
use std::time::Duration;
use tracing::{info};

fn main() -> Result<()> {
    // Load configuration
    // Config::load() now returns a Result, so we use ? to propagate error
    let config = match Config::load() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Failed to load configuration: {}", e);
            return Err(e);
        }
    };

    // Initialize logger
    let _guard = logger::init_logger(&config.log_dir, &config.log_file)?;

    info!("Starting server monitor...");
    info!("Configuration loaded: {:?}", config);

    let mut monitor = Monitor::new(config.clone());

    info!("Monitor initialized, entering main loop");

    loop {
        // Wrap run_once in a catch_unwind or just normal execution if no panic expected
        // But since we are cleaning up, we just run it.
        // If we want to be very robust, we could add panic hook.
        monitor.run_once();

        sleep(Duration::from_secs(config.interval));
    }
}
