# Imagetools

A powerful, terminal-based image editing application built with Rust. Process images efficiently with an interactive TUI (Terminal User Interface) designed for developers and power users who prefer command-line workflows.

## Features

- **Batch Image Cropping** - Process multiple images with customizable aspect ratios
- **Aspect Ratio Presets** - Built-in presets for common formats: 1:1 (square), 3:4, 16:9, 4:5, 9:16, and more
- **Interactive Preview** - Real-time preview of crops with gravity options (center, top, bottom, etc.)
- **Async Batch Processing** - Concurrent image processing for optimal performance
- **Multiple Format Support** - Work with JPEG, PNG, WebP, GIF, BMP, and TIFF
- **Cross-Platform** - Runs on Linux, macOS, and Windows

## Prerequisites

Before you begin, ensure you have the following installed:

- **Rust 1.70+** - Install from [rustup.rs](https://rustup.rs/)
- **Cargo** - Included with Rust
- **System Image Libraries**:
  - **Linux (Ubuntu/Debian)**: `sudo apt-get install libpng-dev libjpeg-dev`
  - **macOS**: `brew install libpng libjpeg`
  - **Windows**: Pre-built binaries handled by vcpkg

### Minimum Terminal Requirements

- **Size**: 24x80 characters minimum
- **Colors**: 256-color support recommended
- **Supported Terminals**: Most modern terminal emulators (iTerm2, Terminal.app, Windows Terminal, GNOME Terminal, etc.)

## Installation

### From Source

1. **Clone the repository**
   ```bash
   git clone <repository-url>
   cd imagetools
   ```

2. **Build the project**
   ```bash
   cargo build --release
   ```

3. **Run the application**
   ```bash
   cargo run --release
   ```

The compiled binary will be located at `target/release/imagetools`.

### Development Build

For development with faster compilation:

```bash
cargo run
```

## Quick Start

### Basic Usage

1. **Start the application**
   ```bash
   ./target/release/imagetools
   ```

2. **Navigate the file browser**
   - Use arrow keys to navigate through directories
   - Press `Enter` to select an image
   - Press `q` to quit

3. **Crop an image**
   - Select your desired aspect ratio (1:1, 3:4, 16:9, etc.)
   - Adjust gravity (center, top, bottom, left, right)
   - Preview the crop in real-time
   - Press `c` to crop and save

4. **Batch processing**
   - Queue multiple images for processing
   - Configure output format and location
   - Execute batch operation

### Keyboard Shortcuts

| Key | Action |
|-----|--------|
| `↑/↓` | Navigate files and menus |
| `←/→` | Change aspect ratio or adjust position |
| `Enter` | Select file or confirm action |
| `1-9` | Quick preset selection (1:1, 3:4, 16:9, etc.) |
| `c` | Crop current image |
| `p` | Preview crop |
| `q` | Quit application or cancel |
| `?` | Show help menu |

For detailed keybindings, see [KEYBINDINGS.md](docs/KEYBINDINGS.md).

## Architecture

The project is organized into modular components:

```
src/
├── main.rs              # Application entry point
├── app/                 # Application state and lifecycle
│   ├── mod.rs
│   ├── event.rs         # Event handling and input
│   └── state.rs         # State management
├── ui/                  # Terminal UI rendering
│   ├── mod.rs
│   ├── widgets/
│   │   ├── file_browser.rs
│   │   ├── preview.rs
│   │   └── crop_editor.rs
│   └── theme.rs         # Colors and styling
├── image/               # Image processing
│   ├── mod.rs
│   ├── crop.rs          # Cropping logic
│   ├── batch.rs         # Batch operations
│   └── formats.rs       # Format support
├── models/              # Data structures
│   ├── mod.rs
│   ├── image.rs         # Image metadata
│   ├── crop_preset.rs   # Aspect ratios
│   └── operation.rs     # Operation queue
└── utils/               # Utilities
    ├── mod.rs
    ├── logger.rs        # Logging
    └── validators.rs    # Input validation
```

For a detailed architecture breakdown, see [ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Development

### Running Tests

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture --test-threads=1

# Run specific test
cargo test crop_to_aspect_ratio -- --exact
```

### Code Quality

```bash
# Format code
cargo fmt

# Check formatting
cargo fmt -- --check

# Run linter
cargo clippy -- -D warnings

# Check for security vulnerabilities
cargo audit
```

### Building for Release

```bash
# Build optimized binary
cargo build --release

# Binary location: target/release/imagetools
```

### Debugging

```bash
# Run with debug logging
RUST_LOG=debug cargo run

# Run with trace logging
RUST_LOG=trace cargo run

# Specific module logging
RUST_LOG=imagetools::image=debug,imagetools::ui=info cargo run
```

## Configuration

### Supported Image Formats

- **Input**: JPEG, PNG, WebP, GIF, BMP, TIFF
- **Output**: JPEG, PNG, WebP
- **Maximum Size**: 500MB (configurable)

### Environment Variables

```bash
# Enable debug logging
RUST_LOG=debug cargo run

# Enable trace logging
RUST_LOG=trace cargo run

# Disable colored output
NO_COLOR=1 cargo run
```

## Dependencies

Key dependencies used in this project:

- **[ratatui](https://docs.rs/ratatui/)** (0.27+) - Terminal UI framework
- **[image](https://docs.rs/image/)** (0.24+) - Image processing and format support
- **[tokio](https://tokio.rs/)** (1.0+) - Async runtime for batch operations
- **[clap](https://docs.rs/clap/)** (4.4+) - Command-line argument parsing
- **[tracing](https://docs.rs/tracing/)** - Structured logging
- **[anyhow](https://docs.rs/anyhow/)** - Error handling

For the complete dependency list, see `Cargo.toml`.

## Troubleshooting

### "thread 'main' panicked at 'not in a Tokio runtime'"

Ensure async code is properly wrapped in `tokio::main` or `tokio::runtime::Runtime`.

### Image processing fails with large files

- Process images asynchronously with limited concurrency
- Reduce batch size or process in chunks
- Monitor available memory

### TUI doesn't render correctly

- Verify terminal supports 256-color mode: `echo $TERM`
- Ensure terminal size is at least 24x80 characters
- Try setting `TERM=xterm-256color` if needed

### Compilation fails with linking error

Install required system libraries:
- **macOS**: `brew install libpng libjpeg`
- **Linux**: `sudo apt-get install libpng-dev libjpeg-dev`

For more troubleshooting, see [CLAUDE.md](CLAUDE.md#common-issues--solutions).

## Documentation

- **[ARCHITECTURE.md](docs/ARCHITECTURE.md)** - Detailed architecture and design patterns
- **[KEYBINDINGS.md](docs/KEYBINDINGS.md)** - Complete keyboard shortcuts reference
- **[USAGE.md](docs/USAGE.md)** - User guide and workflow examples
- **[CONTRIBUTING.md](docs/CONTRIBUTING.md)** - Contribution guidelines
- **[CLAUDE.md](CLAUDE.md)** - Project context and development guidelines

## Roadmap

### Phase 1: Core Crop Functionality ✓
- Aspect ratio presets
- Crop algorithm with aspect ratio support
- Format detection and support

### Phase 2: UI & Interaction
- File browser navigation
- Image preview in TUI
- Interactive crop editor with aspect ratio selection
- Keyboard input handling

### Phase 3: Batch Processing
- Batch operation queue
- Progress indicators
- Concurrent processing with tokio
- Output format selection

### Phase 4: Polish
- Enhanced error handling and user feedback
- Progress indicators for long operations
- Undo/redo functionality (optional)
- Configuration persistence

## Contributing

We welcome contributions! Please follow these steps:

1. Fork the repository
2. Create a feature branch: `git checkout -b feat/your-feature`
3. Make your changes
4. Run tests and quality checks:
   ```bash
   cargo fmt
   cargo clippy -- -D warnings
   cargo test
   ```
5. Commit with clear messages following [Conventional Commits](https://www.conventionalcommits.org/)
6. Push to your fork
7. Submit a pull request

For detailed guidelines, see [CONTRIBUTING.md](docs/CONTRIBUTING.md).

### Code Style

- Follow Rust naming conventions (enforced by clippy)
- Variables and functions: `snake_case`
- Structs and enums: `PascalCase`
- Constants: `UPPER_SNAKE_CASE`
- Use doc comments (`///`) for public APIs
- Maximum line length: 100 characters (guideline)

## Performance

- Image processing is optimized for release builds
- Batch operations use concurrent processing with tokio
- TUI rendering targets ~20 FPS for smooth interaction
- Memory usage scales with image size and batch concurrency

## License

This project is licensed under the [MIT License](LICENSE) - see the LICENSE file for details.

## Support & Contact

- **Issues**: Report bugs and request features via [GitHub Issues](https://github.com/yourusername/imagetools/issues)
- **Discussions**: Ask questions and share ideas in [GitHub Discussions](https://github.com/yourusername/imagetools/discussions)

## Resources

- [Rust Book](https://doc.rust-lang.org/book/) - Language fundamentals
- [ratatui Docs](https://docs.rs/ratatui/) - TUI framework documentation
- [image-rs Docs](https://docs.rs/image/) - Image processing library
- [Tokio Guide](https://tokio.rs/tokio/tutorial) - Async runtime guide

## Acknowledgments

Built with Rust and powered by amazing open-source libraries including ratatui, image-rs, and tokio.

---

**Status**: In Development
**Last Updated**: October 2025

For detailed project context and development guidelines, see [CLAUDE.md](CLAUDE.md).
