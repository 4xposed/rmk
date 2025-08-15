//! Integration tests for the RMK display system
//!
//! These tests verify the complete display functionality including
//! the display manager, nice!view driver, and image rendering.

#![cfg(feature = "nice_view")]

use rmk::display::{
    ConnectionStatus, DisplayConfig, DisplayContent, DisplayError, DisplayManager, DisplayOrientation, MonochromeImage,
    icons,
};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use tokio::sync::Mutex;

/// Test display implementation that tracks all operations
struct TestDisplay {
    initialized: AtomicBool,
    cleared: AtomicBool,
    orientation: Arc<Mutex<DisplayOrientation>>,
    last_content: Arc<Mutex<Option<DisplayContent>>>,
    update_count: AtomicU8,
    is_on: AtomicBool,
}

impl TestDisplay {
    fn new() -> Self {
        Self {
            initialized: AtomicBool::new(false),
            cleared: AtomicBool::new(false),
            orientation: Arc::new(Mutex::new(DisplayOrientation::Normal)),
            last_content: Arc::new(Mutex::new(None)),
            update_count: AtomicU8::new(0),
            is_on: AtomicBool::new(false),
        }
    }

    fn get_update_count(&self) -> u8 {
        self.update_count.load(Ordering::SeqCst)
    }

    fn was_cleared(&self) -> bool {
        self.cleared.load(Ordering::SeqCst)
    }
}

#[async_trait::async_trait]
impl rmk::display::Display for TestDisplay {
    async fn init(&mut self) -> Result<(), DisplayError> {
        self.initialized.store(true, Ordering::SeqCst);
        Ok(())
    }

    async fn clear(&mut self) -> Result<(), DisplayError> {
        if !self.initialized.load(Ordering::SeqCst) {
            return Err(DisplayError::NotInitialized);
        }
        self.cleared.store(true, Ordering::SeqCst);
        Ok(())
    }

