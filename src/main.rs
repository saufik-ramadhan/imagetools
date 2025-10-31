mod app;
mod image;
mod models;
mod ui;
mod utils;

use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;
use tracing_subscriber;

/// Imagetools - Batch photo cropper with aspect ratio support
#[derive(Parser, Debug)]
#[command(name = "imagetools")]
#[command(about = "Terminal-based batch image cropper", long_about = None)]
struct Args {
    /// Path to the folder containing images to crop
    #[arg(value_name = "FOLDER")]
    path: Option<PathBuf>,

    /// Output directory for cropped images (default: ./output)
    #[arg(short, long, value_name = "DIR")]
    output: Option<PathBuf>,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Parse command-line arguments
    let args = Args::parse();

    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(tracing::Level::INFO.into()),
        )
        .init();

    tracing::info!("Starting imagetools application");

    if let Some(path) = &args.path {
        tracing::info!("Opening folder: {:?}", path);
    }
    if let Some(output) = &args.output {
        tracing::info!("Output directory: {:?}", output);
    }

    // Run the application
    run_app(args.path, args.output).await?;

    tracing::info!("Imagetools application closed");
    Ok(())
}

/// Run the main application loop
async fn run_app(initial_path: Option<PathBuf>, output_dir: Option<PathBuf>) -> Result<()> {
    // Create the application with optional initial folder
    let mut app = app::Application::new_with_path(initial_path, output_dir).await?;

    // Spawn the event listener task
    let event_task = app::event::spawn_event_listener(app.tx.clone());

    // Main application loop
    loop {
        // Poll progress updates from batch processor
        app.poll_progress();

        // Render the current state
        app.render()?;

        // Wait for next event with 250ms timeout for responsive UI
        if let Ok(Some(event)) = tokio::time::timeout(
            std::time::Duration::from_millis(250),
            async { app.rx.recv().await },
        )
        .await
        {
            app.handle_event(event)?;
        }

        // Check if we should quit
        if app.should_quit() {
            break;
        }
    }

    // Clean up: restore terminal
    app.ui.restore()?;

    // Cancel the event listener task
    event_task.abort();

    Ok(())
}
