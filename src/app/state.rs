//! Application state management

use std::path::PathBuf;
use std::collections::HashSet;
use crate::models::crop_preset::AspectRatio;
use crate::image::crop::Gravity;
use crate::image::batch::ProgressUpdate;

/// Represents different screens/modes of the application
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMode {
    FileBrowser,
    CropEditor,
    Processing,
    Confirmation,
}

/// Selection state for file browser
#[derive(Debug, Clone)]
pub struct FileBrowserState {
    pub current_dir: PathBuf,
    pub files: Vec<PathBuf>,
    pub selected_index: usize,
    pub selected_files: HashSet<usize>,
}

impl FileBrowserState {
    /// Create a new file browser state
    pub fn new(path: PathBuf) -> Self {
        Self {
            current_dir: path,
            files: Vec::new(),
            selected_index: 0,
            selected_files: HashSet::new(),
        }
    }

    /// Get the currently selected file
    pub fn selected_file(&self) -> Option<&PathBuf> {
        self.files.get(self.selected_index)
    }

    /// Move selection up
    pub fn select_up(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }

    /// Move selection down
    pub fn select_down(&mut self) {
        if self.selected_index < self.files.len().saturating_sub(1) {
            self.selected_index += 1;
        }
    }

    /// Load files from directory
    pub fn load_files(&mut self) -> anyhow::Result<()> {
        self.files.clear();
        self.selected_index = 0;

        if !self.current_dir.is_dir() {
            return Ok(());
        }

        let entries = std::fs::read_dir(&self.current_dir)?;
        for entry in entries {
            let entry = entry?;
            let path = entry.path();

            // Filter for image files
            if path.is_file() {
                if let Some(ext) = path.extension() {
                    if let Some(ext_str) = ext.to_str() {
                        let ext_lower = ext_str.to_lowercase();
                        if matches!(
                            ext_lower.as_str(),
                            "jpg" | "jpeg" | "png" | "webp" | "gif" | "bmp" | "tiff" | "tif"
                        ) {
                            self.files.push(path);
                        }
                    }
                }
            }
        }

        self.files.sort();
        self.selected_files.clear();
        tracing::debug!("Loaded {} image files from {:?}", self.files.len(), self.current_dir);
        Ok(())
    }

    /// Toggle selection of the current file
    pub fn toggle_selection(&mut self) {
        if self.selected_files.contains(&self.selected_index) {
            self.selected_files.remove(&self.selected_index);
            tracing::debug!("Deselected file at index {}", self.selected_index);
        } else {
            self.selected_files.insert(self.selected_index);
            tracing::debug!("Selected file at index {}", self.selected_index);
        }
    }

    /// Select all files
    pub fn select_all(&mut self) {
        self.selected_files.clear();
        for i in 0..self.files.len() {
            self.selected_files.insert(i);
        }
        tracing::debug!("Selected all {} files", self.files.len());
    }

    /// Deselect all files
    pub fn deselect_all(&mut self) {
        self.selected_files.clear();
        tracing::debug!("Deselected all files");
    }

    /// Get count of selected files
    pub fn selected_count(&self) -> usize {
        self.selected_files.len()
    }

    /// Get all selected files as paths
    pub fn get_selected_files(&self) -> Vec<&PathBuf> {
        let mut indices: Vec<_> = self.selected_files.iter().collect();
        indices.sort();
        indices.into_iter().filter_map(|&i| self.files.get(i)).collect()
    }

    /// Check if a file is selected
    pub fn is_selected(&self, index: usize) -> bool {
        self.selected_files.contains(&index)
    }
}

/// Processing state for batch operations
#[derive(Debug)]
pub struct ProcessingState {
    pub progress: ProgressUpdate,
    pub start_time: std::time::Instant,
}

impl ProcessingState {
    /// Create a new processing state
    pub fn new() -> Self {
        Self {
            progress: ProgressUpdate {
                completed: 0,
                total: 0,
                current_file: "Starting...".to_string(),
                status: crate::image::batch::ProcessingStatus::Running,
            },
            start_time: std::time::Instant::now(),
        }
    }

    /// Update progress
    pub fn update(&mut self, progress: ProgressUpdate) {
        self.progress = progress;
    }

    /// Get elapsed time
    pub fn elapsed(&self) -> std::time::Duration {
        self.start_time.elapsed()
    }

    /// Get progress percentage
    pub fn percentage(&self) -> u32 {
        if self.progress.total == 0 {
            0
        } else {
            (self.progress.completed * 100 / self.progress.total) as u32
        }
    }
}

impl Default for ProcessingState {
    fn default() -> Self {
        Self::new()
    }
}

/// Selection state for crop editor
#[derive(Debug, Clone)]
pub struct CropEditorState {
    pub selected_image: PathBuf,
    pub aspect_ratio: AspectRatio,
    pub gravity: Gravity,
    pub aspect_ratios: Vec<AspectRatio>,
    pub aspect_ratio_index: usize,
    pub preview_width: u16,
    pub preview_height: u16,
    pub image_width: u32,
    pub image_height: u32,
}

impl CropEditorState {
    /// Create a new crop editor state
    pub fn new(image_path: PathBuf) -> Self {
        let aspect_ratios = AspectRatio::all().to_vec();

        // Try to load image dimensions
        let (image_width, image_height) = Self::load_image_dimensions(&image_path);

        Self {
            selected_image: image_path,
            aspect_ratio: aspect_ratios[0],
            gravity: Gravity::Center,
            aspect_ratios,
            aspect_ratio_index: 0,
            preview_width: 80,
            preview_height: 24,
            image_width,
            image_height,
        }
    }

