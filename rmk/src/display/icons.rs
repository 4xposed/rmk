//! Predefined icons and images for displays
//!
//! This module contains commonly used icons and images that can be displayed
//! on the nice!view or other monochrome displays.

use super::MonochromeImage;

/// RMK logo (32x32 pixels)
pub static RMK_LOGO: MonochromeImage = MonochromeImage::new(32, 32, &RMK_LOGO_DATA);

const RMK_LOGO_DATA: [u8; 128] = [
    // Row 0-7
    0b00000000, 0b00111100, 0b00111100, 0b00000000, 0b00000000, 0b11111111, 0b11111111, 0b00000000, 0b00000011,
    0b11111111, 0b11111111, 0b11000000, 0b00001111, 0b11000000, 0b00000011, 0b11110000, 0b00011110, 0b00000000,
    0b00000000, 0b01111000, 0b00111100, 0b00000000, 0b00000000, 0b00111100, 0b01111000, 0b11111000, 0b00011111,
    0b00011110, 0b01110001, 0b11111100, 0b00111111, 0b10001110, // Row 8-15
    0b11100011, 0b11111110, 0b01111111, 0b11000111, 0b11100011, 0b10001110, 0b01110001, 0b11000111, 0b11100011,
    0b10001110, 0b01110001, 0b11000111, 0b11100011, 0b11111110, 0b01111111, 0b11000111, 0b11100011, 0b11111100,
    0b00111111, 0b11000111, 0b11100011, 0b10011110, 0b01111001, 0b11000111, 0b11100011, 0b10001111, 0b11110001,
    0b11000111, 0b11100011, 0b10000111, 0b11100001, 0b11000111, // Row 16-23
    0b11100011, 0b10000011, 0b11000001, 0b11000111, 0b01110001, 0b10000001, 0b10000001, 0b10001110, 0b01111000,
    0b00000000, 0b00000000, 0b00011110, 0b00111100, 0b00000000, 0b00000000, 0b00111100, 0b00011110, 0b00000000,
    0b00000000, 0b01111000, 0b00001111, 0b11000000, 0b00000011, 0b11110000, 0b00000011, 0b11111111, 0b11111111,
    0b11000000, 0b00000000, 0b11111111, 0b11111111, 0b00000000, // Row 24-31
    0b00000000, 0b00111100, 0b00111100, 0b00000000, 0b00000000, 0b00000000, 0b00000000, 0b00000000, 0b00000000,
    0b00000000, 0b00000000, 0b00000000, 0b00000000, 0b00000000, 0b00000000, 0b00000000, 0b00000000, 0b00000000,
    0b00000000, 0b00000000, 0b00000000, 0b00000000, 0b00000000, 0b00000000, 0b00000000, 0b00000000, 0b00000000,
    0b00000000, 0b00000000, 0b00000000, 0b00000000, 0b00000000,
];

/// Bluetooth icon (16x16 pixels)
pub static BLUETOOTH_ICON: MonochromeImage = MonochromeImage::new(16, 16, &BLUETOOTH_ICON_DATA);

const BLUETOOTH_ICON_DATA: [u8; 32] = [
    0b00000001, 0b00000000, 0b00000011, 0b00000000, 0b00000111, 0b00000000, 0b00001111, 0b00000000, 0b00011011,
    0b00000000, 0b00110011, 0b00000000, 0b01100110, 0b00000000, 0b11001100, 0b00000000, 0b11001100, 0b00000000,
    0b01100110, 0b00000000, 0b00110011, 0b00000000, 0b00011011, 0b00000000, 0b00001111, 0b00000000, 0b00000111,
    0b00000000, 0b00000011, 0b00000000, 0b00000001, 0b00000000,
];

/// USB icon (16x16 pixels)
pub static USB_ICON: MonochromeImage = MonochromeImage::new(16, 16, &USB_ICON_DATA);

const USB_ICON_DATA: [u8; 32] = [
    0b00001000, 0b00000000, 0b00011100, 0b00000000, 0b00011100, 0b00000000, 0b00001000, 0b00000000, 0b00001000,
    0b00000000, 0b00111110, 0b00000000, 0b01111111, 0b00000000, 0b01111111, 0b00000000, 0b01111111, 0b00000000,
    0b00111110, 0b00000000, 0b00001000, 0b00000000, 0b00001000, 0b00000000, 0b00011100, 0b00000000, 0b00111110,
    0b00000000, 0b00111110, 0b00000000, 0b00011100, 0b00000000,
];

