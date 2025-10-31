# Imagetools Project Context

## Project Overview
A terminal-based image editing application built with Rust. Provides an interactive TUI (Terminal User Interface) for batch photo processing with a focus on aspect ratio cropping capabilities. Designed for developers and power users who prefer efficient command-line workflows.

**Project Type**: Desktop Application (TUI-based)
**Primary Language**: Rust
**Status**: In Development
**Initial Feature**: Batch photo cropping with aspect ratio support (1:1, 3:4, 16:9, etc.)

## Project Structure

```
imagetools/
├── src/
│   ├── main.rs                 # Application entry point
│   ├── app/
│   │   ├── mod.rs             # App state and lifecycle
│   │   ├── event.rs           # Event handling (input, key bindings)
│   │   └── state.rs           # Application state management
│   ├── ui/
│   │   ├── mod.rs             # TUI rendering and layout
│   │   ├── widgets/           # Custom ratatui widget implementations
│   │   │   ├── file_browser.rs
│   │   │   ├── preview.rs
│   │   │   └── crop_editor.rs
│   │   └── theme.rs           # Color scheme and styling
│   ├── image/
│   │   ├── mod.rs             # Image processing module
│   │   ├── crop.rs            # Cropping logic with aspect ratios
│   │   ├── batch.rs           # Batch processing operations
│   │   └── formats.rs         # Supported image formats
│   ├── models/
│   │   ├── mod.rs
│   │   ├── image.rs           # Image metadata and operations
│   │   ├── crop_preset.rs     # Aspect ratio presets (1:1, 3:4, etc.)
│   │   └── operation.rs       # Image operation queue
│   └── utils/
│       ├── mod.rs
│       ├── logger.rs          # Logging utilities
│       └── validators.rs      # Input validation
├── tests/                      # Integration and unit tests
│   ├── crop_tests.rs
│   └── batch_tests.rs
├── docs/                       # Documentation
│   ├── ARCHITECTURE.md
│   ├── KEYBINDINGS.md
│   └── USAGE.md
├── Cargo.toml                  # Rust project manifest
├── Cargo.lock                  # Dependency lock file
├── .gitignore
└── README.md                   # Project README
```

## Getting Started

