//! UI rendering logic for the TUI

use crate::app::state::{AppMode, AppState};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame, Terminal,
};
use std::io;

/// The UI application wrapper
pub struct App {
    pub terminal: Terminal<CrosstermBackend<io::Stdout>>,
}

impl App {
    /// Create a new UI application
    pub fn new() -> anyhow::Result<Self> {
        let terminal = crate::ui::init_terminal()?;
        Ok(Self { terminal })
    }

    /// Update terminal size (called on resize events)
    pub fn update_size(&mut self, _width: u16, _height: u16) {
        // Ratatui handles this automatically
    }

    /// Draw the current state to the terminal
    pub fn draw(&mut self, state: &AppState) -> anyhow::Result<()> {
        self.terminal.draw(|frame| {
            match state.mode {
                AppMode::FileBrowser => {
                    draw_file_browser(frame, state);
                }
                AppMode::CropEditor => {
                    draw_crop_editor(frame, state);
                }
                AppMode::Processing => {
                    draw_processing(frame, state);
                }
                AppMode::Confirmation => {
                    draw_confirmation(frame, state);
                }
            }
        })?;
        Ok(())
    }

    /// Restore the terminal when done
    pub fn restore(self) -> anyhow::Result<()> {
        crate::ui::restore_terminal(self.terminal)?;
        Ok(())
    }
}