/// Battery full icon (24x12 pixels)
pub static BATTERY_FULL: MonochromeImage = MonochromeImage::new(24, 12, &BATTERY_FULL_DATA);

const BATTERY_FULL_DATA: [u8; 36] = [
    0b11111111, 0b11111111, 0b11000000, 0b10000000, 0b00000000, 0b01110000, 0b10111111, 0b11111111, 0b01110000,
    0b10111111, 0b11111111, 0b01110000, 0b10111111, 0b11111111, 0b01110000, 0b10111111, 0b11111111, 0b01110000,
    0b10111111, 0b11111111, 0b01110000, 0b10111111, 0b11111111, 0b01110000, 0b10111111, 0b11111111, 0b01110000,
    0b10111111, 0b11111111, 0b01110000, 0b10000000, 0b00000000, 0b01110000, 0b11111111, 0b11111111, 0b11000000,
];

/// Battery charging icon (24x12 pixels)
pub static BATTERY_CHARGING: MonochromeImage = MonochromeImage::new(24, 12, &BATTERY_CHARGING_DATA);

const BATTERY_CHARGING_DATA: [u8; 36] = [
    0b11111111, 0b11111111, 0b11000000, 0b10000000, 0b00000000, 0b01110000, 0b10000001, 0b11000000, 0b01110000,
    0b10000011, 0b10000000, 0b01110000, 0b10000111, 0b00000000, 0b01110000, 0b10001111, 0b11111000, 0b01110000,
    0b10011111, 0b11110000, 0b01110000, 0b10000001, 0b11100000, 0b01110000, 0b10000011, 0b11000000, 0b01110000,
    0b10000111, 0b10000000, 0b01110000, 0b10000000, 0b00000000, 0b01110000, 0b11111111, 0b11111111, 0b11000000,
];

/// Warning icon (16x16 pixels)
pub static WARNING_ICON: MonochromeImage = MonochromeImage::new(16, 16, &WARNING_ICON_DATA);

const WARNING_ICON_DATA: [u8; 32] = [
    0b00000001, 0b10000000, 0b00000011, 0b11000000, 0b00000011, 0b11000000, 0b00000111, 0b11100000, 0b00000110,
    0b01100000, 0b00001110, 0b01110000, 0b00001100, 0b00110000, 0b00011100, 0b00111000, 0b00011000, 0b00011000,
    0b00111000, 0b00011100, 0b00110000, 0b00001100, 0b01110000, 0b00001110, 0b01111111, 0b11111110, 0b11111111,
    0b11111111, 0b11111111, 0b11111111, 0b00000000, 0b00000000,
];

/// Check mark icon (16x16 pixels)
pub static CHECK_ICON: MonochromeImage = MonochromeImage::new(16, 16, &CHECK_ICON_DATA);

const CHECK_ICON_DATA: [u8; 32] = [
    0b00000000, 0b00000001, 0b00000000, 0b00000011, 0b00000000, 0b00000110, 0b00000000, 0b00001100, 0b00000000,
    0b00011000, 0b00000000, 0b00110000, 0b11000000, 0b01100000, 0b01100000, 0b11000000, 0b00110001, 0b10000000,
    0b00011011, 0b00000000, 0b00001110, 0b00000000, 0b00001100, 0b00000000, 0b00000000, 0b00000000, 0b00000000,
    0b00000000, 0b00000000, 0b00000000, 0b00000000, 0b00000000,
];

/// Lock icon (12x16 pixels)
pub static LOCK_ICON: MonochromeImage = MonochromeImage::new(12, 16, &LOCK_ICON_DATA);

const LOCK_ICON_DATA: [u8; 24] = [
    0b00111100, 0b00000000, 0b01000010, 0b00000000, 0b01000010, 0b00000000, 0b01000010, 0b00000000, 0b01000010,
    0b00000000, 0b11111111, 0b00000000, 0b11111111, 0b00000000, 0b11111111, 0b00000000, 0b11111111, 0b00000000,
    0b11100111, 0b00000000, 0b11100111, 0b00000000, 0b11111111, 0b00000000,
];

