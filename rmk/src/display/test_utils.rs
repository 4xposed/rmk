//! Test utilities and simple synchronous tests for the display module
//!
//! These tests verify basic functionality without requiring async runtime.

#![cfg(test)]

use super::{
    BatteryStatus, ConnectionStatus, DisplayConfig, DisplayContent, DisplayError, DisplayOrientation, MonochromeImage,
};

#[test]
fn test_battery_status_creation() {
    let battery = BatteryStatus {
        percentage: 75,
        is_charging: false,
    };
    assert_eq!(battery.percentage, 75);
    assert!(!battery.is_charging);

    let charging = BatteryStatus {
        percentage: 50,
        is_charging: true,
    };
    assert_eq!(charging.percentage, 50);
    assert!(charging.is_charging);
}

#[test]
fn test_connection_status_equality() {
    assert_eq!(ConnectionStatus::Disconnected, ConnectionStatus::Disconnected);
    assert_eq!(ConnectionStatus::Usb, ConnectionStatus::Usb);
    assert_eq!(ConnectionStatus::Bluetooth, ConnectionStatus::Bluetooth);
    assert_eq!(ConnectionStatus::Both, ConnectionStatus::Both);

    assert_ne!(ConnectionStatus::Usb, ConnectionStatus::Bluetooth);
    assert_ne!(ConnectionStatus::Disconnected, ConnectionStatus::Both);
}

#[test]
fn test_display_orientation_default() {
    let orientation = DisplayOrientation::default();
    assert_eq!(orientation, DisplayOrientation::Normal);
}

#[test]
fn test_display_orientation_variants() {
    let orientations = [
        DisplayOrientation::Normal,
        DisplayOrientation::Rotate90,
        DisplayOrientation::Rotate180,
        DisplayOrientation::Rotate270,
    ];

    for (i, o1) in orientations.iter().enumerate() {
        for (j, o2) in orientations.iter().enumerate() {
            if i == j {
                assert_eq!(o1, o2);
            } else {
                assert_ne!(o1, o2);
            }
        }
    }
}

#[test]
fn test_display_config_default_values() {
    let config = DisplayConfig::default();

    assert_eq!(config.orientation, DisplayOrientation::Normal);
    assert_eq!(config.update_interval.as_secs(), 30);
    assert!(config.show_battery);
    assert!(config.show_connection_status);
    assert!(config.show_layer);
}

#[test]
fn test_display_config_custom_values() {
    use embassy_time::Duration;

    let config = DisplayConfig {
        orientation: DisplayOrientation::Rotate180,
        update_interval: Duration::from_secs(60),
        show_battery: false,
        show_connection_status: true,
        show_layer: false,
    };

    assert_eq!(config.orientation, DisplayOrientation::Rotate180);
    assert_eq!(config.update_interval.as_secs(), 60);
    assert!(!config.show_battery);
    assert!(config.show_connection_status);
    assert!(!config.show_layer);
}

#[test]
fn test_display_content_default() {
    let content = DisplayContent::default();

    assert!(content.battery.is_none());
    assert_eq!(content.connection, ConnectionStatus::Disconnected);
    assert_eq!(content.layer, 0);
    assert!(content.custom_text.is_none());
    assert!(content.image.is_none());
}

#[test]
fn test_display_content_with_values() {
    let mut content = DisplayContent::default();

    content.battery = Some(BatteryStatus {
        percentage: 85,
        is_charging: true,
    });
    content.connection = ConnectionStatus::Both;
    content.layer = 3;
    content.custom_text = Some("Test");

    assert_eq!(content.battery.unwrap().percentage, 85);
    assert!(content.battery.unwrap().is_charging);
    assert_eq!(content.connection, ConnectionStatus::Both);
    assert_eq!(content.layer, 3);
    assert_eq!(content.custom_text, Some("Test"));
}

#[test]
fn test_monochrome_image_creation() {
    const DATA: [u8; 4] = [0xFF, 0xAA, 0x55, 0x00];
    let image = MonochromeImage::new(16, 16, &DATA);

    assert_eq!(image.width, 16);
    assert_eq!(image.height, 16);
    assert_eq!(image.x, 0);
    assert_eq!(image.y, 0);
    assert_eq!(image.data.len(), 4);
    assert_eq!(image.data[0], 0xFF);
    assert_eq!(image.data[1], 0xAA);
    assert_eq!(image.data[2], 0x55);
    assert_eq!(image.data[3], 0x00);
}

#[test]
fn test_monochrome_image_new_at() {
    const DATA: [u8; 8] = [0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08];
    let image = MonochromeImage::new_at(10, 20, 32, 16, &DATA);

    assert_eq!(image.x, 10);
    assert_eq!(image.y, 20);
    assert_eq!(image.width, 32);
    assert_eq!(image.height, 16);
    assert_eq!(image.data.len(), 8);
}