/// Draw the file browser screen
fn draw_file_browser(frame: &mut Frame, state: &AppState) {
    let area = frame.size();

    // Create layout with header, file list, and footer
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(10),
            Constraint::Length(3),
        ])
        .split(area);

    // Header
    let title = vec![
        Line::from(vec![
            Span::styled("imagetools ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw("- Batch Photo Cropper"),
        ]),
    ];
    let header = Paragraph::new(title)
        .block(Block::default().borders(Borders::BOTTOM));
    frame.render_widget(header, chunks[0]);

    // File list
    let selected_count = state.file_browser.selected_count();
    let files: Vec<ListItem> = state
        .file_browser
        .files
        .iter()
        .enumerate()
        .map(|(idx, path)| {
            let filename = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown");

            // Check if file is selected
            let is_selected = state.file_browser.is_selected(idx);
            let is_cursor = idx == state.file_browser.selected_index;

            // Show checkbox and filename
            let checkbox = if is_selected { "✓ " } else { "  " };
            let display_text = format!("[{}] {}", checkbox, filename);

            let style = if is_cursor {
                Style::default()
                    .bg(Color::Cyan)
                    .fg(Color::Black)
                    .add_modifier(Modifier::BOLD)
            } else if is_selected {
                Style::default()
                    .fg(Color::Green)
            } else {
                Style::default()
            };

            ListItem::new(display_text).style(style)
        })
        .collect();

    let title = if selected_count > 0 {
        format!("Images ({} selected)", selected_count)
    } else {
        "Images".to_string()
    };

    let file_list = List::new(files)
        .block(Block::default().title(title).borders(Borders::ALL))
        .style(Style::default().fg(Color::White));

    frame.render_widget(file_list, chunks[1]);

    // Footer with help text (two lines for clarity)
    let help_text = vec![
        Line::from(vec![
            Span::styled("↑↓", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(" Navigate | "),
            Span::styled("Space", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(" Toggle | "),
            Span::styled("Ctrl+A", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(" Select All | "),
            Span::styled("Ctrl+D", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(" Deselect All"),
        ]),
        Line::from(vec![
            Span::styled("Enter", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(" Crop | "),
            Span::styled("Esc", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(" Quit"),
        ]),
    ];

    let footer = Paragraph::new(help_text)
        .block(Block::default().borders(Borders::TOP))
        .style(Style::default().fg(Color::DarkGray));

    frame.render_widget(footer, chunks[2]);
}

/// Generate ASCII art crop preview showing how the image will be cropped
fn generate_crop_preview(
    editor: &crate::app::state::CropEditorState,
    preview_width: u16,
    preview_height: u16,
) -> Vec<Line<'static>> {
    let mut lines = Vec::new();

    // Add information header
    lines.push(Line::from(format!(
        "Original: {}×{} | Target: {} | Gravity: {:?}",
        editor.image_width, editor.image_height, editor.aspect_ratio, editor.gravity
    )));

    // Calculate what the crop will look like
    let (crop_width, crop_height, crop_x, crop_y) =
        calculate_crop_preview(editor.image_width, editor.image_height, editor.aspect_ratio, editor.gravity);

    lines.push(Line::from(""));

    // Create ASCII art preview
    let preview_scale_x = (editor.image_width as f64) / (preview_width as f64 - 4.0);
    let preview_scale_y = (editor.image_height as f64) / (preview_height as f64 - 8.0);

    // Draw the preview grid
    let grid_width = (preview_width as usize).saturating_sub(4);
    let grid_height = 8;

    // Calculate crop area in preview coordinates
    let crop_x_preview = (crop_x as f64 / preview_scale_x).max(0.0) as usize;
    let crop_y_preview = (crop_y as f64 / preview_scale_y).max(0.0) as usize;
    let crop_w_preview = ((crop_width as f64 / preview_scale_x).min(grid_width as f64)) as usize;
    let crop_h_preview = ((crop_height as f64 / preview_scale_y).min(grid_height as f64)) as usize;

    // Draw grid
    for row in 0..grid_height {
        let mut line_content = String::from("  ");
        for col in 0..grid_width {
            let is_in_crop = row >= crop_y_preview
                && row < crop_y_preview + crop_h_preview.max(1)
                && col >= crop_x_preview
                && col < crop_x_preview + crop_w_preview.max(1);

            if is_in_crop {
                line_content.push('█'); // Solid block for crop area
            } else {
                line_content.push('░'); // Light block for removed area
            }
        }
        lines.push(Line::from(line_content));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(format!(
        "Crop Result: {}×{} | Kept: {:.1}% of image",
        crop_width,
        crop_height,
        ((crop_width as f64 * crop_height as f64) / (editor.image_width as f64 * editor.image_height as f64)
            * 100.0)
    )));

    // Show gravity position legend
    let gravity_text = match editor.gravity {
        crate::image::crop::Gravity::Center => "Gravity: CENTER (crop from all sides equally)",
        crate::image::crop::Gravity::TopLeft => "Gravity: TOP-LEFT (removes bottom & right)",
        crate::image::crop::Gravity::TopRight => "Gravity: TOP-RIGHT (removes bottom & left)",
        crate::image::crop::Gravity::BottomLeft => "Gravity: BOTTOM-LEFT (removes top & right)",
        crate::image::crop::Gravity::BottomRight => "Gravity: BOTTOM-RIGHT (removes top & left)",
    };
    lines.push(Line::from(gravity_text));

    lines
}

/// Calculate crop dimensions and position for preview
fn calculate_crop_preview(
    image_width: u32,
    image_height: u32,
    aspect_ratio: crate::models::crop_preset::AspectRatio,
    gravity: crate::image::crop::Gravity,
) -> (u32, u32, u32, u32) {
    use crate::image::crop::{Gravity};

    let (ratio_num, ratio_den) = aspect_ratio.ratio();
    let target_ratio = ratio_num as f64 / ratio_den as f64;
    let image_ratio = image_width as f64 / image_height as f64;

    let (crop_width, crop_height) = if image_ratio > target_ratio {
        // Image is wider than target - crop width
        let width = ((image_height as f64 * target_ratio) as u32).min(image_width);
        (width, image_height)
    } else {
        // Image is taller than target - crop height
        let height = ((image_width as f64 / target_ratio) as u32).min(image_height);
        (image_width, height)
    };

    // Calculate position based on gravity
    let (crop_x, crop_y) = match gravity {
        Gravity::Center => (
            ((image_width - crop_width) / 2) as u32,
            ((image_height - crop_height) / 2) as u32,
        ),
        Gravity::TopLeft => (0, 0),
        Gravity::TopRight => ((image_width - crop_width) as u32, 0),
        Gravity::BottomLeft => (0, (image_height - crop_height) as u32),
        Gravity::BottomRight => ((image_width - crop_width) as u32, (image_height - crop_height) as u32),
    };

    (crop_width, crop_height, crop_x, crop_y)
}

/// Draw the crop editor screen
fn draw_crop_editor(frame: &mut Frame, state: &AppState) {
    let area = frame.size();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(15),
            Constraint::Length(5),
        ])
        .split(area);

    // Header
    if let Some(editor) = &state.crop_editor {
        let filename = editor
            .selected_image
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown");

        let title = vec![
            Line::from(vec![
                Span::styled("Crop Editor ", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
                Span::raw(format!("- {}", filename)),
            ]),
        ];
        let header = Paragraph::new(title)
            .block(Block::default().borders(Borders::BOTTOM));
        frame.render_widget(header, chunks[0]);

        // Generate and display ASCII art crop preview
        let preview_lines = generate_crop_preview(editor, chunks[1].width, chunks[1].height);
        let preview = Paragraph::new(preview_lines)
            .block(Block::default().title("Crop Preview").borders(Borders::ALL))
            .style(Style::default().fg(Color::Yellow));

        frame.render_widget(preview, chunks[1]);

        // Controls
        let controls = vec![
            Line::from(vec![
                Span::styled("←→", Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(" Aspect Ratio | "),
                Span::styled("G", Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(" Gravity | "),
                Span::styled("Enter", Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(" Crop | "),
                Span::styled("Esc", Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(" Back"),
            ]),
        ];
        let footer = Paragraph::new(controls)
            .block(Block::default().borders(Borders::TOP))
            .style(Style::default().fg(Color::DarkGray));

        frame.render_widget(footer, chunks[2]);
    }
}

/// Draw the processing screen
fn draw_processing(frame: &mut Frame, state: &AppState) {
    let area = frame.size();

    if let Some(processing) = &state.processing {
        let progress = &processing.progress;
        let percentage = processing.percentage();
        let elapsed = processing.elapsed();

        // Create progress bar
        let bar_width = 40usize;
        let filled = (bar_width * percentage as usize) / 100;
        let empty = bar_width - filled;
        let progress_bar = format!(
            "[{}{}] {}%",
            "█".repeat(filled),
            "░".repeat(empty),
            percentage
        );

        // Format elapsed time
        let elapsed_secs = elapsed.as_secs();
        let elapsed_str = if elapsed_secs < 60 {
            format!("{}s", elapsed_secs)
        } else {
            format!("{}m {}s", elapsed_secs / 60, elapsed_secs % 60)
        };

        // Estimate time remaining
        let time_remaining = if percentage > 0 && percentage < 100 {
            let total_time_ms = (elapsed.as_millis() as f64) / (percentage as f64);
            let remaining_ms = (total_time_ms * ((100 - percentage) as f64)) as u64;
            let remaining_secs = remaining_ms / 1000;
            if remaining_secs < 60 {
                format!("~{}s", remaining_secs)
            } else {
                format!("~{}m", remaining_secs / 60)
            }
        } else {
            "...".to_string()
        };

        let message = vec![
            Line::from(""),
            Line::from(vec![
                Span::styled(
                    "Processing Images ",
                    Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
                ),
                Span::raw(format!("({}/{})", progress.completed, progress.total)),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::raw("Current: "),
                Span::styled(
                    progress.current_file.clone(),
                    Style::default().fg(Color::Cyan),
                ),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::raw("Progress: "),
                Span::styled(progress_bar, Style::default().fg(Color::Yellow)),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::raw("Elapsed: "),
                Span::raw(elapsed_str),
                Span::raw(" | Remaining: "),
                Span::raw(time_remaining),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled(
                    match progress.status {
                        crate::image::batch::ProcessingStatus::Running => "Running...",
                        crate::image::batch::ProcessingStatus::Completed => "✓ Completed!",
                        crate::image::batch::ProcessingStatus::Failed => "✗ Failed",
                        crate::image::batch::ProcessingStatus::Cancelled => "⊘ Cancelled",
                    },
                    match progress.status {
                        crate::image::batch::ProcessingStatus::Running => {
                            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
                        }
                        crate::image::batch::ProcessingStatus::Completed => {
                            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
                        }
                        _ => Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
                    },
                ),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled("Esc", Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(" to go back"),
            ]),
        ];

        let paragraph = Paragraph::new(message)
            .block(Block::default().title("Processing").borders(Borders::ALL))
            .style(Style::default().fg(Color::White));

        frame.render_widget(paragraph, area);
    }
}

/// Draw confirmation dialog
fn draw_confirmation(frame: &mut Frame, _state: &AppState) {
    let area = frame.size();

    let message = vec![
        Line::from("Are you sure you want to proceed?"),
        Line::from(""),
        Line::from("This will crop and save the image."),
    ];

    let paragraph = Paragraph::new(message)
        .block(Block::default().title("Confirmation").borders(Borders::ALL));

    frame.render_widget(paragraph, area);
}
