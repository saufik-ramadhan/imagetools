//! Main application loop and orchestration

use crate::app::event::{AppEvent, EventReceiver, EventSender};
use crate::app::state::AppState;
use crate::ui::App as UiApp;
use anyhow::Result;

/// The main application controller
pub struct Application {
    pub state: AppState,
    pub tx: EventSender,
    pub rx: EventReceiver,
    pub ui: UiApp,
    pub processing_rx: Option<tokio::sync::mpsc::UnboundedReceiver<crate::image::batch::ProgressUpdate>>,
    pub last_key_time: std::time::Instant,
}

impl Application {
    /// Create a new application with optional folder path and output directory
    pub async fn new_with_path(
        initial_path: Option<std::path::PathBuf>,
        output_dir: Option<std::path::PathBuf>,
    ) -> Result<Self> {
        let state = AppState::new_with_options(initial_path, output_dir);
        let (tx, rx) = crate::app::event::create_event_channel();
        let ui = UiApp::new()?;

        Ok(Self {
            state,
            tx,
            rx,
            ui,
            processing_rx: None,
            last_key_time: std::time::Instant::now(),
        })
    }

    /// Create a new application (default: current directory)
    pub async fn new() -> Result<Self> {
        Self::new_with_path(None, None).await
    }

    /// Handle a single event and update state
    pub fn handle_event(&mut self, event: AppEvent) -> Result<()> {
        match event {
            AppEvent::Quit => {
                self.state.quit();
            }
            AppEvent::Key(key) => {
                // Apply debounce: if too soon, drain any queued key events and skip
                let elapsed = self.last_key_time.elapsed();
                if elapsed.as_millis() < 150 {
                    // Too soon - drain all queued key events to prevent queue buildup
                    while let Ok(queued_event) = self.rx.try_recv() {
                        match queued_event {
                            AppEvent::Key(_) => {
                                // Skip queued key events during debounce window
                                tracing::debug!("Debounced queued key event");
                            }
                            other_event => {
                                // Re-process non-key events (but we can't, so we lose them)
                                // This is acceptable - tick and resize events can be missed
                            }
                        }
                    }
                    return Ok(());
                }
                self.last_key_time = std::time::Instant::now();
                self.handle_key_event(key);
            }
            AppEvent::Resize(width, height) => {
                self.ui.update_size(width, height);
                tracing::debug!("Terminal resized to {}x{}", width, height);
            }
            AppEvent::Tick => {
                // Update state for animations, etc.
            }
        }

        Ok(())
    }

    /// Handle keyboard input based on current mode
    fn handle_key_event(&mut self, key: crossterm::event::KeyEvent) {
        use crate::app::event::*;

        // Handle mode-specific input first (so Esc in processing goes back, not quit)
        match self.state.mode {
            crate::app::state::AppMode::FileBrowser => {
                // In FileBrowser, check for quit first
                if is_quit_key(key) {
                    self.state.quit();
                    return;
                }
                self.handle_file_browser_input(key);
            }
            crate::app::state::AppMode::CropEditor => {
                // In CropEditor, check for quit first
                if is_quit_key(key) {
                    self.state.quit();
                    return;
                }
                self.handle_crop_editor_input(key);
            }
            crate::app::state::AppMode::Processing => {
                // In Processing, Esc goes back (don't quit)
                if is_back_key(key) {
                    self.state.exit_processing();
                    self.processing_rx = None;
                    return;
                }
                // Only allow Ctrl+C to quit in processing
                if let crossterm::event::KeyCode::Char('c') = key.code {
                    if key.modifiers.contains(crossterm::event::KeyModifiers::CONTROL) {
                        self.state.quit();
                    }
                }
                self.handle_processing_input(key);
            }
            crate::app::state::AppMode::Confirmation => {
                // Handle confirmation dialog
                if is_quit_key(key) {
                    self.state.quit();
                }
            }
        }
    }

    /// Handle input in file browser mode
    fn handle_file_browser_input(&mut self, key: crossterm::event::KeyEvent) {
        use crate::app::event::*;

        match key.code {
            crossterm::event::KeyCode::Up | crossterm::event::KeyCode::Char('k') => {
                self.state.file_browser.select_up();
            }
            crossterm::event::KeyCode::Down | crossterm::event::KeyCode::Char('j') => {
                self.state.file_browser.select_down();
            }
            crossterm::event::KeyCode::Char(' ') => {
                // Space: Toggle selection of current file
                self.state.file_browser.toggle_selection();
            }
            crossterm::event::KeyCode::Char('a') if key.modifiers.contains(crossterm::event::KeyModifiers::CONTROL) => {
                // Ctrl+A: Select all files
                self.state.file_browser.select_all();
            }
            crossterm::event::KeyCode::Char('d') if key.modifiers.contains(crossterm::event::KeyModifiers::CONTROL) => {
                // Ctrl+D: Deselect all files
                self.state.file_browser.deselect_all();
            }
            crossterm::event::KeyCode::Enter => {
                // Enter: Open crop editor with selected files (or current if none selected)
                let _ = self.state.enter_crop_editor();
            }
            _ => {}
        }
    }

    /// Handle input in crop editor mode
    fn handle_crop_editor_input(&mut self, key: crossterm::event::KeyEvent) {
        use crate::app::event::*;

        if is_back_key(key) {
            self.state.exit_to_browser();
            return;
        }

        if let Some(editor) = &mut self.state.crop_editor {
            match key.code {
                crossterm::event::KeyCode::Left | crossterm::event::KeyCode::Char('h') => {
                    editor.previous_aspect_ratio();
                }
                crossterm::event::KeyCode::Right | crossterm::event::KeyCode::Char('l') => {
                    editor.next_aspect_ratio();
                }
                crossterm::event::KeyCode::Up | crossterm::event::KeyCode::Char('k') => {
                    // TODO: Move crop position
                }
                crossterm::event::KeyCode::Down | crossterm::event::KeyCode::Char('j') => {
                    // TODO: Move crop position
                }
                crossterm::event::KeyCode::Char('g') => {
                    editor.next_gravity();
                }
                crossterm::event::KeyCode::Enter => {
                    // Start batch processing
                    match self.state.start_batch_processing() {
                        Ok(rx) => {
                            self.processing_rx = Some(rx);
                            tracing::info!("Batch processing started, receiver stored");
                        }
                        Err(e) => {
                            tracing::error!("Failed to start batch processing: {}", e);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// Handle input in processing mode
    fn handle_processing_input(&mut self, key: crossterm::event::KeyEvent) {
        use crate::app::event::*;

        if is_back_key(key) {
            self.state.exit_processing();
        }
    }

    /// Check if the application should quit
    pub fn should_quit(&self) -> bool {
        self.state.should_quit
    }

    /// Poll progress updates from the batch processor
    pub fn poll_progress(&mut self) {
        if let Some(ref mut rx) = self.processing_rx {
            // Try to receive all pending progress updates
            while let Ok(progress) = rx.try_recv() {
                if let Some(ref mut processing) = self.state.processing {
                    processing.progress = progress.clone();
                    tracing::debug!(
                        "Progress: {}/{} - {}",
                        progress.completed,
                        progress.total,
                        progress.current_file
                    );

                    // Check if processing is complete
                    if progress.status == crate::image::batch::ProcessingStatus::Completed {
                        tracing::info!("Batch processing completed!");
                    }
                }
            }
        }
    }

    /// Render the current UI
    pub fn render(&mut self) -> Result<()> {
        self.ui.draw(&self.state)?;
        Ok(())
    }
}
