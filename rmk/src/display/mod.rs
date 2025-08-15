//! Display module for RMK
//!
//! This module provides abstractions for various display types that can be used
//! with mechanical keyboards, including e-ink displays like the nice!view.

use embassy_time::Duration;

#[cfg(feature = "nice_view")]
pub mod nice_view;

#[cfg(feature = "nice_view")]
pub mod icons;

#[cfg(test)]
mod test_utils;

/// Display error types
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum DisplayError {
    /// SPI communication error
    SpiError,
    /// Invalid configuration
    InvalidConfig,
    /// Display not initialized
    NotInitialized,
    /// Buffer overflow
    BufferOverflow,
}

/// Display orientation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayOrientation {
    /// Normal orientation (0 degrees)
    Normal,
    /// Rotated 90 degrees clockwise
    Rotate90,
    /// Rotated 180 degrees
    Rotate180,
    /// Rotated 270 degrees clockwise (90 degrees counter-clockwise)
    Rotate270,
}

impl Default for DisplayOrientation {
    fn default() -> Self {
        Self::Normal
    }
}

/// Display configuration
#[derive(Debug, Clone)]
pub struct DisplayConfig {
    /// Display orientation
    pub orientation: DisplayOrientation,
    /// Update interval for periodic updates (e.g., battery status)
    pub update_interval: Duration,
    /// Whether to show battery percentage
    pub show_battery: bool,
    /// Whether to show connection status
    pub show_connection_status: bool,
    /// Whether to show layer information
    pub show_layer: bool,
}

impl Default for DisplayConfig {
    fn default() -> Self {
        Self {
            orientation: DisplayOrientation::default(),
            update_interval: Duration::from_secs(30),
            show_battery: true,
            show_connection_status: true,
            show_layer: true,
        }
    }
}

/// Battery status for display
#[derive(Debug, Clone, Copy)]
pub struct BatteryStatus {
    /// Battery level as a percentage (0-100)
    pub percentage: u8,
    /// Whether the battery is currently charging
    pub is_charging: bool,
}

/// Connection status for display
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionStatus {
    /// Not connected
    Disconnected,
    /// Connected via USB
    Usb,
    /// Connected via Bluetooth
    Bluetooth,
    /// Connected via both USB and Bluetooth
    Both,
}

/// Display content to be shown
#[derive(Debug, Clone)]
pub struct DisplayContent {
    /// Battery status
    pub battery: Option<BatteryStatus>,
    /// Connection status
    pub connection: ConnectionStatus,
    /// Current layer number
    pub layer: u8,
    /// Custom text to display (optional)
    pub custom_text: Option<&'static str>,
    /// Static image to display (optional)
    pub image: Option<&'static MonochromeImage>,
}

impl Default for DisplayContent {
    fn default() -> Self {
        Self {
            battery: None,
            connection: ConnectionStatus::Disconnected,
            layer: 0,
            custom_text: None,
            image: None,
        }
    }
}

/// Monochrome image representation
#[derive(Debug, Clone)]
pub struct MonochromeImage {
    /// Image width in pixels
    pub width: u16,
    /// Image height in pixels
    pub height: u16,
    /// X position to draw the image
    pub x: u16,
    /// Y position to draw the image
    pub y: u16,
    /// Image data as bytes (1 bit per pixel, packed)
    /// Each byte contains 8 pixels, MSB first
    pub data: &'static [u8],
}

impl MonochromeImage {
    /// Create a new monochrome image
    pub const fn new(width: u16, height: u16, data: &'static [u8]) -> Self {
        Self {
            width,
            height,
            x: 0,
            y: 0,
            data,
        }
    }

    /// Create a new monochrome image at a specific position
    pub const fn new_at(x: u16, y: u16, width: u16, height: u16, data: &'static [u8]) -> Self {
        Self {
            width,
            height,
            x,
            y,
            data,
        }
    }

    /// Set the position of the image
    pub const fn at(mut self, x: u16, y: u16) -> Self {
        self.x = x;
        self.y = y;
        self
    }
}

