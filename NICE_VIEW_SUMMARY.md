# nice!view Display Support for RMK

## Summary

Successfully added support for the nice!view e-ink display to the RMK keyboard firmware framework, enabling battery percentage display and other status information on nice!nano v2 boards.

## What Was Implemented

### 1. Core Display Module (`rmk/src/display/`)
- **Display Trait System**: Created abstract `Display` trait for any display type
- **Display Manager**: Built a manager that handles display updates and configuration
- **Display Content**: Defined structures for battery status, connection status, and layer information
- **Configuration**: Added `DisplayConfig` for customizable display behavior

### 2. nice!view Driver (`rmk/src/display/nice_view.rs`)
- **SPI Communication**: Implemented Sharp Memory Display protocol over SPI
- **Display Rendering**: Created functions for rendering:
  - Battery icon with percentage
  - Charging indicator (lightning bolt)
  - Connection status (USB/BLE/Both)
  - Layer indicator
  - Custom text support
  - Static monochrome images and logos
  - Predefined icons and animations
- **Hardware Control**: Managed CS, DC, RST, and BUSY pins for display control
- **Buffer Management**: Implemented 1360-byte frame buffer (160x68 pixels)
- **Image Rendering**: Support for displaying static monochrome bitmaps at any position

### 3. Integration Features
- **Cargo Feature Flag**: Added `nice_view` feature to conditionally compile display support
- **Battery Monitoring Integration**: Connected existing ADC battery monitoring to display updates
- **Event Processing**: Created `BatteryDisplayUpdater` processor that updates display on battery/charging events
- **Async Support**: Full async/await implementation for non-blocking display updates
- **Image Library**: Predefined icons including battery, Bluetooth, USB, warning, and custom logos

### 4. Example Implementation (`examples/use_rust/nrf52840_ble_nice_view/`)
Complete working example demonstrating:
- nice!nano v2 board setup with BLE
- nice!view display initialization and configuration
- Battery monitoring via ADC (P0.05)
- Charging detection (P1.09)
- Display task running concurrently with keyboard matrix scanning
- Real-time battery percentage updates
- Splash screens with custom logos
- Dynamic battery bar visualization
- Icon-based status indicators

## Technical Specifications

### Display Hardware
- **Display Type**: Sharp Memory Display (LS011B7DH03)
- **Resolution**: 160x68 pixels monochrome
- **Interface**: SPI @ 2MHz
- **Power**: Ultra-low power e-ink technology

### Pin Configuration (nice!nano v2)
- **SPI Clock (SCK)**: P0.17
- **SPI Data (MOSI)**: P0.20
- **Chip Select (CS)**: P0.08
- **Data/Command (DC)**: P1.08
- **Reset (RST)**: P0.26
- **Busy (BUSY)**: P0.07

### Dependencies
- `embedded-graphics-core`: Core graphics traits
- `embassy-time`: Async timing
- `embedded-hal-async`: Async SPI traits
- `heapless`: No-std string formatting

## Usage

### Enabling the Feature
```toml
[dependencies]
rmk = { version = "0.7.8", features = ["nice_view", "nrf52840_ble"] }
```

### Basic Setup
```rust
use rmk::display::nice_view::NiceView;
use rmk::display::{DisplayConfig, DisplayManager};

// Initialize SPI and control pins
let spi = Spim::new(p.SPI3, Irqs, sck, mosi, miso, config);
let cs = Output::new(p.P0_08, Level::High, OutputDrive::Standard);
let dc = Output::new(p.P1_08, Level::Low, OutputDrive::Standard);
let rst = Output::new(p.P0_26, Level::High, OutputDrive::Standard);
let busy = Input::new(p.P0_07, Pull::Up);

// Create display driver and manager
let nice_view = NiceView::new(spi, cs, dc, rst, busy);
let config = DisplayConfig::default();
let mut display_manager = DisplayManager::new(nice_view, config);

// Initialize and update
display_manager.init().await?;
display_manager.update_battery(75, false).await?;

// Display a static image
use rmk::display::icons::RMK_LOGO;
display_manager.show_image(&RMK_LOGO).await?;

// Create custom image
const ICON_DATA: [u8; 32] = [/* pixel data */];
static MY_ICON: MonochromeImage = MonochromeImage::new(16, 16, &ICON_DATA);
display_manager.show_image(&MY_ICON).await?;
```

## Benefits

1. **Power Efficiency**: E-ink display only consumes power during updates
2. **Always Visible**: Display remains visible without power
3. **Real-time Feedback**: Users can see battery status at a glance
4. **Customizable**: Display content and update intervals are configurable
5. **Non-blocking**: Async implementation doesn't impact keyboard responsiveness
6. **Rich Visuals**: Support for custom logos, icons, and image-based UI elements
7. **Memory Efficient**: Images stored in flash memory, not RAM

## Image Support Features

### Predefined Icons
- Battery status indicators (full, charging, level bars)
- Connection icons (Bluetooth, USB)
- Status icons (warning, check, lock)
- Keyboard and brand logos

### Custom Images
- Support for any monochrome bitmap up to 160x68 pixels
- Positioned rendering at any coordinate
- MSB-first pixel packing for efficient storage
- Compile-time image data in flash memory

### Image Creation
```rust
// Define static image
const DATA: [u8; size] = [/* pixel data */];
static IMAGE: MonochromeImage = MonochromeImage::new(width, height, &DATA);

// Position image
static POSITIONED: MonochromeImage = MonochromeImage::new_at(x, y, width, height, &DATA);
```

## Future Enhancements

Potential improvements for future versions:
- Advanced font rendering with multiple sizes
- Sprite animation system
- WPM (words per minute) display
- Macro recording indicators
- Split keyboard sync status
- Custom user layouts and widgets
- Display rotation support  
- Partial refresh optimization
- Image compression for larger graphics
- Runtime image generation
- Grayscale support (if hardware permits)