#[test]
fn test_monochrome_image_positioning() {
    const DATA: [u8; 2] = [0xDE, 0xAD];

    let image = MonochromeImage::new(8, 8, &DATA);
    assert_eq!(image.x, 0);
    assert_eq!(image.y, 0);

    let positioned = image.at(25, 35);
    assert_eq!(positioned.x, 25);
    assert_eq!(positioned.y, 35);
    assert_eq!(positioned.width, 8);
    assert_eq!(positioned.height, 8);
    assert_eq!(positioned.data.len(), 2);
}

#[test]
fn test_monochrome_image_const_creation() {
    // Test that images can be created as const/static
    const IMG_DATA: [u8; 16] = [0xFF; 16];
    static TEST_IMAGE: MonochromeImage = MonochromeImage::new(32, 32, &IMG_DATA);

    assert_eq!(TEST_IMAGE.width, 32);
    assert_eq!(TEST_IMAGE.height, 32);
    assert_eq!(TEST_IMAGE.x, 0);
    assert_eq!(TEST_IMAGE.y, 0);
}

#[test]
fn test_display_error_variants() {
    // Just verify that all error variants can be created
    let _e1 = DisplayError::SpiError;
    let _e2 = DisplayError::InvalidConfig;
    let _e3 = DisplayError::NotInitialized;
    let _e4 = DisplayError::BufferOverflow;

    // Test Debug trait is implemented
    let error = DisplayError::NotInitialized;
    let debug_str = format!("{:?}", error);
    assert!(debug_str.contains("NotInitialized"));
}

#[test]
fn test_battery_percentage_bounds() {
    // Test edge cases for battery percentage
    let battery_0 = BatteryStatus {
        percentage: 0,
        is_charging: false,
    };
    assert_eq!(battery_0.percentage, 0);

    let battery_100 = BatteryStatus {
        percentage: 100,
        is_charging: true,
    };
    assert_eq!(battery_100.percentage, 100);

    // Test arbitrary values
    let battery_255 = BatteryStatus {
        percentage: 255,
        is_charging: false,
    };
    assert_eq!(battery_255.percentage, 255);
}

#[test]
fn test_display_content_clone() {
    let original = DisplayContent {
        battery: Some(BatteryStatus {
            percentage: 42,
            is_charging: true,
        }),
        connection: ConnectionStatus::Bluetooth,
        layer: 2,
        custom_text: Some("Original"),
        image: None,
    };

    let cloned = original.clone();

    assert_eq!(cloned.battery.unwrap().percentage, 42);
    assert!(cloned.battery.unwrap().is_charging);
    assert_eq!(cloned.connection, ConnectionStatus::Bluetooth);
    assert_eq!(cloned.layer, 2);
    assert_eq!(cloned.custom_text, Some("Original"));
    assert!(cloned.image.is_none());
}

#[test]
fn test_image_data_integrity() {
    // Test that image data is properly stored
    const DATA: [u8; 10] = [0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99];
    let image = MonochromeImage::new(40, 16, &DATA);

    for (i, &byte) in image.data.iter().enumerate() {
        assert_eq!(byte, DATA[i], "Byte at index {} doesn't match", i);
    }
}

#[test]
fn test_image_dimensions_calculation() {
    // Test various image dimensions
    let test_cases = [
        (8, 8, 8),       // 8x8 = 64 pixels = 8 bytes
        (16, 16, 32),    // 16x16 = 256 pixels = 32 bytes
        (32, 32, 128),   // 32x32 = 1024 pixels = 128 bytes
        (160, 68, 1360), // nice!view display size
    ];

    for (width, height, expected_bytes) in test_cases {
        let calculated = ((width * height + 7) / 8) as usize;
        assert_eq!(
            calculated, expected_bytes,
            "{}x{} should require {} bytes",
            width, height, expected_bytes
        );
    }
}

#[test]
fn test_multiple_images_in_content() {
    const IMG1_DATA: [u8; 4] = [0xFF, 0xFF, 0xFF, 0xFF];
    const IMG2_DATA: [u8; 4] = [0x00, 0x00, 0x00, 0x00];

    static IMAGE1: MonochromeImage = MonochromeImage::new(16, 16, &IMG1_DATA);
    static IMAGE2: MonochromeImage = MonochromeImage::new(16, 16, &IMG2_DATA);

    let mut content = DisplayContent::default();

    // Set first image
    content.image = Some(&IMAGE1);
    assert!(content.image.is_some());
    assert_eq!(content.image.unwrap().data[0], 0xFF);

    // Replace with second image
    content.image = Some(&IMAGE2);
    assert!(content.image.is_some());
    assert_eq!(content.image.unwrap().data[0], 0x00);

    // Clear image
    content.image = None;
    assert!(content.image.is_none());
}

#[cfg(feature = "defmt")]
#[test]
fn test_display_error_defmt_format() {
    // Verify that DisplayError implements defmt::Format when feature is enabled
    let error = DisplayError::SpiError;
    // This will compile only if defmt::Format is implemented
    let _ = || defmt::info!("{:?}", error);
}