/// Helper macro to create static monochrome images from binary data
#[macro_export]
macro_rules! mono_image {
    ($name:ident, $width:expr, $height:expr, $data:expr) => {
        static $name: $crate::display::MonochromeImage = $crate::display::MonochromeImage::new($width, $height, $data);
    };
    ($name:ident, $x:expr, $y:expr, $width:expr, $height:expr, $data:expr) => {
        static $name: $crate::display::MonochromeImage =
            $crate::display::MonochromeImage::new_at($x, $y, $width, $height, $data);
    };
}

/// Trait for display drivers
pub trait Display {
    /// Initialize the display
    async fn init(&mut self) -> Result<(), DisplayError>;

    /// Clear the display
    async fn clear(&mut self) -> Result<(), DisplayError>;

    /// Update the display with new content
    async fn update(&mut self, content: &DisplayContent) -> Result<(), DisplayError>;

    /// Set the display orientation
    async fn set_orientation(&mut self, orientation: DisplayOrientation) -> Result<(), DisplayError>;

    /// Turn the display on
    async fn on(&mut self) -> Result<(), DisplayError>;

    /// Turn the display off
    async fn off(&mut self) -> Result<(), DisplayError>;

    /// Check if the display is initialized
    fn is_initialized(&self) -> bool;
}

/// Display manager that handles display updates
pub struct DisplayManager<D: Display> {
    display: D,
    config: DisplayConfig,
    current_content: DisplayContent,
    initialized: bool,
}

impl<D: Display> DisplayManager<D> {
    /// Create a new display manager
    pub fn new(display: D, config: DisplayConfig) -> Self {
        Self {
            display,
            config,
            current_content: DisplayContent::default(),
            initialized: false,
        }
    }

    /// Initialize the display manager
    pub async fn init(&mut self) -> Result<(), DisplayError> {
        self.display.init().await?;
        self.display.set_orientation(self.config.orientation).await?;
        self.initialized = true;
        Ok(())
    }

    /// Update battery status
    pub async fn update_battery(&mut self, percentage: u8, is_charging: bool) -> Result<(), DisplayError> {
        if !self.initialized {
            return Err(DisplayError::NotInitialized);
        }

        if self.config.show_battery {
            self.current_content.battery = Some(BatteryStatus {
                percentage,
                is_charging,
            });
            self.display.update(&self.current_content).await?;
        }
        Ok(())
    }

    /// Update connection status
    pub async fn update_connection(&mut self, status: ConnectionStatus) -> Result<(), DisplayError> {
        if !self.initialized {
            return Err(DisplayError::NotInitialized);
        }

        if self.config.show_connection_status {
            self.current_content.connection = status;
            self.display.update(&self.current_content).await?;
        }
        Ok(())
    }

    /// Update current layer
    pub async fn update_layer(&mut self, layer: u8) -> Result<(), DisplayError> {
        if !self.initialized {
            return Err(DisplayError::NotInitialized);
        }

        if self.config.show_layer {
            self.current_content.layer = layer;
            self.display.update(&self.current_content).await?;
        }
        Ok(())
    }

    /// Set custom text to display
    pub async fn set_custom_text(&mut self, text: Option<&'static str>) -> Result<(), DisplayError> {
        if !self.initialized {
            return Err(DisplayError::NotInitialized);
        }

        self.current_content.custom_text = text;
        self.display.update(&self.current_content).await?;
        Ok(())
    }

    /// Force a display refresh with current content
    pub async fn refresh(&mut self) -> Result<(), DisplayError> {
        if !self.initialized {
            return Err(DisplayError::NotInitialized);
        }

        self.display.update(&self.current_content).await
    }

    /// Clear the display
    pub async fn clear(&mut self) -> Result<(), DisplayError> {
        if !self.initialized {
            return Err(DisplayError::NotInitialized);
        }

        self.display.clear().await
    }

    /// Display a static image
    pub async fn show_image(&mut self, image: &'static MonochromeImage) -> Result<(), DisplayError> {
        if !self.initialized {
            return Err(DisplayError::NotInitialized);
        }

        self.current_content.image = Some(image);
        self.display.update(&self.current_content).await?;
        Ok(())
    }

    /// Clear the image from display
    pub async fn clear_image(&mut self) -> Result<(), DisplayError> {
        if !self.initialized {
            return Err(DisplayError::NotInitialized);
        }

        self.current_content.image = None;
        self.display.update(&self.current_content).await?;
        Ok(())
    }

