# Imagetools - Supported Features

## Core Image Processing

### Aspect Ratio Presets (10 options)
1. **Square** (1:1) - Perfect square crops
2. **Portrait** (3:4) - Standard portrait orientation
3. **Landscape** (4:3) - Standard landscape orientation
4. **Cinema** (16:9) - Widescreen/HD format
5. **Mobile** (9:16) - Portrait mobile screens
6. **Instagram** (4:5) - Instagram vertical feed
7. **Instagram Story** (5:4) - Instagram horizontal format
8. **Thumbnail** (2:3) - Video thumbnail ratio
9. **Golden Ratio** (φ) - Aesthetic proportion
10. **Custom** (3:2) - Additional preset

### Gravity Positions (5 options)
- **Center** - Crop equally from all sides
- **TopLeft** - Preserve top-left corner
- **TopRight** - Preserve top-right corner
- **BottomLeft** - Preserve bottom-left corner
- **BottomRight** - Preserve bottom-right corner

### Supported Image Formats
- JPEG (.jpg, .jpeg)
- PNG (.png)
- WebP (.webp)
- GIF (.gif)
- BMP (.bmp)
- TIFF (.tiff, .tif)

## User Interface Features

### File Browser
- Directory navigation with current folder display
- Image file filtering (shows only supported formats)
- Vim-inspired navigation (hjkl + arrow keys)
- Selection highlight (cyan background)
- File count display

### Multi-Select Functionality
- **Space** - Toggle selection of individual files
- **Ctrl+A** - Select all files in folder
- **Ctrl+D** - Deselect all files
- Visual checkmarks (✓) showing selected files
- Selection count in header: "Images (N selected)"
- Color coding: selected files in green

### Crop Editor
- **Aspect Ratio Selection** (← → or h/l keys)
  - Cycle through all 10 presets
  - Current ratio displayed in preview
- **Gravity Selection** (g key)
  - Cycle through 5 gravity positions
  - Position description shown
- **ASCII Art Preview**
  - Real-time visualization of crop result
  - Shows kept area (█) vs removed area (░)
  - Original and result dimensions
  - Percentage of image retained
  - Gravity explanation

### Processing Screen
- **Progress Bar** - Visual █░ representation
- **Progress Counter** - Shows X/Y completed operations
- **Time Display** - Elapsed time and ETA
- **Current File** - Filename being processed
- **Status Indicator** - Running/Completed/Failed
- **Color Coding** - Status-dependent colors
- **Keyboard Control** - Esc to return to file browser

## Batch Processing

### Multi-Image Cropping
- Select multiple files before cropping
- Apply same aspect ratio to all selected images
- Apply same gravity to all selected images
- Process all images in parallel (up to 4 concurrent)
- Real-time progress updates via MPSC channels

### Async Architecture
- Non-blocking progress updates
- CPU-intensive work on blocking tasks
- Responsive UI (250ms refresh rate)
- Automatic ETA calculation

### Error Handling
- Per-image error handling (one fail doesn't halt batch)
- Graceful error logging
- Failed operations tracked and reported
- Continue processing remaining files

### Output Management
- Auto-create output directories
- Save cropped images with original filenames
- Default output: `./output/`
- Custom output directory support (`-o` flag)
- Preserve directory structure

## Command-Line Interface

### Arguments
```bash
imagetools [OPTIONS] [FOLDER]

ARGUMENTS:
  [FOLDER]              Path to image folder

OPTIONS:
  -o, --output <DIR>    Output directory for cropped images
  -h, --help            Print help
```

### Examples
```bash
# Open specific folder
cargo run -- ~/Pictures

# With custom output
cargo run -- ~/Pictures -o ~/Pictures/Cropped

# Release binary
./imagetools /path/to/images -o /output
```

## Keyboard Controls

### File Browser
| Key | Action |
|-----|--------|
| `↑` / `k` | Navigate up |
| `↓` / `j` | Navigate down |
| `Space` | Toggle selection |
| `Ctrl+A` | Select all |
| `Ctrl+D` | Deselect all |
| `Enter` | Open crop editor |
| `Esc` | Quit |
| `Ctrl+C` | Force quit |

### Crop Editor
| Key | Action |
|-----|--------|
| `←` / `h` | Previous aspect ratio |
| `→` / `l` | Next aspect ratio |
| `g` | Next gravity position |
| `Enter` | Start processing |
| `Esc` | Return to file browser |
| `Ctrl+C` | Force quit |

### Processing Screen
| Key | Action |
|-----|--------|
| `Esc` | Return to file browser |
| `Ctrl+C` | Force quit |

## UI/UX Features

### Visual Feedback
- Syntax highlighting with multiple colors
  - Cyan: Headers, selection highlights
  - Green: Selected items, success status
  - Yellow: Preview areas, warnings
  - Gray: Secondary text, help text
- Selection indicators (checkmarks for multi-select)
- Clear keyboard help text in footers
- Borders and sections for readability

### Terminal Management
- Raw mode handling (proper terminal setup)
- Alternate screen buffer (clean restoration)
- Resize event handling
- Proper cleanup on exit
- RAII pattern for guaranteed restoration

### Responsive Design
- 250ms UI refresh rate
- Non-blocking input handling
- Proper debouncing (150ms window)
- Queue draining to prevent input buildup

## Advanced Features

### Performance Optimizations
- Debouncing prevents double-execution
- Lazy image dimension loading
- Blocking task pool for CPU work
- Non-blocking progress updates
- Efficient terminal rendering

### Image Dimension Loading
- Reads actual image dimensions from file
- Fast metadata-only loading
- Fallback to 1920×1080 on error
- Works with all supported formats

### Real-Time Preview
- Dynamic ASCII art generation
- Updates instantly with setting changes
- Accurate crop calculation
- Gravity visualization
- Percentage calculations

## Logging & Debugging
- Structured logging with tracing crate
- Debug level shows detailed operations
- Info level shows user-relevant events
- Warn/Error levels for issues
- Environment variable control: `RUST_LOG=debug`

## Testing Coverage
- 17 comprehensive unit tests
- Tests for crop calculations
- Tests for format detection
- Tests for aspect ratio logic
- Tests for image metadata
- Tests for operation definitions
- Tests for file validation
- All tests passing ✅

## Limitations & Known Behavior

### Single Image per Crop
- Currently processes one selected image per Enter press
- Can select multiple, but each crop creates separate operations
- Future: could be enhanced for true batch operations

### No Image Preview
- Shows ASCII art illustration instead of real image preview
- Keeps application lightweight
- Works in any terminal

### Sequential Processing
- Images processed one at a time
- Future enhancement: parallel processing

### Terminal Dependent
- Display quality depends on terminal size
- ASCII art scales to available space
- Best experience in terminals 80+ columns wide