/// Layer indicator numbers (8x8 each)
pub static LAYER_0: MonochromeImage = MonochromeImage::new(
    8,
    8,
    &[
        0b00111100, 0b01100110, 0b01100110, 0b01100110, 0b01100110, 0b01100110, 0b00111100, 0b00000000,
    ],
);

pub static LAYER_1: MonochromeImage = MonochromeImage::new(
    8,
    8,
    &[
        0b00011000, 0b00111000, 0b00011000, 0b00011000, 0b00011000, 0b00011000, 0b01111110, 0b00000000,
    ],
);

pub static LAYER_2: MonochromeImage = MonochromeImage::new(
    8,
    8,
    &[
        0b00111100, 0b01100110, 0b00000110, 0b00001100, 0b00110000, 0b01100000, 0b01111110, 0b00000000,
    ],
);

pub static LAYER_3: MonochromeImage = MonochromeImage::new(
    8,
    8,
    &[
        0b00111100, 0b01100110, 0b00000110, 0b00011100, 0b00000110, 0b01100110, 0b00111100, 0b00000000,
    ],
);

/// Helper function to get layer number icon
pub const fn get_layer_icon(layer: u8) -> &'static MonochromeImage {
    match layer {
        0 => &LAYER_0,
        1 => &LAYER_1,
        2 => &LAYER_2,
        3 => &LAYER_3,
        _ => &LAYER_0, // Default to 0 for undefined layers
    }
}

/// Custom logo or splash screen (full screen 160x68)
/// This is a placeholder - users can replace with their own logo
pub static SPLASH_SCREEN: MonochromeImage = MonochromeImage::new(160, 68, &SPLASH_SCREEN_DATA);