    /// Load image dimensions from file
    fn load_image_dimensions(path: &std::path::PathBuf) -> (u32, u32) {
        match image::open(path) {
            Ok(img) => {
                let width = img.width();
                let height = img.height();
                tracing::debug!("Loaded image dimensions: {}x{}", width, height);
                (width, height)
            }
            Err(e) => {
                tracing::warn!("Failed to load image dimensions: {}", e);
                (1920, 1080) // Default fallback
            }
        }
    }

    /// Move to next aspect ratio
    pub fn next_aspect_ratio(&mut self) {
        self.aspect_ratio_index = (self.aspect_ratio_index + 1) % self.aspect_ratios.len();
        self.aspect_ratio = self.aspect_ratios[self.aspect_ratio_index];
        tracing::debug!("Selected aspect ratio: {}", self.aspect_ratio);
    }

    /// Move to previous aspect ratio
    pub fn previous_aspect_ratio(&mut self) {
        self.aspect_ratio_index = if self.aspect_ratio_index == 0 {
            self.aspect_ratios.len() - 1
        } else {
            self.aspect_ratio_index - 1
        };
        self.aspect_ratio = self.aspect_ratios[self.aspect_ratio_index];
        tracing::debug!("Selected aspect ratio: {}", self.aspect_ratio);
    }

    /// Cycle through gravity options
    pub fn next_gravity(&mut self) {
        let gravities = [
            Gravity::Center,
            Gravity::TopLeft,
            Gravity::TopRight,
            Gravity::BottomLeft,
            Gravity::BottomRight,
        ];

        let current_index = gravities.iter().position(|&g| g == self.gravity).unwrap_or(0);
        self.gravity = gravities[(current_index + 1) % gravities.len()];
        tracing::debug!("Selected gravity: {:?}", self.gravity);
    }
}

/// Main application state
#[derive(Debug)]
pub struct AppState {
    pub mode: AppMode,
    pub should_quit: bool,
    pub file_browser: FileBrowserState,
    pub crop_editor: Option<CropEditorState>,
    pub processing: Option<ProcessingState>,
    pub output_dir: PathBuf,
}

impl AppState {
    /// Create a new application state with optional initial folder and output directory
    pub fn new_with_options(initial_path: Option<PathBuf>, output_dir: Option<PathBuf>) -> Self {
        // Determine the initial directory
        let initial_dir = initial_path.unwrap_or_else(|| {
            std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
        });

        // Validate the directory exists
        let initial_dir = if initial_dir.is_dir() {
            initial_dir
        } else {
            tracing::warn!("Provided path {:?} is not a valid directory, using current directory", initial_dir);
            std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
        };

        let mut file_browser = FileBrowserState::new(initial_dir);
        let _ = file_browser.load_files();

        // Create output directory (either specified or default to ./output)
        let output_dir = output_dir.unwrap_or_else(|| {
            std::env::current_dir()
                .unwrap_or_else(|_| PathBuf::from("."))
                .join("output")
        });

        Self {
            mode: AppMode::FileBrowser,
            should_quit: false,
            file_browser,
            crop_editor: None,
            processing: None,
            output_dir,
        }
    }

    /// Create a new application state (default: current directory)
    pub fn new() -> Self {
        Self::new_with_options(None, None)
    }

    /// Switch to crop editor mode for selected file
    pub fn enter_crop_editor(&mut self) -> anyhow::Result<()> {
        if let Some(file) = self.file_browser.selected_file() {
            self.crop_editor = Some(CropEditorState::new(file.clone()));
            self.mode = AppMode::CropEditor;
            tracing::info!("Entering crop editor for: {:?}", file);
            Ok(())
        } else {
            anyhow::bail!("No file selected")
        }
    }

    /// Return to file browser
    pub fn exit_to_browser(&mut self) {
        self.crop_editor = None;
        self.mode = AppMode::FileBrowser;
        tracing::debug!("Returned to file browser");
    }

    /// Start batch processing for the current crop editor selection
    pub fn start_batch_processing(&mut self) -> anyhow::Result<tokio::sync::mpsc::UnboundedReceiver<crate::image::batch::ProgressUpdate>> {
        if let Some(editor) = &self.crop_editor {
            // Create a batch processor
            let mut batch_processor = crate::image::batch::BatchProcessor::new(4, self.output_dir.clone());

            // Determine which files to process
            let files_to_process: Vec<PathBuf> = if !self.file_browser.selected_files.is_empty() {
                // If there are selected files, use those
                self.file_browser
                    .get_selected_files()
                    .iter()
                    .map(|p| (*p).clone())
                    .collect()
            } else {
                // Otherwise, use the currently selected image in the crop editor
                vec![editor.selected_image.clone()]
            };

            let file_count = files_to_process.len();

            // Create crop operation for each file with the same aspect ratio and gravity
            for file_path in files_to_process {
                let operation = crate::models::operation::ImageOperation::crop(
                    &file_path,
                    file_path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("output.jpg"),
                    editor.aspect_ratio,
                    editor.gravity,
                );

                batch_processor.add_operation(operation);
            }

            let operation_count = batch_processor.operation_count();

            // Start batch processing and get the progress receiver
            let progress_rx = batch_processor.process_with_progress();

            // Initialize processing state
            self.processing = Some(ProcessingState::new());
            self.mode = AppMode::Processing;

            tracing::info!("Started batch processing with {} operation(s) for {} file(s)", operation_count, file_count);

            Ok(progress_rx)
        } else {
            anyhow::bail!("No image selected for cropping")
        }
    }

    /// Return from processing to file browser
    pub fn exit_processing(&mut self) {
        self.processing = None;
        self.mode = AppMode::FileBrowser;
        tracing::debug!("Exited processing mode");
    }

    /// Signal that the application should quit
    pub fn quit(&mut self) {
        self.should_quit = true;
        tracing::info!("Quit requested");
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