    /// Get the current battery status
    pub fn get_battery_status(&self) -> Option<BatteryStatus> {
        self.current_content.battery
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_display_orientation_default() {
        let orientation = DisplayOrientation::default();
        assert_eq!(orientation, DisplayOrientation::Normal);
    }

    #[test]
    fn test_display_config_default() {
        let config = DisplayConfig::default();
        assert_eq!(config.orientation, DisplayOrientation::Normal);
        assert_eq!(config.update_interval, Duration::from_secs(30));
        assert!(config.show_battery);
        assert!(config.show_connection_status);
        assert!(config.show_layer);
    }

    #[test]
    fn test_battery_status_creation() {
        let battery = BatteryStatus {
            percentage: 75,
            is_charging: false,
        };
        assert_eq!(battery.percentage, 75);
        assert!(!battery.is_charging);
    }

    #[test]
    fn test_connection_status() {
        assert_eq!(ConnectionStatus::Disconnected, ConnectionStatus::Disconnected);
        assert_ne!(ConnectionStatus::Usb, ConnectionStatus::Bluetooth);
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
    fn test_monochrome_image_creation() {
        const DATA: [u8; 4] = [0xFF, 0xFF, 0xFF, 0xFF];
        let image = MonochromeImage::new(16, 16, &DATA);
        assert_eq!(image.width, 16);
        assert_eq!(image.height, 16);
        assert_eq!(image.x, 0);
        assert_eq!(image.y, 0);
        assert_eq!(image.data.len(), 4);
    }

    #[test]
    fn test_monochrome_image_positioning() {
        const DATA: [u8; 4] = [0x00, 0x00, 0x00, 0x00];
        let image = MonochromeImage::new(8, 8, &DATA);
        let positioned = image.at(10, 20);
        assert_eq!(positioned.x, 10);
        assert_eq!(positioned.y, 20);
        assert_eq!(positioned.width, 8);
        assert_eq!(positioned.height, 8);
    }

    #[test]
    fn test_monochrome_image_new_at() {
        const DATA: [u8; 2] = [0xAA, 0x55];
        let image = MonochromeImage::new_at(5, 10, 8, 8, &DATA);
        assert_eq!(image.x, 5);
        assert_eq!(image.y, 10);
        assert_eq!(image.width, 8);
        assert_eq!(image.height, 8);
    }

    // Mock display for testing
    struct MockDisplay {
        initialized: bool,
        last_content: Option<DisplayContent>,
        orientation: DisplayOrientation,
        is_on: bool,
    }

    impl MockDisplay {
        fn new() -> Self {
            Self {
                initialized: false,
                last_content: None,
                orientation: DisplayOrientation::Normal,
                is_on: false,
            }
        }
    }

    impl Display for MockDisplay {
        async fn init(&mut self) -> Result<(), DisplayError> {
            self.initialized = true;
            Ok(())
        }

        async fn clear(&mut self) -> Result<(), DisplayError> {
            if !self.initialized {
                return Err(DisplayError::NotInitialized);
            }
            self.last_content = None;
            Ok(())
        }

        async fn update(&mut self, content: &DisplayContent) -> Result<(), DisplayError> {
            if !self.initialized {
                return Err(DisplayError::NotInitialized);
            }
            self.last_content = Some(content.clone());
            Ok(())
        }

        async fn set_orientation(&mut self, orientation: DisplayOrientation) -> Result<(), DisplayError> {
            self.orientation = orientation;
            Ok(())
        }

        async fn on(&mut self) -> Result<(), DisplayError> {
            if !self.initialized {
                return Err(DisplayError::NotInitialized);
            }
            self.is_on = true;
            Ok(())
        }

        async fn off(&mut self) -> Result<(), DisplayError> {
            if !self.initialized {
                return Err(DisplayError::NotInitialized);
            }
            self.is_on = false;
            Ok(())
        }

        fn is_initialized(&self) -> bool {
            self.initialized
        }
    }

    #[tokio::test]
    async fn test_display_manager_init() {
        let mock_display = MockDisplay::new();
        let config = DisplayConfig::default();
        let mut manager = DisplayManager::new(mock_display, config);

        assert!(manager.init().await.is_ok());
        assert!(manager.display.is_initialized());
    }

    #[tokio::test]
    async fn test_display_manager_battery_update() {
        let mock_display = MockDisplay::new();
        let config = DisplayConfig::default();
        let mut manager = DisplayManager::new(mock_display, config);

        // Should fail before init
        assert!(manager.update_battery(75, false).await.is_err());

        // Initialize first
        assert!(manager.init().await.is_ok());

        // Now should work
        assert!(manager.update_battery(75, false).await.is_ok());
        assert_eq!(manager.current_content.battery.unwrap().percentage, 75);
        assert!(!manager.current_content.battery.unwrap().is_charging);
    }

    #[tokio::test]
    async fn test_display_manager_connection_update() {
        let mock_display = MockDisplay::new();
        let config = DisplayConfig::default();
        let mut manager = DisplayManager::new(mock_display, config);

        assert!(manager.init().await.is_ok());
        assert!(manager.update_connection(ConnectionStatus::Bluetooth).await.is_ok());
        assert_eq!(manager.current_content.connection, ConnectionStatus::Bluetooth);
    }

    #[tokio::test]
    async fn test_display_manager_layer_update() {
        let mock_display = MockDisplay::new();
        let config = DisplayConfig::default();
        let mut manager = DisplayManager::new(mock_display, config);

        assert!(manager.init().await.is_ok());
        assert!(manager.update_layer(3).await.is_ok());
        assert_eq!(manager.current_content.layer, 3);
    }

    #[tokio::test]
    async fn test_display_manager_custom_text() {
        let mock_display = MockDisplay::new();
        let config = DisplayConfig::default();
        let mut manager = DisplayManager::new(mock_display, config);

        assert!(manager.init().await.is_ok());
        assert!(manager.set_custom_text(Some("Hello")).await.is_ok());
        assert_eq!(manager.current_content.custom_text, Some("Hello"));

        assert!(manager.set_custom_text(None).await.is_ok());
        assert!(manager.current_content.custom_text.is_none());
    }

    #[tokio::test]
    async fn test_display_manager_image() {
        const IMG_DATA: [u8; 2] = [0xFF, 0x00];
        static TEST_IMAGE: MonochromeImage = MonochromeImage::new(8, 8, &IMG_DATA);

        let mock_display = MockDisplay::new();
        let config = DisplayConfig::default();
        let mut manager = DisplayManager::new(mock_display, config);

        assert!(manager.init().await.is_ok());
        assert!(manager.show_image(&TEST_IMAGE).await.is_ok());
        assert!(manager.current_content.image.is_some());

        assert!(manager.clear_image().await.is_ok());
        assert!(manager.current_content.image.is_none());
    }

    #[tokio::test]
    async fn test_display_manager_clear() {
        let mock_display = MockDisplay::new();
        let config = DisplayConfig::default();
        let mut manager = DisplayManager::new(mock_display, config);

        assert!(manager.init().await.is_ok());
        assert!(manager.update_battery(50, true).await.is_ok());
        assert!(manager.clear().await.is_ok());
    }

    #[tokio::test]
    async fn test_display_manager_not_initialized_errors() {
        let mock_display = MockDisplay::new();
        let config = DisplayConfig::default();
        let mut manager = DisplayManager::new(mock_display, config);

        // All operations should fail when not initialized
        assert!(matches!(
            manager.update_battery(50, false).await,
            Err(DisplayError::NotInitialized)
        ));
        assert!(matches!(
            manager.update_connection(ConnectionStatus::Usb).await,
            Err(DisplayError::NotInitialized)
        ));
        assert!(matches!(
            manager.update_layer(1).await,
            Err(DisplayError::NotInitialized)
        ));
        assert!(matches!(
            manager.set_custom_text(Some("test")).await,
            Err(DisplayError::NotInitialized)
        ));
        assert!(matches!(manager.refresh().await, Err(DisplayError::NotInitialized)));
        assert!(matches!(manager.clear().await, Err(DisplayError::NotInitialized)));
    }

    #[test]
    fn test_battery_status_getter() {
        let mock_display = MockDisplay::new();
        let config = DisplayConfig::default();
        let manager = DisplayManager::new(mock_display, config);

        assert!(manager.get_battery_status().is_none());
    }
}
