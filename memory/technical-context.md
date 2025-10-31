# Technical Context - Imagetools Architecture

## Language & Edition
- **Language**: Rust
- **Edition**: 2021

## Core Dependencies

### UI/Terminal
- **ratatui** 0.27 - Terminal UI framework
- **crossterm** 0.27 - Terminal abstraction layer

### Image Processing
- **image** 0.24 - Image format handling
  - Supports: JPEG, PNG, WebP, GIF, BMP, TIFF

### Async Runtime
- **tokio** 1 - Multi-threaded async runtime
  - MPSC channels for event communication
  - Task spawning (async and blocking)
  - Blocking task pool for CPU work

### CLI
- **clap** 4.4 - Command-line argument parsing
  - Positional arguments
  - Optional parameters
  - Auto help generation

### Logging
- **tracing** 0.1 - Structured logging
- **tracing-subscriber** 0.3 - Log filtering and formatting

### Error Handling
- **anyhow** 1.0 - Error context and chains
- **thiserror** 1.0 - Custom error types

## Architecture Layers

### Data Layer (models/)
- crop_preset.rs: AspectRatio enum (10 presets)
- image.rs: ImageMetadata struct
- operation.rs: ImageOperation type

### Processing Layer (image/)
- crop.rs: crop_image() with Gravity support
- formats.rs: Format detection
- batch.rs: BatchProcessor for async operations

### State Management (app/)
- state.rs: AppState, FileBrowserState, CropEditorState
- event.rs: Event system, keyboard handling
- app.rs: Application controller

### UI Layer (ui/)
- render.rs: Screen rendering functions
- theme.rs: Color definitions
- mod.rs: Terminal setup/cleanup

## Key Design Patterns

### Event-Driven Architecture
Terminal Input → Event Channel → App Handler → State Update → Render

### Mode-Based State Machine
FileBrowser ↔ CropEditor → Processing → FileBrowser

### RAII Pattern
- Terminal raw mode automatically disabled
- Alternate screen automatically restored
- Channels cleaned up on drop

### Async Patterns
- Event listener task (250ms tick)
- Batch processor task (sequential images)
- Blocking task pool (CPU-intensive crop)

## Performance

### Time Complexity
- File listing: O(n)
- Aspect ratio: O(1)
- Crop calculation: O(1)
- Preview: O(w*h)
- Batch: O(n)

### Space Complexity
- Image in memory: O(w*h*bpp)
- File list: O(n)
- Selection: O(n)

## Platform Support

### Tested
- Linux
- macOS
- Windows (WSL + native)

### Requirements
- 80x24 terminal minimum
- Color support (256+ colors)
- Rust 1.56+

## Code Quality

- Zero unsafe code
- No unwrap in library
- Proper error handling
- 17/17 tests passing
- Full documentation

## Build Information

- Edition: 2021
- Debug build: ~4s
- Release build: ~5s
- Binary size: 2.3MB (release)
