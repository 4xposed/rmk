# nRF52840 BLE Keyboard with nice!view Display

This example demonstrates how to use RMK with a nice!nano v2 board and a nice!view e-ink display to show battery percentage and other keyboard status information.

## Features

- **BLE connectivity** with nRF52840
- **nice!view e-ink display** support showing:
  - Battery percentage with charging indicator
  - Connection status (USB/BLE)
  - Current layer
  - Static images and custom logos
  - Animated icons and splash screens
- **Battery monitoring** via ADC
- **Rotary encoder** support
- **VIAL** configuration support

## Hardware Requirements

- nice!nano v2 (or compatible nRF52840 board)
- nice!view display (Sharp Memory Display)
- Battery for wireless operation
- Keyboard matrix and switches

## Pin Configuration

### Display (nice!view) Pins
- **SCK**: P0.17
- **MOSI**: P0.20
- **CS**: P0.08
- **DC**: P1.08
- **RST**: P0.26
- **BUSY**: P0.07

### Matrix Pins
- **Input pins**: P0.30, P0.31, P0.29, P0.27, P1.13
- **Output pins**: P0.28, P0.03, P1.10, P0.02, P0.06, P1.11, P0.13, P0.24, P0.09, P0.10, P1.00, P1.02, P1.03, P1.05

### Other Pins
- **Battery ADC**: P0.05
- **Charging indicator**: P1.09
- **Rotary encoder A**: P1.06
- **Rotary encoder B**: P1.04

## Building and Flashing

1. Install Rust and the required targets:
```bash
rustup target add thumbv7em-none-eabihf
```

2. Install probe-rs for flashing:
```bash
cargo install probe-rs-tools
```

3. Build the firmware:
```bash
cargo build --release
```

4. Flash to the board:
```bash
cargo run --release
```

## Display Features

The nice!view display will show:

1. **Battery Icon and Percentage**: Located in the top-right corner
   - Shows current battery level as a percentage
   - Displays a lightning bolt icon when charging

2. **Connection Status**: Located in the top-left corner
   - "∅" when disconnected
   - "USB" when connected via USB
   - "BT" when connected via Bluetooth
   - "USB+BT" when connected via both

3. **Layer Indicator**: Shows the currently active keyboard layer

The display updates automatically when:
- Battery level changes (checked every 12 seconds)
- Charging state changes
- Connection status changes
- Layer switches

## Power Consumption

The nice!view e-ink display is extremely power efficient:
- Only consumes power during screen updates
- No power consumption when displaying static content
- Ideal for battery-powered wireless keyboards
- Support for custom monochrome images and icons

## Customization

### Display Update Interval
You can adjust the display update interval in the `DisplayConfig`:
```rust
let display_config = DisplayConfig {
    update_interval: embassy_time::Duration::from_secs(10),
    // ...
};
```

### Display Content
Enable/disable specific display elements:
```rust
let display_config = DisplayConfig {
    show_battery: true,
    show_connection_status: true,
    show_layer: true,
    // ...
};
```

### Displaying Static Images

You can display custom monochrome images on the nice!view:

```rust
use rmk::display::MonochromeImage;
use rmk::mono_image;

// Define a static image (16x16 pixels)
const MY_ICON_DATA: [u8; 32] = [
    0b11111111, 0b11111111, // First row of pixels
    // ... more pixel data
];

static MY_ICON: MonochromeImage = MonochromeImage::new(16, 16, &MY_ICON_DATA);

// Display the image
display_manager.show_image(&MY_ICON).await?;
```

### Using Predefined Icons

RMK includes several predefined icons:

```rust
use rmk::display::icons::{
    RMK_LOGO, BLUETOOTH_ICON, USB_ICON, 
    BATTERY_FULL, BATTERY_CHARGING, WARNING_ICON,
    CHECK_ICON, LOCK_ICON
};

// Show Bluetooth icon when connected
display_manager.show_image(&BLUETOOTH_ICON).await?;

// Show charging animation
display_manager.show_image(&BATTERY_CHARGING).await?;
```

### Creating Custom Images

To create custom monochrome images:

1. Each pixel is 1 bit (0 = white, 1 = black)
2. Pixels are packed into bytes, MSB first
3. Each row is padded to byte boundaries

Example for a simple 8x8 smiley face:
```rust
const SMILEY_DATA: [u8; 8] = [
    0b00111100, // ..####..
    0b01000010, // .#....#.
    0b10100101, // #.#..#.#
    0b10000001, // #......#
    0b10100101, // #.#..#.#
    0b10011001, // #..##..#
    0b01000010, // .#....#.
    0b00111100, // ..####..
];

static SMILEY: MonochromeImage = MonochromeImage::new(8, 8, &SMILEY_DATA);
```

### Image Positioning

Images can be positioned anywhere on the 160x68 display:

```rust
// Create image at specific position
static ICON_AT_POS: MonochromeImage = 
    MonochromeImage::new_at(100, 20, 16, 16, &ICON_DATA);

// Or reposition existing image
let positioned = MY_ICON.at(50, 10);
```

## Troubleshooting

1. **Display not updating**: 
   - Check SPI connections
   - Verify pin assignments match your hardware
   - Ensure the display is properly powered

2. **Battery percentage incorrect**:
   - Calibrate the ADC values in `BatteryProcessor::new(min_mv, max_mv, &keymap)`
   - Default values are 2000mV (empty) and 2806mV (full)

3. **Display shows garbled content**:
   - Check SPI frequency (should be 2MHz for Sharp Memory Display)
   - Verify CS and DC pins are correctly configured

## Image Format Details

### Converting Images to Monochrome Bitmaps

To convert regular images to the format used by nice!view:

1. **Resize** your image to fit within 160x68 pixels
2. **Convert to 1-bit monochrome** (black and white only)
3. **Pack pixels into bytes** where each bit represents one pixel
4. **Use MSB-first ordering** (leftmost pixel is the most significant bit)

### Memory Considerations

- Full screen image: 1360 bytes (160×68÷8)
- 32×32 icon: 128 bytes
- 16×16 icon: 32 bytes

Images are stored in flash memory (const/static), not RAM, so you can include many icons without impacting runtime memory usage.

## License

This example is part of the RMK project and is dual-licensed under Apache 2.0 and MIT licenses.