    async fn update(&mut self, content: &DisplayContent) -> Result<(), DisplayError> {
        if !self.initialized.load(Ordering::SeqCst) {
            return Err(DisplayError::NotInitialized);
        }
        *self.last_content.lock().await = Some(content.clone());
        self.update_count.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    async fn set_orientation(&mut self, orientation: DisplayOrientation) -> Result<(), DisplayError> {
        *self.orientation.lock().await = orientation;
        Ok(())
    }

    async fn on(&mut self) -> Result<(), DisplayError> {
        if !self.initialized.load(Ordering::SeqCst) {
            return Err(DisplayError::NotInitialized);
        }
        self.is_on.store(true, Ordering::SeqCst);
        Ok(())
    }

    async fn off(&mut self) -> Result<(), DisplayError> {
        if !self.initialized.load(Ordering::SeqCst) {
            return Err(DisplayError::NotInitialized);
        }
        self.is_on.store(false, Ordering::SeqCst);
        Ok(())
    }

    fn is_initialized(&self) -> bool {
        self.initialized.load(Ordering::SeqCst)
    }
}

#[tokio::test]
async fn test_display_manager_lifecycle() {
    let display = TestDisplay::new();
    let config = DisplayConfig::default();
    let mut manager = DisplayManager::new(display, config);

    // Test initialization
    assert!(!manager.display.is_initialized());
    manager.init().await.expect("Init should succeed");
    assert!(manager.display.is_initialized());

    // Test battery update
    manager
        .update_battery(75, false)
        .await
        .expect("Battery update should succeed");
    assert_eq!(manager.get_battery_status().unwrap().percentage, 75);
    assert!(!manager.get_battery_status().unwrap().is_charging);

    // Test connection update
    manager
        .update_connection(ConnectionStatus::Bluetooth)
        .await
        .expect("Connection update should succeed");

    // Test layer update
    manager.update_layer(2).await.expect("Layer update should succeed");

    // Test clear
    manager.clear().await.expect("Clear should succeed");
    assert!(manager.display.was_cleared());
}

#[tokio::test]
async fn test_display_manager_with_images() {
    const TEST_IMG_DATA: [u8; 8] = [0xFF, 0xAA, 0x55, 0x00, 0xFF, 0xAA, 0x55, 0x00];
    static TEST_IMAGE: MonochromeImage = MonochromeImage::new(16, 16, &TEST_IMG_DATA);

    let display = TestDisplay::new();
    let config = DisplayConfig::default();
    let mut manager = DisplayManager::new(display, config);

    manager.init().await.expect("Init should succeed");

    // Show image
    manager
        .show_image(&TEST_IMAGE)
        .await
        .expect("Show image should succeed");
    assert!(manager.current_content.image.is_some());

    // Clear image
    manager.clear_image().await.expect("Clear image should succeed");
    assert!(manager.current_content.image.is_none());
}

#[tokio::test]
async fn test_display_manager_custom_text() {
    let display = TestDisplay::new();
    let config = DisplayConfig::default();
    let mut manager = DisplayManager::new(display, config);

    manager.init().await.expect("Init should succeed");

    // Set custom text
    manager
        .set_custom_text(Some("Test Message"))
        .await
        .expect("Set text should succeed");
    assert_eq!(manager.current_content.custom_text, Some("Test Message"));

    // Clear custom text
    manager.set_custom_text(None).await.expect("Clear text should succeed");
    assert!(manager.current_content.custom_text.is_none());
}

#[tokio::test]
async fn test_display_configuration() {
    let display = TestDisplay::new();
    let config = DisplayConfig {
        orientation: DisplayOrientation::Rotate90,
        update_interval: embassy_time::Duration::from_secs(10),
        show_battery: false,
        show_connection_status: false,
        show_layer: false,
    };
    let mut manager = DisplayManager::new(display, config);

    manager.init().await.expect("Init should succeed");

    // Battery update should still work even if show_battery is false
    manager
        .update_battery(50, true)
        .await
        .expect("Battery update should succeed");
    assert_eq!(manager.get_battery_status().unwrap().percentage, 50);
    assert!(manager.get_battery_status().unwrap().is_charging);
}

#[tokio::test]
async fn test_multiple_updates() {
    let display = TestDisplay::new();
    let config = DisplayConfig::default();
    let mut manager = DisplayManager::new(display, config);

    manager.init().await.expect("Init should succeed");

    // Perform multiple updates
    for i in 0..10 {
        manager
            .update_battery(i * 10, i % 2 == 0)
            .await
            .expect("Update should succeed");
    }

    // Check final state
    assert_eq!(manager.get_battery_status().unwrap().percentage, 90);
    assert!(!manager.get_battery_status().unwrap().is_charging);
    assert_eq!(manager.display.get_update_count(), 10);
}

#[tokio::test]
async fn test_error_handling() {
    let display = TestDisplay::new();
    let config = DisplayConfig::default();
    let mut manager = DisplayManager::new(display, config);

    // Operations should fail before initialization
    assert!(matches!(
        manager.update_battery(50, false).await,
        Err(DisplayError::NotInitialized)
    ));
    assert!(matches!(
        manager.show_image(&icons::RMK_LOGO).await,
        Err(DisplayError::NotInitialized)
    ));
    assert!(matches!(manager.clear().await, Err(DisplayError::NotInitialized)));

    // After init, operations should succeed
    manager.init().await.expect("Init should succeed");
    assert!(manager.update_battery(50, false).await.is_ok());
}

#[tokio::test]
async fn test_predefined_icons() {
    let display = TestDisplay::new();
    let config = DisplayConfig::default();
    let mut manager = DisplayManager::new(display, config);

    manager.init().await.expect("Init should succeed");

    // Test showing various predefined icons
    let icons_to_test = [
        &icons::RMK_LOGO,
        &icons::BLUETOOTH_ICON,
        &icons::USB_ICON,
        &icons::BATTERY_FULL,
        &icons::BATTERY_CHARGING,
        &icons::WARNING_ICON,
        &icons::CHECK_ICON,
        &icons::LOCK_ICON,
    ];

    for icon in icons_to_test {
        manager.show_image(icon).await.expect("Show icon should succeed");
        assert!(manager.current_content.image.is_some());
    }
}

#[tokio::test]
async fn test_layer_icons() {
    let display = TestDisplay::new();
    let config = DisplayConfig::default();
    let mut manager = DisplayManager::new(display, config);

    manager.init().await.expect("Init should succeed");

    // Test layer icons
    for layer in 0..4 {
        let icon = icons::get_layer_icon(layer);
        manager.show_image(icon).await.expect("Show layer icon should succeed");
        manager.update_layer(layer).await.expect("Update layer should succeed");
    }
}

#[tokio::test]
async fn test_complete_display_scenario() {
    let display = TestDisplay::new();
    let config = DisplayConfig::default();
    let mut manager = DisplayManager::new(display, config);

    // Initialize display
    manager.init().await.expect("Init should succeed");

    // Show splash screen
    manager
        .show_image(&icons::SPLASH_SCREEN)
        .await
        .expect("Show splash should succeed");

    // Simulate delay
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

    // Clear and show normal content
    manager.clear_image().await.expect("Clear image should succeed");

    // Update all display elements
    manager
        .update_battery(85, false)
        .await
        .expect("Battery update should succeed");
    manager
        .update_connection(ConnectionStatus::Both)
        .await
        .expect("Connection update should succeed");
    manager.update_layer(1).await.expect("Layer update should succeed");
    manager
        .set_custom_text(Some("Ready"))
        .await
        .expect("Set text should succeed");

    // Verify final state
    assert_eq!(manager.get_battery_status().unwrap().percentage, 85);
    assert!(!manager.get_battery_status().unwrap().is_charging);
    assert_eq!(manager.current_content.connection, ConnectionStatus::Both);
    assert_eq!(manager.current_content.layer, 1);
    assert_eq!(manager.current_content.custom_text, Some("Ready"));
}

#[tokio::test]
async fn test_battery_percentage_bounds() {
    let display = TestDisplay::new();
    let config = DisplayConfig::default();
    let mut manager = DisplayManager::new(display, config);

    manager.init().await.expect("Init should succeed");

    // Test boundary values
    let test_values = [0, 1, 50, 99, 100];

    for percentage in test_values {
        manager
            .update_battery(percentage, false)
            .await
            .expect("Update should succeed");
        assert_eq!(manager.get_battery_status().unwrap().percentage, percentage);
    }
}

#[tokio::test]
async fn test_refresh_functionality() {
    let display = TestDisplay::new();
    let config = DisplayConfig::default();
    let mut manager = DisplayManager::new(display, config);

    manager.init().await.expect("Init should succeed");

    // Set some content
    manager
        .update_battery(60, true)
        .await
        .expect("Battery update should succeed");
    manager
        .update_connection(ConnectionStatus::Usb)
        .await
        .expect("Connection update should succeed");

    let update_count_before = manager.display.get_update_count();

    // Refresh should trigger another update
    manager.refresh().await.expect("Refresh should succeed");

    let update_count_after = manager.display.get_update_count();
    assert_eq!(update_count_after, update_count_before + 1);
}

#[test]
fn test_monochrome_image_creation() {
    const DATA: [u8; 16] = [0xFF; 16];
    let image = MonochromeImage::new(32, 32, &DATA);

    assert_eq!(image.width, 32);
    assert_eq!(image.height, 32);
    assert_eq!(image.x, 0);
    assert_eq!(image.y, 0);
    assert_eq!(image.data.len(), 16);
}

#[test]
fn test_monochrome_image_positioning() {
    const DATA: [u8; 8] = [0xAA; 8];

    // Test new_at
    let image1 = MonochromeImage::new_at(10, 20, 16, 16, &DATA);
    assert_eq!(image1.x, 10);
    assert_eq!(image1.y, 20);

    // Test at() method
    let image2 = MonochromeImage::new(16, 16, &DATA);
    let positioned = image2.at(30, 40);
    assert_eq!(positioned.x, 30);
    assert_eq!(positioned.y, 40);
}

#[test]
fn test_display_error_types() {
    // Just verify that error types exist and can be created
    let _err1 = DisplayError::SpiError;
    let _err2 = DisplayError::InvalidConfig;
    let _err3 = DisplayError::NotInitialized;
    let _err4 = DisplayError::BufferOverflow;
}