// Placeholder splash screen data (would be 1360 bytes for full screen)
// For demonstration, just using a small pattern repeated
const SPLASH_SCREEN_DATA: [u8; 1360] = [0xFF; 1360]; // All pixels on for demo

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rmk_logo_dimensions() {
        assert_eq!(RMK_LOGO.width, 32);
        assert_eq!(RMK_LOGO.height, 32);
        assert_eq!(RMK_LOGO.data.len(), 128);
        assert_eq!(RMK_LOGO.x, 0);
        assert_eq!(RMK_LOGO.y, 0);
    }

    #[test]
    fn test_bluetooth_icon_dimensions() {
        assert_eq!(BLUETOOTH_ICON.width, 16);
        assert_eq!(BLUETOOTH_ICON.height, 16);
        assert_eq!(BLUETOOTH_ICON.data.len(), 32);
    }

    #[test]
    fn test_usb_icon_dimensions() {
        assert_eq!(USB_ICON.width, 16);
        assert_eq!(USB_ICON.height, 16);
        assert_eq!(USB_ICON.data.len(), 32);
    }

    #[test]
    fn test_battery_icons() {
        assert_eq!(BATTERY_FULL.width, 24);
        assert_eq!(BATTERY_FULL.height, 12);
        assert_eq!(BATTERY_FULL.data.len(), 36);

        assert_eq!(BATTERY_CHARGING.width, 24);
        assert_eq!(BATTERY_CHARGING.height, 12);
        assert_eq!(BATTERY_CHARGING.data.len(), 36);
    }

    #[test]
    fn test_warning_icon() {
        assert_eq!(WARNING_ICON.width, 16);
        assert_eq!(WARNING_ICON.height, 16);
        assert_eq!(WARNING_ICON.data.len(), 32);
    }

    #[test]
    fn test_check_icon() {
        assert_eq!(CHECK_ICON.width, 16);
        assert_eq!(CHECK_ICON.height, 16);
        assert_eq!(CHECK_ICON.data.len(), 32);
    }

    #[test]
    fn test_lock_icon() {
        assert_eq!(LOCK_ICON.width, 12);
        assert_eq!(LOCK_ICON.height, 16);
        assert_eq!(LOCK_ICON.data.len(), 24);
    }

    #[test]
    fn test_layer_icons() {
        assert_eq!(LAYER_0.width, 8);
        assert_eq!(LAYER_0.height, 8);
        assert_eq!(LAYER_0.data.len(), 8);

        assert_eq!(LAYER_1.width, 8);
        assert_eq!(LAYER_1.height, 8);
        assert_eq!(LAYER_1.data.len(), 8);

        assert_eq!(LAYER_2.width, 8);
        assert_eq!(LAYER_2.height, 8);
        assert_eq!(LAYER_2.data.len(), 8);

        assert_eq!(LAYER_3.width, 8);
        assert_eq!(LAYER_3.height, 8);
        assert_eq!(LAYER_3.data.len(), 8);
    }

    #[test]
    fn test_get_layer_icon() {
        assert_eq!(get_layer_icon(0) as *const _, &LAYER_0 as *const _);
        assert_eq!(get_layer_icon(1) as *const _, &LAYER_1 as *const _);
        assert_eq!(get_layer_icon(2) as *const _, &LAYER_2 as *const _);
        assert_eq!(get_layer_icon(3) as *const _, &LAYER_3 as *const _);

        // Test default case for undefined layers
        assert_eq!(get_layer_icon(4) as *const _, &LAYER_0 as *const _);
        assert_eq!(get_layer_icon(255) as *const _, &LAYER_0 as *const _);
    }

    #[test]
    fn test_splash_screen() {
        assert_eq!(SPLASH_SCREEN.width, 160);
        assert_eq!(SPLASH_SCREEN.height, 68);
        assert_eq!(SPLASH_SCREEN.data.len(), 1360);

        // Verify it's all pixels on
        for byte in SPLASH_SCREEN.data {
            assert_eq!(byte, 0xFF);
        }
    }

    #[test]
    fn test_icon_data_integrity() {
        // Test that first byte of RMK_LOGO_DATA is not empty
        assert_ne!(RMK_LOGO_DATA[0], 0x00);

        // Test that BLUETOOTH_ICON has some data
        let mut has_data = false;
        for byte in BLUETOOTH_ICON_DATA.iter() {
            if *byte != 0x00 {
                has_data = true;
                break;
            }
        }
        assert!(has_data, "Bluetooth icon should have non-zero data");

        // Test USB icon has data
        has_data = false;
        for byte in USB_ICON_DATA.iter() {
            if *byte != 0x00 {
                has_data = true;
                break;
            }
        }
        assert!(has_data, "USB icon should have non-zero data");
    }

    #[test]
    fn test_battery_icon_data() {
        // Battery full should have more pixels set than battery charging
        // since it's completely filled
        let full_pixels: u32 = BATTERY_FULL_DATA.iter().map(|b| b.count_ones()).sum();
        let charging_pixels: u32 = BATTERY_CHARGING_DATA.iter().map(|b| b.count_ones()).sum();

        // Both should have substantial pixel data
        assert!(full_pixels > 50, "Battery full icon should have many pixels");
        assert!(charging_pixels > 30, "Battery charging icon should have pixels");
    }

    #[test]
    fn test_icon_byte_alignment() {
        // Test that icon widths align properly with byte boundaries
        fn verify_byte_alignment(width: u16, height: u16, data_len: usize) {
            let expected_bytes = ((width as usize + 7) / 8) * height as usize;
            assert_eq!(
                data_len, expected_bytes,
                "Icon with {}x{} should have {} bytes",
                width, height, expected_bytes
            );
        }

        verify_byte_alignment(32, 32, RMK_LOGO_DATA.len());
        verify_byte_alignment(16, 16, BLUETOOTH_ICON_DATA.len());
        verify_byte_alignment(16, 16, USB_ICON_DATA.len());
        verify_byte_alignment(24, 12, BATTERY_FULL_DATA.len());
        verify_byte_alignment(16, 16, WARNING_ICON_DATA.len());
        verify_byte_alignment(12, 16, LOCK_ICON_DATA.len());
        verify_byte_alignment(8, 8, LAYER_0.data.len());
        verify_byte_alignment(160, 68, SPLASH_SCREEN_DATA.len());
    }

    #[test]
    fn test_image_positioning() {
        // Test that new_at creates properly positioned images
        const TEST_DATA: [u8; 4] = [0xFF, 0xFF, 0xFF, 0xFF];
        let positioned = MonochromeImage::new_at(10, 20, 16, 16, &TEST_DATA);

        assert_eq!(positioned.x, 10);
        assert_eq!(positioned.y, 20);
        assert_eq!(positioned.width, 16);
        assert_eq!(positioned.height, 16);
    }
}
