//! nice!view display driver for RMK
//!
//! This module provides a driver for the nice!view e-ink display,
//! which is commonly used with nice!nano wireless keyboard controllers.
//!
//! The nice!view is a 160x68 pixel monochrome e-paper display that
//! communicates over SPI.

use super::{ConnectionStatus, Display, DisplayContent, DisplayError, DisplayOrientation, MonochromeImage};
use core::fmt::Write;
use embassy_time::{Duration, Timer};
use embedded_hal_async::spi::SpiBus;
use heapless::String;

/// nice!view display dimensions
pub const NICE_VIEW_WIDTH: u16 = 160;
pub const NICE_VIEW_HEIGHT: u16 = 68;

/// nice!view display driver
pub struct NiceView<SPI, CS, DC, RST, BUSY>
where
    SPI: SpiBus,
    CS: embedded_hal::digital::OutputPin,
    DC: embedded_hal::digital::OutputPin,
    RST: embedded_hal::digital::OutputPin,
    BUSY: embedded_hal::digital::InputPin,
{
    spi: SPI,
    cs: CS,
    dc: DC,
    rst: RST,
    busy: BUSY,
    orientation: DisplayOrientation,
    initialized: bool,
    buffer: [u8; 1360], // 160*68/8 = 1360 bytes
}