### Prerequisites
- Rust 1.70+ (install via [rustup](https://rustup.rs/))
- Cargo (included with Rust)
- Image processing libraries: libpng, libjpeg (platform-dependent)
  - **Linux (Ubuntu/Debian)**: `sudo apt-get install libpng-dev libjpeg-dev`
  - **macOS**: `brew install libpng libjpeg`
  - **Windows**: Pre-built binaries handled by vcpkg/cargo

### Installation
```bash
# Clone the repository
git clone [repository-url]

# Navigate to project directory
cd imagetools

# Build the project
cargo build --release

# Dependencies will be automatically fetched
```

### Running the Project
```bash
# Development/Debug mode (slower, better debugging)
cargo run

# Release mode (optimized)
cargo run --release

# Run tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Check code without building
cargo check

# Run with logging
RUST_LOG=debug cargo run
```

## Key Technologies & Dependencies

### Core Dependencies
- **TUI Framework**: [ratatui](https://github.com/ratatui-org/ratatui) - Terminal UI library
- **Image Processing**:
  - [image](https://github.com/image-rs/image) - Core image loading and saving
  - [imageproc](https://github.com/image-rs/imageproc) - Image processing algorithms (if needed)
- **Async Runtime**: [tokio](https://tokio.rs/) - Async I/O for batch operations
- **CLI Argument Parsing**: [clap](https://docs.rs/clap/latest/clap/) - Command-line arguments
- **Logging**: [tracing](https://docs.rs/tracing/) + [tracing-subscriber](https://docs.rs/tracing-subscriber/)
- **Error Handling**: [anyhow](https://docs.rs/anyhow/) / [thiserror](https://docs.rs/thiserror/)

### Development Dependencies
- **Testing**: Built-in Rust test framework
- **Linting & Formatting**:
  - `rustfmt` - Code formatting (built-in)
  - `clippy` - Linting (built-in): `cargo clippy`
- **Code Coverage**: [tarpaulin](https://github.com/xd009642/tarpaulin)

## Architecture & Design

### Core Modules

1. **App Module** (`src/app/`)
   - State management for application lifecycle
   - Event handling and input processing
   - Mode switching (file browser, crop editor, preview, etc.)

2. **UI Module** (`src/ui/`)
   - Terminal UI rendering using ratatui
   - Layout management and widget rendering
   - Keyboard shortcuts and navigation
   - Color theming and styling

3. **Image Processing Module** (`src/image/`)
   - **crop.rs**: Aspect ratio calculation and cropping logic
   - **batch.rs**: Batch operation queue and processing
   - **formats.rs**: Supported image formats (PNG, JPEG, WebP, etc.)

4. **Models Module** (`src/models/`)
   - **crop_preset.rs**: Predefined aspect ratios (1:1, 3:4, 16:9, 4:5, etc.)
   - **image.rs**: Image metadata, dimensions, and operations
   - **operation.rs**: Queued image operations for batch processing

5. **Utils Module** (`src/utils/`)
   - Logging and error handling
   - Input validation and path handling

### Design Patterns Used
- **State Pattern**: Multiple UI modes (FileSelect, CropEditor, Preview, Processing)
- **Command Pattern**: Image operations queued for batch execution
- **Builder Pattern**: Image crop configuration
- **Observer Pattern**: Event-driven input handling
- Separation of concerns: UI rendering, business logic, and data models
- Custom error types for domain-specific error handling

### Data Flow
```
Input (Keyboard) → Event Handler → App State → Image Processing → UI Render → Terminal
```

## Code Style & Conventions

### Naming Conventions (Rust Standards)
- **Variables & Functions**: `snake_case` (`image_buffer`, `process_batch`, `crop_image`)
- **Structs & Enums**: `PascalCase` (`ImageProcessor`, `CropPreset`, `AppState`)
- **Constants & Statics**: `UPPER_SNAKE_CASE` (`MAX_IMAGE_SIZE`, `DEFAULT_ASPECT_RATIO`)
- **Modules & Files**: `snake_case` (`crop.rs`, `batch.rs`, `file_browser.rs`)
- **Type Parameters**: Single capital letters (`T`, `E`) or descriptive (`ImageType`)

### Code Standards
- Follow Rust naming conventions (enforced by clippy)
- Use `cargo fmt` before committing
- Run `cargo clippy` to catch common mistakes
- Comprehensive error handling with custom error types
- Documentation comments for public APIs using `///` (doc comments)
- Avoid unwrap() in library code; use Result types
- Maximum line length: 100 characters (guideline, not strict)

### Documentation Style
```rust
/// Crops an image to a specified aspect ratio.
///
/// # Arguments
/// * `image_path` - Path to the image file
/// * `aspect_ratio` - Target aspect ratio (e.g., "1:1", "3:4")
///
/// # Returns
/// * `Result<DynamicImage, CropError>` - Cropped image or error
///
/// # Examples
/// ```
/// let cropped = crop_image("photo.jpg", "1:1")?;
/// ```
pub fn crop_image(image_path: &str, aspect_ratio: &str) -> Result<DynamicImage, CropError> {
    // Implementation
}
```

### Git Conventions
```
feat: Add aspect ratio 16:9 cropping support
fix: Fix panic in batch processing with empty list
docs: Update keybindings documentation
style: Format code with rustfmt
refactor: Extract crop logic into separate module
test: Add tests for aspect ratio calculations
perf: Optimize batch image loading with async
chore: Update ratatui dependency to 0.27
```

## Common Tasks

### Adding a New Feature
1. Create feature branch: `git checkout -b feat/feature-name`
2. Add new module/file in appropriate `src/` subdirectory
3. Implement feature with tests in `tests/` directory
4. Run code quality checks:
   ```bash
   cargo fmt
   cargo clippy -- -D warnings
   cargo test
   ```
5. Create pull request with detailed description

### Adding a New Aspect Ratio Preset
1. Edit `src/models/crop_preset.rs`
2. Add new variant to `AspectRatio` enum
3. Implement ratio calculation in `calculate_dimensions()` method
4. Add corresponding test case in same file
5. Update UI keybindings in `docs/KEYBINDINGS.md`

Example:
```rust
pub enum AspectRatio {
    Square,        // 1:1
    ThreeToFour,   // 3:4
    SixteenToNine, // 16:9
    NineToSixteen, // 9:16 (new)
    // ...
}
```

### Running Tests
```bash
# Run all tests
cargo test

# Run tests with output (useful for debugging)
cargo test -- --nocapture --test-threads=1

# Run specific test
cargo test crop_to_aspect_ratio -- --exact

# Run tests for a specific module
cargo test image::crop --lib
```

### Code Quality Checks
```bash
# Format code
cargo fmt

# Check formatting (without applying)
cargo fmt -- --check

# Run linter
cargo clippy -- -D warnings

# Check for unused dependencies
cargo clippy

# View generated documentation
cargo doc --open
```

### Building for Release
```bash
# Build optimized binary
cargo build --release

# Binary location: target/release/imagetools

# Strip debug symbols for smaller size
cargo build --release
strip target/release/imagetools
```

## Configuration

### Cargo.toml Key Sections
```toml
[package]
name = "imagetools"
version = "0.1.0"
edition = "2021"

[dependencies]
ratatui = "0.27"
image = "0.24"
tokio = { version = "1", features = ["full"] }
clap = { version = "4.4", features = ["derive"] }
tracing = "0.1"
tracing-subscriber = "0.3"
anyhow = "1.0"

[dev-dependencies]
tempfile = "3"
```

### Environment Variables
Set via command line or shell:
```bash
# Enable debug logging
RUST_LOG=debug cargo run

# Enable trace logging
RUST_LOG=trace cargo run

# Multiple modules
RUST_LOG=imagetools::image=debug,imagetools::ui=info cargo run

# Disable colored output for piping
NO_COLOR=1 cargo run
```

### Supported Image Formats
Configured in `src/image/formats.rs`:
- **Input**: JPEG, PNG, WebP, GIF, BMP, TIFF
- **Output**: JPEG, PNG, WebP
- Maximum image size: 500MB (configurable)

## Documentation

### Key Files
- `README.md` - Project overview, installation, and quick start
- `docs/ARCHITECTURE.md` - Detailed architecture and module breakdown
- `docs/KEYBINDINGS.md` - TUI keyboard shortcuts and navigation
- `docs/USAGE.md` - User guide and workflow examples
- `docs/CONTRIBUTING.md` - Contribution guidelines
- `docs/BATCH_OPERATIONS.md` - Batch processing guide

### Doc Comment Style (Rust)
```rust
/// Crops an image to a specified aspect ratio.
///
/// This function calculates the optimal crop dimensions based on the
/// provided aspect ratio and applies the crop to the image.
///
/// # Arguments
/// * `path` - Path to the source image file
/// * `aspect_ratio` - Target aspect ratio (e.g., AspectRatio::Square)
/// * `gravity` - Crop gravity (center, top, bottom, etc.)
///
/// # Returns
/// Returns a `DynamicImage` with the cropped dimensions
///
/// # Errors
/// Returns `CropError::InvalidFormat` if the image format is not supported
/// Returns `CropError::InvalidDimensions` if aspect ratio produces invalid size
///
/// # Examples
/// ```
/// let cropped = crop_image("photo.jpg", AspectRatio::ThreeToFour, Gravity::Center)?;
/// cropped.save("output.jpg")?;
/// ```
pub fn crop_image(
    path: &str,
    aspect_ratio: AspectRatio,
    gravity: Gravity,
) -> Result<DynamicImage, CropError> {
    // Implementation
}
```

### Inline Comments
- Use `//` for single line comments
- Keep comments concise and explain *why*, not *what*
- Document non-obvious logic and edge cases

## Dependencies & Versions

### Critical Dependencies
- **ratatui**: 0.27+ - TUI framework (monitor for breaking changes)
- **image**: 0.24+ - Image format support (affects format compatibility)
- **tokio**: 1.0+ - Async runtime for batch operations
- Update frequency: Check monthly via `cargo update`

### Dependency Management
```bash
# Check for outdated dependencies
cargo outdated

# Update to latest compatible versions
cargo update

# Check for security vulnerabilities
cargo audit

# Generate dependency tree
cargo tree
```

### Compatibility Notes
- Requires Rust 1.70+ due to MSRV in dependencies
- Cross-platform: Linux, macOS, Windows (all tested)
- Terminal requirements: 24x80 minimum, 256-color support recommended

## Common Issues & Solutions

### Issue: "thread 'main' panicked at 'not in a Tokio runtime'"
**Solution**: Ensure async code is wrapped in `tokio::main` or `tokio::runtime::Runtime::new()`

### Issue: Image processing fails with large files
**Problem**: Out of memory during batch processing
**Solution**:
- Process images asynchronously with limited concurrency
- Add memory limit checks in `src/image/batch.rs`
- Reduce batch size or process in smaller chunks

### Issue: TUI doesn't render correctly in terminal
**Problem**: Garbled characters or missing colors
**Solution**:
- Verify terminal supports 256-color mode: `echo $TERM`
- Ensure terminal size is at least 24x80
- Set `TERM=xterm-256color` if needed
- Disable alternate screen buffer in ratatui if problematic

### Issue: Aspect ratio calculation gives unexpected dimensions
**Problem**: Rounding errors in crop dimensions
**Solution**: Check `src/models/crop_preset.rs` for proper rounding logic
- Use integer arithmetic where possible
- Document rounding behavior in comments

### Issue: Compilation fails with "linking with cc failed"
**Problem**: Missing system image libraries
**Solution**:
- **macOS**: `brew install libpng libjpeg`
- **Linux**: `sudo apt-get install libpng-dev libjpeg-dev`
- **Windows**: Dependencies bundled with vcpkg

### Issue: Tests fail with "file not found"
**Problem**: Test fixtures in wrong location
**Solution**: Use `std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))` for test files

## Performance Considerations

### Image Processing
- **CPU-bound**: Image processing is intensive; use release builds for performance
- **Memory**: Load images into memory; monitor RAM during batch operations
- **Batch Processing**: Process multiple images concurrently with tokio
  - Limit concurrent tasks to avoid memory exhaustion
  - Use channel-based task queuing

### Optimization Tips
- Profile with `cargo build --release`
- Use `perf` on Linux for profiling: `cargo flamegraph`
- Monitor TUI render performance - keep frame rate ~20 FPS
- Cache crop calculations when possible
- Use arc/rc for shared image data in batch processing

### Terminal Performance
- Large terminal buffers can slow rendering
- Minimize redraws in ratatui
- Test on slower terminals (SSH connections)

## Debugging

### Debug Build & Logging
```bash
# Run with debug logging
RUST_LOG=debug cargo run

# Trace level (very verbose)
RUST_LOG=trace cargo run

# Specific module tracing
RUST_LOG=imagetools::image=debug,imagetools::ui=info cargo run
```

### Debugging with lldb/gdb
```bash
# Build with debug symbols
cargo build

# Start debugger
rust-lldb target/debug/imagetools
# or
rust-gdb target/debug/imagetools
```

### Logging Infrastructure
- Uses `tracing` crate for structured logging
- Log levels: ERROR, WARN, INFO, DEBUG, TRACE
- Configure in main.rs or `src/utils/logger.rs`
- All public functions should have appropriate log statements

## Useful Resources

- **[ratatui Documentation](https://docs.rs/ratatui/)** - TUI framework docs
- **[image-rs Docs](https://docs.rs/image/)** - Image processing library
- **[Tokio Guide](https://tokio.rs/tokio/tutorial)** - Async runtime
- **[The Rust Book](https://doc.rust-lang.org/book/)** - Language fundamentals
- **[Rust by Example](https://doc.rust-lang.org/rust-by-example/)** - Practical examples
- **[Crossterm](https://docs.rs/crossterm/)** - Terminal abstraction (used by ratatui)

## First Feature Roadmap: Batch Crop Operations

### Phase 1: Core Crop Functionality ✓
- [ ] `src/models/crop_preset.rs` - Aspect ratio presets (1:1, 3:4, 16:9, 4:5, 9:16)
- [ ] `src/image/crop.rs` - Crop algorithm with aspect ratio support
- [ ] `src/image/formats.rs` - Format detection and support matrix
- [ ] Unit tests for crop calculations

### Phase 2: UI & Interaction
- [ ] `src/ui/widgets/file_browser.rs` - Navigate and select image files
- [ ] `src/ui/widgets/preview.rs` - Display image preview in TUI
- [ ] `src/ui/widgets/crop_editor.rs` - Interactive crop preview with aspect ratio selection
- [ ] `src/app/event.rs` - Keyboard input handling

### Phase 3: Batch Processing
- [ ] `src/image/batch.rs` - Batch operation queue and execution
- [ ] Queue UI showing progress
- [ ] Concurrent batch processing with tokio
- [ ] Output format/location selection

### Phase 4: Polish
- [ ] Error handling and user feedback
- [ ] Progress indicators for long operations
- [ ] Undo/redo functionality (optional)
- [ ] Configuration persistence

## Project Maintenance

### Code Review Checklist
- [ ] All tests pass: `cargo test`
- [ ] Linting passes: `cargo clippy -- -D warnings`
- [ ] Formatting correct: `cargo fmt --check`
- [ ] No new compiler warnings: `cargo check`
- [ ] Documentation updated (`///` comments)
- [ ] New modules added to `src/lib.rs` or appropriate parent
- [ ] Performance impact assessed with `--release` builds

### Rust-Specific Quality Checks
- [ ] No unwrap() in library code (use Result/Option)
- [ ] No mutable static variables
- [ ] Proper lifetime handling in borrowed code
- [ ] Error types implement Display and std::error::Error
- [ ] Async functions return Future, not use #[tokio::main]

### Regular Maintenance Tasks
- Update dependencies monthly: `cargo update`
- Check security advisories: `cargo audit`
- Monitor ratatui updates (TUI framework)
- Review and close stale GitHub issues
- Update documentation as features change
- Test on different terminal emulators

## Contact & Support

- **Issue Tracking**: [Repository GitHub Issues]
- **Documentation**: See `docs/` directory
- **Build Issues**: Check `Common Issues & Solutions` section above

## License

[Specify: MIT / Apache 2.0 / GPL / Other]

---

**Last Updated**: 2025-10-31

**Next Steps for Development**:
1. Initialize Cargo project with dependencies
2. Create project structure (src/ subdirectories)
3. Implement `src/models/crop_preset.rs` (Phase 1)
4. Build out image processing module
5. Create basic TUI with ratatui

**Note**: This file should be updated whenever project structure, setup process, dependencies, or conventions change.
