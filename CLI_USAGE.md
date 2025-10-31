# CLI Usage Guide - Imagetools

## Overview

Your imagetools application now supports command-line arguments for user-friendly folder selection. You can specify which folder to open when launching the app, without needing to navigate using the TUI.

## Quick Start

### Basic Usage (Current Directory)
```bash
# Opens the current working directory
cargo run

# Or with built binary
./target/release/imagetools
./imagetools.exe
```

### Open Specific Folder
```bash
# Open a folder with images
cargo run -- "/path/to/images"
cargo run -- "C:\Users\YourName\Pictures"

# Using the built binary
./imagetools "/path/to/images"
./imagetools.exe "C:\Users\YourName\Pictures"
```

### Specify Output Directory
```bash
# Set a custom output folder for cropped images
cargo run -- "/path/to/images" --output "/path/to/output"

# Short form
cargo run -- "/path/to/images" -o "/path/to/output"
```

### Combine Both
```bash
# Open images from Pictures, save to a specific output folder
cargo run -- "C:\Users\YourName\Pictures" --output "C:\Users\YourName\Pictures\Cropped"
```

## Command-Line Options

```
USAGE:
    imagetools [OPTIONS] [FOLDER]

ARGUMENTS:
    [FOLDER]    Path to the folder containing images to crop

OPTIONS:
    -o, --output <DIR>    Output directory for cropped images (default: ./output)
    -h, --help            Print help message
    --version             Print version information
```

## Examples

### Example 1: Crop photos from Desktop
```bash
cargo run -- "C:\Users\YourName\Desktop"
```

### Example 2: Crop and save to specific output
```bash
cargo run -- "C:\Users\YourName\Pictures\Vacation" --output "C:\Users\YourName\Pictures\Vacation\Cropped"
```

### Example 3: Linux/macOS paths
```bash
cargo run -- ~/Pictures/photos
cargo run -- ~/Pictures/photos -o ~/Pictures/photos_cropped
```

### Example 4: Relative paths
```bash
cargo run -- ./sample_images
cargo run -- ../images -o ./output
```

## Features

✅ **Positional folder argument** - Simply pass the path after the command
✅ **Custom output directory** - Use `-o` or `--output` flag
✅ **Path validation** - Invalid paths fall back to current directory
✅ **Absolute & relative paths** - Works with both path types
✅ **Cross-platform** - Works on Windows, Linux, macOS
✅ **Help text** - Run with `--help` to see all options

## Default Behavior

| Setting | Default |
|---------|---------|
| **Start folder** | Current working directory |
| **Output folder** | `./output` (relative to working directory) |

If the folder path is invalid, the app will:
1. Log a warning message (if logging is enabled)
2. Fall back to the current working directory
3. Continue running normally

## Building a Release Binary

### For Windows
```bash
cargo build --release
# Binary location: target/release/imagetools.exe
```

### For Linux/macOS
```bash
cargo build --release
# Binary location: target/release/imagetools
```

## Using the Release Binary

### Windows
```cmd
cd C:\path\to\imagetools
target\release\imagetools.exe "C:\Users\YourName\Pictures"
target\release\imagetools.exe "C:\Users\YourName\Pictures" -o "C:\Users\YourName\Pictures\Cropped"
```

### Linux/macOS
```bash
cd /path/to/imagetools
./target/release/imagetools ~/Pictures
./target/release/imagetools ~/Pictures -o ~/Pictures/cropped
```

## Logging

To see detailed logging information (path validation, folder loading, etc.):

### Windows
```cmd
set RUST_LOG=debug
cargo run -- "C:\path\to\folder"
```

### Linux/macOS
```bash
RUST_LOG=debug cargo run -- /path/to/folder
```

## Implementation Details

The CLI argument support was added using the `clap` crate with derive macros:

- **src/main.rs**: Added `Args` struct with clap derive, argument parsing
- **src/app/app.rs**: Added `new_with_path()` method to Application
- **src/app/state.rs**: Added `new_with_options()` method to AppState

All changes are backward compatible - the app still works without any arguments!

## Workflow

1. **Open imagetools with a folder**
   ```bash
   cargo run -- "C:\Users\YourName\Pictures"
   ```

2. **File browser opens showing images from that folder**
   - Navigate with arrow keys or hjkl
   - Select image with Enter

3. **Crop editor appears**
   - Configure aspect ratio and gravity
   - Press Enter to process

4. **Processing starts**
   - Watch progress bar fill
   - Images saved to output folder

5. **Done!**
   - Cropped images in output directory

---

**Version**: 1.0
**Date**: 2025-10-31
**Status**: ✅ Complete