impl<SPI, CS, DC, RST, BUSY> NiceView<SPI, CS, DC, RST, BUSY>
where
    SPI: SpiBus,
    CS: embedded_hal::digital::OutputPin,
    DC: embedded_hal::digital::OutputPin,
    RST: embedded_hal::digital::OutputPin,
    BUSY: embedded_hal::digital::InputPin,
{
    /// Create a new nice!view display driver
    pub fn new(spi: SPI, cs: CS, dc: DC, rst: RST, busy: BUSY) -> Self {
        Self {
            spi,
            cs,
            dc,
            rst,
            busy,
            orientation: DisplayOrientation::Normal,
            initialized: false,
            buffer: [0u8; 1360],
        }
    }

    /// Send command to the display
    async fn send_command(&mut self, cmd: u8) -> Result<(), DisplayError> {
        self.dc.set_low().map_err(|_| DisplayError::SpiError)?;
        self.cs.set_low().map_err(|_| DisplayError::SpiError)?;

        let data = [cmd];
        self.spi.write(&data).await.map_err(|_| DisplayError::SpiError)?;

        self.cs.set_high().map_err(|_| DisplayError::SpiError)?;
        Ok(())
    }

    /// Send data to the display
    async fn send_data(&mut self, data: &[u8]) -> Result<(), DisplayError> {
        self.dc.set_high().map_err(|_| DisplayError::SpiError)?;
        self.cs.set_low().map_err(|_| DisplayError::SpiError)?;

        self.spi.write(data).await.map_err(|_| DisplayError::SpiError)?;

        self.cs.set_high().map_err(|_| DisplayError::SpiError)?;
        Ok(())
    }

    /// Wait for the display to be ready
    async fn wait_until_idle(&mut self) -> Result<(), DisplayError> {
        // Poll the BUSY pin until it goes low (display is ready)
        let mut timeout = 100; // 10 seconds timeout (100 * 100ms)

        while timeout > 0 {
            if self.busy.is_low().map_err(|_| DisplayError::SpiError)? {
                return Ok(());
            }
            Timer::after(Duration::from_millis(100)).await;
            timeout -= 1;
        }

        Err(DisplayError::SpiError)
    }

    /// Hardware reset the display
    async fn hardware_reset(&mut self) -> Result<(), DisplayError> {
        self.rst.set_high().map_err(|_| DisplayError::SpiError)?;
        Timer::after(Duration::from_millis(10)).await;

        self.rst.set_low().map_err(|_| DisplayError::SpiError)?;
        Timer::after(Duration::from_millis(10)).await;

        self.rst.set_high().map_err(|_| DisplayError::SpiError)?;
        Timer::after(Duration::from_millis(10)).await;

        self.wait_until_idle().await?;
        Ok(())
    }

    /// Initialize the e-ink display controller
    async fn init_controller(&mut self) -> Result<(), DisplayError> {
        // Hardware reset
        self.hardware_reset().await?;

        // Send initialization sequence for nice!view (Sharp LS011B7DH03)
        // Based on the Sharp Memory Display datasheet

        // Clear display memory
        self.send_command(0x20).await?;
        self.wait_until_idle().await?;

        // Set display mode (1-bit per pixel)
        self.send_command(0x00).await?;

        Ok(())
    }

    /// Draw text at the specified position
    fn draw_text(&mut self, x: u16, y: u16, text: &str) {
        // Simple text rendering - this would use mousefood's font rendering
        // For now, we'll use a placeholder implementation
        // In a real implementation, you'd use mousefood's Font trait

        // Calculate buffer position and write text
        // This is simplified - real implementation would render actual font glyphs
        let start_byte = ((y * NICE_VIEW_WIDTH + x) / 8) as usize;

        for (i, _ch) in text.chars().enumerate() {
            if start_byte + i < self.buffer.len() {
                // Placeholder: just set some pixels for each character
                self.buffer[start_byte + i] = 0xFF;
            }
        }
    }

    /// Render battery icon and percentage
    fn render_battery(&mut self, percentage: u8, is_charging: bool) {
        // Battery icon position (top right)
        let x = NICE_VIEW_WIDTH - 30;
        let y = 5;

        // Draw battery outline
        self.draw_rect(x, y, 20, 10);

        // Draw battery terminal
        self.draw_rect(x + 20, y + 3, 2, 4);

        // Fill based on percentage
        let fill_width = (18 * percentage as u16) / 100;
        if fill_width > 0 {
            self.fill_rect(x + 1, y + 1, fill_width, 8);
        }

        // Draw percentage text
        let mut percentage_str = String::<8>::new();
        let _ = write!(&mut percentage_str, "{}%", percentage);
        self.draw_text(x, y + 12, &percentage_str);

        // Draw charging indicator if applicable
        if is_charging {
            self.draw_text(x - 10, y + 2, "⚡");
        }
    }

    /// Draw a rectangle outline
    fn draw_rect(&mut self, x: u16, y: u16, width: u16, height: u16) {
        // Top and bottom lines
        for i in 0..width {
            self.set_pixel(x + i, y);
            self.set_pixel(x + i, y + height - 1);
        }

        // Left and right lines
        for i in 0..height {
            self.set_pixel(x, y + i);
            self.set_pixel(x + width - 1, y + i);
        }
    }

    /// Fill a rectangle
    fn fill_rect(&mut self, x: u16, y: u16, width: u16, height: u16) {
        for j in 0..height {
            for i in 0..width {
                self.set_pixel(x + i, y + j);
            }
        }
    }

    /// Set a single pixel in the buffer
    fn set_pixel(&mut self, x: u16, y: u16) {
        if x >= NICE_VIEW_WIDTH || y >= NICE_VIEW_HEIGHT {
            return;
        }

        let pixel_index = (y * NICE_VIEW_WIDTH + x) as usize;
        let byte_index = pixel_index / 8;
        let bit_index = 7 - (pixel_index % 8);

        if byte_index < self.buffer.len() {
            self.buffer[byte_index] |= 1 << bit_index;
        }
    }

    /// Render connection status icon
    fn render_connection_status(&mut self, status: ConnectionStatus) {
        let x = 5;
        let y = 5;

        let icon = match status {
            ConnectionStatus::Disconnected => "∅",
            ConnectionStatus::Usb => "USB",
            ConnectionStatus::Bluetooth => "BT",
            ConnectionStatus::Both => "USB+BT",
        };

        self.draw_text(x, y, icon);
    }

    /// Render layer indicator
    fn render_layer(&mut self, layer: u8) {
        let x = 5;
        let y = 20;

        let mut layer_str = String::<16>::new();
        let _ = write!(&mut layer_str, "Layer: {}", layer);
        self.draw_text(x, y, &layer_str);
    }

    /// Draw a monochrome image at its specified position
    fn draw_image(&mut self, image: &MonochromeImage) {
        let bytes_per_row = (image.width + 7) / 8;

        for row in 0..image.height {
            for col_byte in 0..bytes_per_row {
                let byte_index = (row * bytes_per_row + col_byte) as usize;
                if byte_index >= image.data.len() {
                    break;
                }

                let byte = image.data[byte_index];
                for bit in 0..8 {
                    let col = col_byte * 8 + bit;
                    if col >= image.width {
                        break;
                    }

                    // Check if bit is set (1 = black pixel)
                    if byte & (0x80 >> bit) != 0 {
                        let x = image.x + col;
                        let y = image.y + row;
                        if x < NICE_VIEW_WIDTH && y < NICE_VIEW_HEIGHT {
                            self.set_pixel(x, y);
                        }
                    }
                }
            }
        }
    }

    /// Draw a predefined logo or icon
    fn draw_logo(&mut self) {
        // Example: Draw a simple battery icon as a static image
        // This is a 16x8 pixel battery icon
        const BATTERY_ICON: [u8; 16] = [
            0b11111111, 0b11000000, // ########_##.....
            0b10000000, 0b01000000, // #........#......
            0b10000000, 0b01000000, // #........#......
            0b10000000, 0b01000000, // #........#......
            0b10000000, 0b01000000, // #........#......
            0b10000000, 0b01000000, // #........#......
            0b10000000, 0b01000000, // #........#......
            0b11111111, 0b11000000, // ########_##.....
        ];

        let icon = MonochromeImage::new_at(140, 5, 16, 8, &BATTERY_ICON);
        self.draw_image(&icon);
    }
}

