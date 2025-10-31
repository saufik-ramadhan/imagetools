//! Batch image processing operations

use std::path::PathBuf;
use tokio::sync::mpsc;

use crate::image::crop::{crop_image, Gravity};
use crate::models::crop_preset::AspectRatio;
use crate::models::operation::ImageOperation;

/// Progress update message
#[derive(Debug, Clone)]
pub struct ProgressUpdate {
    pub completed: usize,
    pub total: usize,
    pub current_file: String,
    pub status: ProcessingStatus,
}

/// Processing status
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessingStatus {
    Running,
    Completed,
    Failed,
    Cancelled,
}

/// Manages batch processing of multiple images
#[derive(Debug)]
pub struct BatchProcessor {
    operations: Vec<ImageOperation>,
    max_concurrent: usize,
    output_dir: PathBuf,
}

impl BatchProcessor {
    /// Create a new batch processor
    pub fn new(max_concurrent: usize, output_dir: PathBuf) -> Self {
        Self {
            operations: Vec::new(),
            max_concurrent,
            output_dir,
        }
    }

    /// Add an operation to the batch queue
    pub fn add_operation(&mut self, operation: ImageOperation) {
        self.operations.push(operation);
        tracing::debug!("Added operation, queue size: {}", self.operations.len());
    }

    /// Get the number of operations in the queue
    pub fn operation_count(&self) -> usize {
        self.operations.len()
    }

    /// Clear all operations from the queue
    pub fn clear(&mut self) {
        self.operations.clear();
        tracing::debug!("Batch queue cleared");
    }

    /// Set the output directory for processed images
    pub fn set_output_dir(&mut self, dir: PathBuf) {
        self.output_dir = dir;
    }

    /// Process all queued operations with progress updates
    ///
    /// Returns a receiver for progress updates
    pub fn process_with_progress(
        mut self,
    ) -> mpsc::UnboundedReceiver<ProgressUpdate> {
        let (tx, rx) = mpsc::unbounded_channel();

        tokio::spawn(async move {
            let total = self.operations.len();

            for (idx, operation) in self.operations.drain(..).enumerate() {
                let filename = operation
                    .input_path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("unknown")
                    .to_string();

                // Send progress update
                let _ = tx.send(ProgressUpdate {
                    completed: idx,
                    total,
                    current_file: filename.clone(),
                    status: ProcessingStatus::Running,
                });

                // Execute the operation
                match execute_operation(&operation, &self.output_dir).await {
                    Ok(_) => {
                        tracing::info!("Successfully processed: {:?}", operation.input_path);
                    }
                    Err(e) => {
                        tracing::error!(
                            "Failed to process {:?}: {}",
                            operation.input_path,
                            e
                        );
                        let _ = tx.send(ProgressUpdate {
                            completed: idx + 1,
                            total,
                            current_file: filename,
                            status: ProcessingStatus::Failed,
                        });
                        continue;
                    }
                }
            }

            // Send final completion update
            let _ = tx.send(ProgressUpdate {
                completed: total,
                total,
                current_file: "Completed".to_string(),
                status: ProcessingStatus::Completed,
            });
        });

        rx
    }
}

impl Default for BatchProcessor {
    fn default() -> Self {
        Self::new(4, PathBuf::from("."))
    }
}

/// Execute a single image operation
async fn execute_operation(
    operation: &ImageOperation,
    output_dir: &std::path::Path,
) -> anyhow::Result<()> {
    use crate::models::operation::OperationType;

    match &operation.operation_type {
        OperationType::Crop {
            aspect_ratio,
            gravity,
        } => {
            execute_crop_operation(
                &operation.input_path,
                &operation.output_path,
                *aspect_ratio,
                *gravity,
                output_dir,
            )
            .await
        }
        OperationType::Resize { width, height } => {
            tracing::warn!(
                "Resize operation not yet implemented for {}x{}",
                width,
                height
            );
            Ok(())
        }
        OperationType::Convert { format } => {
            tracing::warn!("Convert operation not yet implemented for {:?}", format);
            Ok(())
        }
    }
}

/// Execute a crop operation
async fn execute_crop_operation(
    input_path: &std::path::Path,
    output_filename: &std::path::Path,
    aspect_ratio: AspectRatio,
    gravity: Gravity,
    output_dir: &std::path::Path,
) -> anyhow::Result<()> {
    // Spawn blocking task for CPU-intensive crop operation
    let input_path = input_path.to_path_buf();
    let output_filename = output_filename.to_path_buf();
    let output_dir = output_dir.to_path_buf();

    tokio::task::spawn_blocking(move || {
        // Load and crop image
        let cropped_image = crop_image(&input_path, aspect_ratio, gravity)?;

        // Create output path
        let output_path = output_dir.join(&output_filename);

        // Ensure output directory exists
        if let Some(parent) = output_path.parent() {
            if !parent.exists() {
                std::fs::create_dir_all(parent)?;
            }
        }

        // Save the cropped image
        cropped_image.save(&output_path)?;

        tracing::info!("Saved cropped image to: {:?}", output_path);
        Ok::<(), anyhow::Error>(())
    })
    .await??;

    Ok(())
}
