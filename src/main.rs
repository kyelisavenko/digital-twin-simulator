//! Digital Twin Sensor Simulator - Main Entry Point

use digital_twin_simulator::{init, run};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize application
    let state = init().await?;

    // Run server
    run(state).await?;

    Ok(())
}