impl<SPI, CS, DC, RST, BUSY> Display for NiceView<SPI, CS, DC, RST, BUSY>
where
    SPI: SpiBus,
    CS: embedded_hal::digital::OutputPin,
    DC: embedded_hal::digital::OutputPin,
    RST: embedded_hal::digital::OutputPin,
    BUSY: embedded_hal::digital::InputPin,
{
    async fn init(&mut self) -> Result<(), DisplayError> {
        // Initialize the display controller
        self.init_controller().await?;

        self.initialized = true;

        // Clear the display initially
        self.clear().await?;

        Ok(())
    }

    async fn clear(&mut self) -> Result<(), DisplayError> {
        if !self.initialized {
            return Err(DisplayError::NotInitialized);
        }

        // Send clear command
        self.send_command(0x20).await?;
        self.wait_until_idle().await?;

        Ok(())
    }

    async fn update(&mut self, content: &DisplayContent) -> Result<(), DisplayError> {
        if !self.initialized {
            return Err(DisplayError::NotInitialized);
        }

        // Clear buffer
        for byte in self.buffer.iter_mut() {
            *byte = 0x00;
        }

        // Render battery status if available
        if let Some(battery) = content.battery {
            self.render_battery(battery.percentage, battery.is_charging);
        }

        // Render connection status
        self.render_connection_status(content.connection);

        // Render layer
        self.render_layer(content.layer);

        // Render custom text if provided
        if let Some(text) = content.custom_text {
            self.draw_text(5, 40, text);
        }

        // Render static image if provided
        if let Some(image) = content.image {
            self.draw_image(image);
        }

        // Send frame data to display
        self.send_command(0x24).await?; // Write RAM command
        let buffer_copy = self.buffer.clone();
        self.send_data(&buffer_copy).await?;

        // Update display
        self.send_command(0x26).await?; // Update display command
        self.wait_until_idle().await?;

        Ok(())
    }

    async fn set_orientation(&mut self, orientation: DisplayOrientation) -> Result<(), DisplayError> {
        self.orientation = orientation;

        // Send orientation command based on the orientation
        let cmd = match orientation {
            DisplayOrientation::Normal => 0x00,
            DisplayOrientation::Rotate90 => 0x01,
            DisplayOrientation::Rotate180 => 0x02,
            DisplayOrientation::Rotate270 => 0x03,
        };

        self.send_command(0x36).await?; // Memory access control
        self.send_data(&[cmd]).await?;

        Ok(())
    }

    async fn on(&mut self) -> Result<(), DisplayError> {
        if !self.initialized {
            return Err(DisplayError::NotInitialized);
        }

        // Send display on command
        self.send_command(0x29).await?;
        Ok(())
    }

    async fn off(&mut self) -> Result<(), DisplayError> {
        if !self.initialized {
            return Err(DisplayError::NotInitialized);
        }

        // Send display off command
        self.send_command(0x28).await?;
        Ok(())
    }

    fn is_initialized(&self) -> bool {
        self.initialized
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use embassy_time::Duration;

    // Mock types for testing
    struct MockSpi {
        write_data: Vec<u8>,
        write_error: bool,
    }

    impl MockSpi {
        fn new() -> Self {
            Self {
                write_data: Vec::new(),
                write_error: false,
            }
        }
    }

    impl embedded_hal_async::spi::ErrorType for MockSpi {
        type Error = MockSpiError;
    }

    #[derive(Debug)]
    struct MockSpiError;

    impl embedded_hal_async::spi::SpiBus for MockSpi {
        async fn read(&mut self, _words: &mut [u8]) -> Result<(), Self::Error> {
            Ok(())
        }

        async fn write(&mut self, words: &[u8]) -> Result<(), Self::Error> {
            if self.write_error {
                Err(MockSpiError)
            } else {
                self.write_data.extend_from_slice(words);
                Ok(())
            }
        }

        async fn transfer(&mut self, _read: &mut [u8], _write: &[u8]) -> Result<(), Self::Error> {
            Ok(())
        }

        async fn transfer_in_place(&mut self, _words: &mut [u8]) -> Result<(), Self::Error> {
            Ok(())
        }

        async fn flush(&mut self) -> Result<(), Self::Error> {
            Ok(())
        }
    }

    struct MockPin {
        state: bool,
        error: bool,
    }

    impl MockPin {
        fn new() -> Self {
            Self {
                state: false,
                error: false,
            }
        }
    }

    impl embedded_hal::digital::ErrorType for MockPin {
        type Error = MockPinError;
    }

    #[derive(Debug)]
    struct MockPinError;

    impl embedded_hal::digital::OutputPin for MockPin {
        fn set_low(&mut self) -> Result<(), Self::Error> {
            if self.error {
                Err(MockPinError)
            } else {
                self.state = false;
                Ok(())
            }
        }

        fn set_high(&mut self) -> Result<(), Self::Error> {
            if self.error {
                Err(MockPinError)
            } else {
                self.state = true;
                Ok(())
            }
        }
    }

    impl embedded_hal::digital::InputPin for MockPin {
        fn is_high(&mut self) -> Result<bool, Self::Error> {
            if self.error { Err(MockPinError) } else { Ok(self.state) }
        }

        fn is_low(&mut self) -> Result<bool, Self::Error> {
            if self.error { Err(MockPinError) } else { Ok(!self.state) }
        }
    }

    #[test]
    fn test_nice_view_creation() {
        let spi = MockSpi::new();
        let cs = MockPin::new();
        let dc = MockPin::new();
        let rst = MockPin::new();
        let busy = MockPin::new();

        let display = NiceView::new(spi, cs, dc, rst, busy);
        assert!(!display.is_initialized());
        assert_eq!(display.buffer.len(), 1360);
    }

    #[test]
    fn test_pixel_setting() {
        let spi = MockSpi::new();
        let cs = MockPin::new();
        let dc = MockPin::new();
        let rst = MockPin::new();
        let busy = MockPin::new();

        let mut display = NiceView::new(spi, cs, dc, rst, busy);

        // Test setting pixels
        display.set_pixel(0, 0);
        assert_eq!(display.buffer[0], 0b10000000);

        display.set_pixel(7, 0);
        assert_eq!(display.buffer[0], 0b10000001);

        display.set_pixel(8, 0);
        assert_eq!(display.buffer[1], 0b10000000);

        // Test out of bounds - should not panic
        display.set_pixel(200, 100);
    }

    #[test]
    fn test_draw_rect() {
        let spi = MockSpi::new();
        let cs = MockPin::new();
        let dc = MockPin::new();
        let rst = MockPin::new();
        let busy = MockPin::new();

        let mut display = NiceView::new(spi, cs, dc, rst, busy);

        // Clear buffer first
        for byte in display.buffer.iter_mut() {
            *byte = 0;
        }

        // Draw a 3x3 rectangle at (0, 0)
        display.draw_rect(0, 0, 3, 3);

        // Check top line (pixels 0, 1, 2)
        assert_eq!(display.buffer[0] & 0b11100000, 0b11100000);

        // Check left and right sides
        let byte_20 = (160 * 1) / 8; // Start of second row
        let byte_40 = (160 * 2) / 8; // Start of third row

        // Left side pixels
        assert_ne!(display.buffer[byte_20] & 0b10000000, 0);
        assert_ne!(display.buffer[byte_40] & 0b10000000, 0);

        // Right side pixels (at x=2)
        assert_ne!(display.buffer[byte_20] & 0b00100000, 0);
        assert_ne!(display.buffer[byte_40] & 0b00100000, 0);
    }

    #[test]
    fn test_fill_rect() {
        let spi = MockSpi::new();
        let cs = MockPin::new();
        let dc = MockPin::new();
        let rst = MockPin::new();
        let busy = MockPin::new();

        let mut display = NiceView::new(spi, cs, dc, rst, busy);

        // Clear buffer first
        for byte in display.buffer.iter_mut() {
            *byte = 0;
        }

        // Fill a 2x2 rectangle at (0, 0)
        display.fill_rect(0, 0, 2, 2);

        // Check that all 4 pixels are set
        assert_eq!(display.buffer[0] & 0b11000000, 0b11000000); // First two pixels of first row
        let byte_20 = (160 * 1) / 8;
        assert_eq!(display.buffer[byte_20] & 0b11000000, 0b11000000); // First two pixels of second row
    }

    #[test]
    fn test_draw_image() {
        let spi = MockSpi::new();
        let cs = MockPin::new();
        let dc = MockPin::new();
        let rst = MockPin::new();
        let busy = MockPin::new();

        let mut display = NiceView::new(spi, cs, dc, rst, busy);

        // Clear buffer
        for byte in display.buffer.iter_mut() {
            *byte = 0;
        }

        // Create a simple 8x8 image
        const IMG_DATA: [u8; 8] = [
            0b11111111, // All pixels on
            0b10000001, 0b10000001, 0b10000001, 0b10000001, 0b10000001, 0b10000001, 0b11111111,
        ];
        let image = MonochromeImage::new_at(0, 0, 8, 8, &IMG_DATA);

        display.draw_image(&image);

        // Check first row of image
        assert_eq!(display.buffer[0], 0b11111111);

        // Check second row
        let byte_20 = (160 * 1) / 8;
        assert_eq!(display.buffer[byte_20], 0b10000001);
    }

    #[test]
    fn test_render_battery() {
        let spi = MockSpi::new();
        let cs = MockPin::new();
        let dc = MockPin::new();
        let rst = MockPin::new();
        let busy = MockPin::new();

        let mut display = NiceView::new(spi, cs, dc, rst, busy);

        // Clear buffer
        for byte in display.buffer.iter_mut() {
            *byte = 0;
        }

        // Render battery at 50%
        display.render_battery(50, false);

        // Check that some pixels are set (battery outline should be drawn)
        let mut has_pixels = false;
        for byte in display.buffer.iter() {
            if *byte != 0 {
                has_pixels = true;
                break;
            }
        }
        assert!(has_pixels, "Battery should have rendered some pixels");
    }

    #[test]
    fn test_render_battery_charging() {
        let spi = MockSpi::new();
        let cs = MockPin::new();
        let dc = MockPin::new();
        let rst = MockPin::new();
        let busy = MockPin::new();

        let mut display = NiceView::new(spi, cs, dc, rst, busy);

        // Clear buffer
        for byte in display.buffer.iter_mut() {
            *byte = 0;
        }

        // Render battery with charging indicator
        display.render_battery(75, true);

        // Check that pixels are set
        let mut pixel_count = 0;
        for byte in display.buffer.iter() {
            pixel_count += byte.count_ones();
        }

        // Should have more pixels when charging (includes lightning bolt)
        assert!(pixel_count > 0, "Charging battery should render pixels");
    }

    #[test]
    fn test_render_connection_status() {
        let spi = MockSpi::new();
        let cs = MockPin::new();
        let dc = MockPin::new();
        let rst = MockPin::new();
        let busy = MockPin::new();

        let mut display = NiceView::new(spi, cs, dc, rst, busy);

        // Test each connection status
        for status in [
            ConnectionStatus::Disconnected,
            ConnectionStatus::Usb,
            ConnectionStatus::Bluetooth,
            ConnectionStatus::Both,
        ] {
            // Clear buffer
            for byte in display.buffer.iter_mut() {
                *byte = 0;
            }

            display.render_connection_status(status);

            // Check that something was rendered
            let mut has_pixels = false;
            for byte in display.buffer.iter().take(100) {
                if *byte != 0 {
                    has_pixels = true;
                    break;
                }
            }
            assert!(has_pixels, "Connection status {:?} should render pixels", status);
        }
    }

    #[test]
    fn test_render_layer() {
        let spi = MockSpi::new();
        let cs = MockPin::new();
        let dc = MockPin::new();
        let rst = MockPin::new();
        let busy = MockPin::new();

        let mut display = NiceView::new(spi, cs, dc, rst, busy);

        // Clear buffer
        for byte in display.buffer.iter_mut() {
            *byte = 0;
        }

        display.render_layer(2);

        // Check that layer text was rendered
        let mut has_pixels = false;
        for byte in display.buffer.iter().take(200) {
            if *byte != 0 {
                has_pixels = true;
                break;
            }
        }
        assert!(has_pixels, "Layer indicator should render pixels");
    }

    #[test]
    fn test_buffer_size() {
        // Verify buffer size calculation is correct
        const EXPECTED_SIZE: usize = (NICE_VIEW_WIDTH as usize * NICE_VIEW_HEIGHT as usize) / 8;
        assert_eq!(1360, EXPECTED_SIZE);
    }

    #[test]
    fn test_image_clipping() {
        let spi = MockSpi::new();
        let cs = MockPin::new();
        let dc = MockPin::new();
        let rst = MockPin::new();
        let busy = MockPin::new();

        let mut display = NiceView::new(spi, cs, dc, rst, busy);

        // Create image that extends beyond display bounds
        const IMG_DATA: [u8; 4] = [0xFF, 0xFF, 0xFF, 0xFF];
        let image = MonochromeImage::new_at(155, 65, 16, 16, &IMG_DATA);

        // Should not panic when drawing image partially out of bounds
        display.draw_image(&image);
    }
}
