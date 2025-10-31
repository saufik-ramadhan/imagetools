//! File browser widget for selecting images

use std::path::PathBuf;

/// File browser for navigating and selecting image files
#[derive(Debug, Clone)]
pub struct FileBrowser {
    current_path: PathBuf,
    selected_index: usize,
    files: Vec<PathBuf>,
}

impl FileBrowser {
    /// Create a new file browser
    pub fn new(path: PathBuf) -> Self {
        Self {
            current_path: path,
            selected_index: 0,
            files: Vec::new(),
        }
    }

    /// Get the currently selected file
    pub fn selected(&self) -> Option<&PathBuf> {
        self.files.get(self.selected_index)
    }

    /// Move selection up
    pub fn select_previous(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }

    /// Move selection down
    pub fn select_next(&mut self) {
        if self.selected_index < self.files.len().saturating_sub(1) {
            self.selected_index += 1;
        }
    }

    /// Get number of files
    pub fn file_count(&self) -> usize {
        self.files.len()
    }
}
