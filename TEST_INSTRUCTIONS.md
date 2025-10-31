# Testing Imagetools with Example Images

## Image Detected ✓

Your `example-images` folder contains:
- **stop-winging.png** (1920x1080, 1.4MB)
  - Dimensions: 1920 × 1080 pixels
  - Format: PNG (RGB, 8-bit)
  - Size: 1,442,279 bytes

## How to Test the App

### Step 1: Run the App with Example Images

Open your terminal and run:

```bash
cd C:\Users\JianyangLenovo\Documents\Project\imagetools
cargo run -- example-images
```

Or with the release binary:

```bash
.\target\release\imagetools.exe example-images
```

### Step 2: What to Expect

When you run the app, you should see:

1. **File Browser Screen** - Shows:
   - Title: "imagetools - Batch Photo Cropper"
   - Selected file: `stop-winging.png`
   - Image is highlighted (cyan background)
   - Footer: Shows navigation controls (↑↓ navigate, Enter select, Esc quit)

2. **Press Enter** to select the image

3. **Crop Editor Screen** - Shows:
   - Title: "Crop Editor - stop-winging.png"
   - Preview area with current aspect ratio and gravity
   - Available controls:
     - `←→` or `h/l` - Change aspect ratio (Square, 3:4, 16:9, etc.)
     - `g` - Cycle gravity (Center, TopLeft, TopRight, BottomLeft, BottomRight)
     - `Enter` - Start cropping
     - `Esc` - Return to file browser

4. **Processing Screen** (after pressing Enter):
   - Progress bar showing crop progress
   - Elapsed time and estimated remaining time
   - Current file being processed
   - Status indicator (Running → Completed)

5. **Output** - Cropped image saved to:
   - Default: `output/stop-winging.png`
   - Or specify: `cargo run -- example-images -o "C:\output\cropped"`

## Testing Checklist

- [ ] App starts and loads example-images folder
- [ ] Image file appears in file browser
- [ ] Can navigate (↑↓ keys work)
- [ ] Can select image (Enter key works)
- [ ] Crop editor opens with preview
- [ ] Can change aspect ratio (←→ keys)
- [ ] Can change gravity (g key)
- [ ] Can start processing (Enter key)
- [ ] Progress bar appears and updates
- [ ] Cropped image saved to output folder
- [ ] Can exit cleanly (Esc/Ctrl+C)

## Common Test Scenarios

### Scenario 1: Default Behavior
```bash
cargo run -- example-images
# Opens example-images folder
# Saves to ./output/
```

### Scenario 2: Custom Output Directory
```bash
cargo run -- example-images --output C:\Users\YourName\Desktop\Cropped
# Opens example-images folder
# Saves cropped images to Desktop\Cropped
```

### Scenario 3: Relative Paths
```bash
cargo run -- example-images -o ./cropped-output
```

## Image Cropping Test

The `stop-winging.png` image (1920×1080) is great for testing different aspect ratios:

| Aspect Ratio | Result Size | Notes |
|--------------|-------------|-------|
| 1:1 (Square) | 1080×1080 | Crops to maximum square |
| 16:9 (Original) | 1920×1080 | No change needed |
| 3:4 (Portrait) | 810×1080 | Crops width |
| 4:3 | 1440×1080 | Crops width slightly |
| 4:5 | 864×1080 | Portrait mode test |
| 9:16 | 607×1080 | Very tall portrait |

Try different aspect ratios and gravity positions to verify the cropping works correctly!

## Expected Output

After processing, check the output folder:

```
output/
└── stop-winging.png
    ├── Original: 1920×1080
    ├── Cropped: Varies by aspect ratio
    └── File size: Smaller than original
```

## Troubleshooting

**Issue**: App doesn't find the image
- **Fix**: Make sure you're in the project root directory when running the command

**Issue**: Image appears but file browser is empty
- **Fix**: The app should show the image. If not, check file permissions

**Issue**: App crashes on crop
- **Fix**: This shouldn't happen - all errors are handled gracefully

**Issue**: Output folder not created
- **Fix**: The app creates it automatically. Check `./output/` directory

## Keyboard Controls Quick Reference

| Key | Action |
|-----|--------|
| `↑` / `k` | Navigate up |
| `↓` / `j` | Navigate down |
| `←` / `h` | Previous aspect ratio |
| `→` / `l` | Next aspect ratio |
| `g` | Cycle gravity |
| `Enter` / `Space` | Select/Confirm |
| `Esc` | Back/Cancel |
| `Ctrl+C` | Force quit |

## Next Steps

1. Run the app with the example image
2. Test different aspect ratios
3. Verify output is created correctly
4. Check file quality and dimensions
5. Try with other images if available

---

**Test Date**: 2025-10-31
**Image**: stop-winging.png (1920×1080)
**App Version**: 1.0
**Status**: Ready for testing ✅
