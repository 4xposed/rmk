#![no_std]
#![no_main]

mod vial;
#[macro_use]
mod macros;
mod custom_images;
mod keymap;

use crate::custom_images::{KEYBOARD_LOGO, NICE_NANO_LOGO, get_battery_bar};
use core::cell::RefCell;
use defmt::{info, unwrap};
use embassy_executor::Spawner;
use embassy_nrf::gpio::{Input, Level, Output, OutputDrive};
use embassy_nrf::interrupt::{self, InterruptExt};
use embassy_nrf::mode::Async;
use embassy_nrf::peripherals::{RNG, SAADC, USBD};
use embassy_nrf::saadc::{self, AnyInput, Input as _, Saadc};
use embassy_nrf::spim::{self, Spim};
use embassy_nrf::usb::Driver;
use embassy_nrf::usb::vbus_detect::HardwareVbusDetect;
use embassy_nrf::{Peri, bind_interrupts, pac, rng, usb};
use keymap::{COL, ROW};
use nrf_mpsl::Flash;
use nrf_sdc::mpsl::MultiprotocolServiceLayer;
use nrf_sdc::{self as sdc, mpsl};
use rand_chacha::ChaCha12Rng;
use rand_core::SeedableRng;
use rmk::ble::trouble::build_ble_stack;
use rmk::channel::EVENT_CHANNEL;
use rmk::config::{BehaviorConfig, BleBatteryConfig, KeyboardUsbConfig, RmkConfig, StorageConfig, VialConfig};
use rmk::debounce::default_debouncer::DefaultDebouncer;
use rmk::display::icons::{BATTERY_CHARGING, BLUETOOTH_ICON, RMK_LOGO, USB_ICON};
use rmk::display::nice_view::NiceView;
use rmk::display::{DisplayConfig, DisplayManager, MonochromeImage};
use rmk::futures::future::join4;
use rmk::input_device::Runnable;
use rmk::input_device::adc::{AnalogEventType, NrfAdc};
use rmk::input_device::battery::BatteryProcessor;
use rmk::input_device::rotary_encoder::{DefaultPhase, RotaryEncoder};
use rmk::keyboard::Keyboard;
use rmk::keymap::KeyMap;
use rmk::matrix::Matrix;
use rmk::{HostResources, initialize_encoder_keymap_and_storage, run_devices, run_processor_chain, run_rmk};
use static_cell::StaticCell;
use vial::{VIAL_KEYBOARD_DEF, VIAL_KEYBOARD_ID};
use {defmt_rtt as _, panic_probe as _};

bind_interrupts!(struct Irqs {
    USBD => usb::InterruptHandler<USBD>;
    SAADC => saadc::InterruptHandler;
    RNG => rng::InterruptHandler<RNG>;
    EGU0_SWI0 => nrf_sdc::mpsl::LowPrioInterruptHandler;
    CLOCK_POWER => nrf_sdc::mpsl::ClockInterruptHandler, usb::vbus_detect::InterruptHandler;
    RADIO => nrf_sdc::mpsl::HighPrioInterruptHandler;
    TIMER0 => nrf_sdc::mpsl::HighPrioInterruptHandler;
    RTC0 => nrf_sdc::mpsl::HighPrioInterruptHandler;
    SPIM3 => spim::InterruptHandler<embassy_nrf::peripherals::SPI3>;
});

#[embassy_executor::task]
async fn mpsl_task(mpsl: &'static MultiprotocolServiceLayer<'static>) -> ! {
    mpsl.run().await
}

/// How many outgoing L2CAP buffers per link
const L2CAP_TXQ: u8 = 3;

/// How many incoming L2CAP buffers per link
const L2CAP_RXQ: u8 = 3;

/// Size of L2CAP packets
const L2CAP_MTU: usize = 251;

const UNLOCK_KEYS: &[(u8, u8)] = &[(0, 0), (0, 1)];

fn build_sdc<'d, const N: usize>(
    p: nrf_sdc::Peripherals<'d>,
    rng: &'d mut rng::Rng<RNG, Async>,
    mpsl: &'d MultiprotocolServiceLayer,
    mem: &'d mut sdc::Mem<N>,
) -> Result<nrf_sdc::SoftdeviceController<'d>, nrf_sdc::Error> {
    sdc::Builder::new()?
        .support_adv()?
        .support_peripheral()?
        .support_dle_peripheral()?
        .support_phy_update_peripheral()?
        .support_le_2m_phy()?
        .peripheral_count(1)?
        .buffer_cfg(L2CAP_MTU as u16, L2CAP_MTU as u16, L2CAP_TXQ, L2CAP_RXQ)?
        .build(p, rng, mpsl, mem)
}

/// Initializes the SAADC peripheral in single-ended mode on the given pin.
fn init_adc(adc_pin: AnyInput, adc: Peri<'static, SAADC>) -> Saadc<'static, 1> {
    // Then we initialize the ADC. We are only using one channel in this example.
    let config = saadc::Config::default();
    let channel_cfg = saadc::ChannelConfig::single_ended(adc_pin.degrade_saadc());
    interrupt::SAADC.set_priority(interrupt::Priority::P3);
    let saadc = saadc::Saadc::new(adc, Irqs, config, [channel_cfg]);
    saadc
}

fn ble_addr() -> [u8; 6] {
    let ficr = pac::FICR;
    let high = u64::from(ficr.deviceid(1).read());
    let addr = high << 32 | u64::from(ficr.deviceid(0).read());
    let addr = addr | 0x0000_c000_0000_0000;
    unwrap!(addr.to_le_bytes()[..6].try_into())
}

type NiceViewDisplay = NiceView<
    Spim<'static, embassy_nrf::peripherals::SPI3>,
    Output<'static>,
    Output<'static>,
    Output<'static>,
    Input<'static>,
>;

#[embassy_executor::task]
async fn display_task(mut display_manager: DisplayManager<NiceViewDisplay>) {
    use embassy_time::{Duration, Timer};

    // Initialize the display
    if let Err(e) = display_manager.init().await {
        defmt::error!("Failed to initialize display: {:?}", e);
        return;
    }

    // Show splash screen with custom keyboard logo for 2 seconds
    info!("Showing keyboard logo splash screen");
    let _ = display_manager.clear().await;
    let _ = display_manager.show_image(&KEYBOARD_LOGO).await;
    Timer::after(Duration::from_secs(2)).await;

    // Show nice!nano logo for 1 second
    let _ = display_manager.clear().await;
    let _ = display_manager.show_image(&NICE_NANO_LOGO).await;
    Timer::after(Duration::from_secs(1)).await;

    // Clear and show normal display content
    let _ = display_manager.clear_image().await;

    // Show connection icon based on connection type
    let _ = display_manager.show_image(&BLUETOOTH_ICON).await;

    // Main display update loop
    loop {
        // The display will be updated through the event channel
        // This loop just ensures the task stays alive
        Timer::after(Duration::from_secs(30)).await;

        // Optionally refresh the display periodically
        let _ = display_manager.refresh().await;
    }
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    info!("Hello RMK BLE!");
    // Initialize the peripherals and nrf-sdc controller
    let mut nrf_config = embassy_nrf::config::Config::default();
    nrf_config.dcdc.reg0_voltage = Some(embassy_nrf::config::Reg0Voltage::_3V3);
    nrf_config.dcdc.reg0 = true;
    nrf_config.dcdc.reg1 = true;
    let p = embassy_nrf::init(nrf_config);
    let mpsl_p = mpsl::Peripherals::new(p.RTC0, p.TIMER0, p.TEMP, p.PPI_CH19, p.PPI_CH30, p.PPI_CH31);
    let lfclk_cfg = mpsl::raw::mpsl_clock_lfclk_cfg_t {
        source: mpsl::raw::MPSL_CLOCK_LF_SRC_RC as u8,
        rc_ctiv: mpsl::raw::MPSL_RECOMMENDED_RC_CTIV as u8,
        rc_temp_ctiv: mpsl::raw::MPSL_RECOMMENDED_RC_TEMP_CTIV as u8,
        accuracy_ppm: mpsl::raw::MPSL_DEFAULT_CLOCK_ACCURACY_PPM as u16,
        skip_wait_lfclk_started: mpsl::raw::MPSL_DEFAULT_SKIP_WAIT_LFCLK_STARTED != 0,
    };
    static MPSL: StaticCell<MultiprotocolServiceLayer> = StaticCell::new();
    static SESSION_MEM: StaticCell<mpsl::SessionMem<1>> = StaticCell::new();
    let mpsl = MPSL.init(unwrap!(mpsl::MultiprotocolServiceLayer::with_timeslots(
        mpsl_p,
        Irqs,
        lfclk_cfg,
        SESSION_MEM.init(mpsl::SessionMem::new())
    )));
    spawner.must_spawn(mpsl_task(&*mpsl));
    let sdc_p = sdc::Peripherals::new(
        p.PPI_CH17, p.PPI_CH18, p.PPI_CH20, p.PPI_CH21, p.PPI_CH22, p.PPI_CH23, p.PPI_CH24, p.PPI_CH25, p.PPI_CH26,
        p.PPI_CH27, p.PPI_CH28, p.PPI_CH29,
    );
    let mut rng = rng::Rng::new(p.RNG, Irqs);
    let mut rng_gen = ChaCha12Rng::from_rng(&mut rng).unwrap();
    let mut sdc_mem = sdc::Mem::<4096>::new();
    let sdc = unwrap!(build_sdc(sdc_p, &mut rng, mpsl, &mut sdc_mem));
    let mut host_resources = HostResources::new();
    let stack = build_ble_stack(sdc, ble_addr(), &mut rng_gen, &mut host_resources).await;

    // Initialize usb driver
    let driver = Driver::new(p.USBD, Irqs, HardwareVbusDetect::new(Irqs));

    // Initialize flash
    let flash = Flash::take(mpsl, p.NVMC);

    // Initialize IO Pins
    let (input_pins, output_pins) = config_matrix_pins_nrf!(peripherals: p, input: [P0_30, P0_31, P0_29, P0_27, P1_13], output:  [P0_28, P0_03, P1_10, P0_02, P0_06, P1_11, P0_13, P0_24, P0_09, P0_10, P1_00, P1_02, P1_03, P1_05]);

    // Initialize the ADC.
    // We are only using one channel for detecting battery level
    let adc_pin = p.P0_05.degrade_saadc();
    let is_charging_pin = Input::new(p.P1_09, embassy_nrf::gpio::Pull::Up);
    let saadc = init_adc(adc_pin, p.SAADC);
    // Wait for ADC calibration.
    saadc.calibrate().await;

    // Initialize nice!view display
    // Configure SPI for nice!view (Sharp Memory Display)
    let mut spi_config = spim::Config::default();
    spi_config.frequency = spim::Frequency::M2; // 2MHz for Sharp Memory Display
    spi_config.mode = spim::MODE_0; // CPOL=0, CPHA=0

    // Initialize SPI3 for nice!view
    let spi = Spim::new(
        p.SPI3, Irqs, p.P0_17, // SCK pin for nice!view
        p.P0_20, // MOSI pin for nice!view
        p.P0_22, // MISO pin (not used but needed for init)
        spi_config,
    );

    // Initialize control pins for nice!view
    let cs = Output::new(p.P0_08, Level::High, OutputDrive::Standard); // Chip select
    let dc = Output::new(p.P1_08, Level::Low, OutputDrive::Standard); // Data/Command
    let rst = Output::new(p.P0_26, Level::High, OutputDrive::Standard); // Reset
    let busy = Input::new(p.P0_07, embassy_nrf::gpio::Pull::Up); // Busy pin (input)

    // Create nice!view display driver
    let nice_view = NiceView::new(spi, cs, dc, rst, busy);

    // Create display manager with configuration
    let display_config = DisplayConfig {
        show_battery: true,
        show_connection_status: true,
        show_layer: true,
        update_interval: embassy_time::Duration::from_secs(10),
        ..Default::default()
    };

    static DISPLAY_MANAGER: StaticCell<DisplayManager<NiceViewDisplay>> = StaticCell::new();
    let display_manager = DISPLAY_MANAGER.init(DisplayManager::new(nice_view, display_config));

    // Spawn display task with a copy of the display manager
    spawner.must_spawn(display_task(unsafe {
        let ptr = display_manager as *const DisplayManager<NiceViewDisplay>;
        core::ptr::read(ptr)
    }));

    // Keyboard config
    let keyboard_usb_config = KeyboardUsbConfig {
        vid: 0x4c4b,
        pid: 0x4643,
        manufacturer: "Haobo",
        product_name: "RMK Keyboard",
        serial_number: "vial:f64c2b3c:000001",
    };
    let vial_config = VialConfig::new(VIAL_KEYBOARD_ID, VIAL_KEYBOARD_DEF, UNLOCK_KEYS);
    let ble_battery_config = BleBatteryConfig::new(Some(is_charging_pin), true, None, false);
    let storage_config = StorageConfig {
        start_addr: 0xA0000, // FIXME: use 0x70000 after we can build without softdevice controller
        num_sectors: 6,
        ..Default::default()
    };
    let rmk_config = RmkConfig {
        usb_config: keyboard_usb_config,
        vial_config,
        ble_battery_config,
        storage_config,
        ..Default::default()
    };

    // Initialze keyboard stuffs
    // Initialize the storage and keymap
    let mut default_keymap = keymap::get_default_keymap();
    let behavior_config = BehaviorConfig::default();
    let mut encoder_map = keymap::get_default_encoder_map();
    let (keymap, mut storage) = initialize_encoder_keymap_and_storage(
        &mut default_keymap,
        &mut encoder_map,
        flash,
        &storage_config,
        behavior_config,
    )
    .await;

    // Initialize the matrix and keyboard
    let debouncer = DefaultDebouncer::<ROW, COL>::new();
    let mut matrix = Matrix::<_, _, _, ROW, COL>::new(input_pins, output_pins, debouncer);
    // let mut matrix = TestMatrix::<ROW, COL>::new();
    let mut keyboard = Keyboard::new(&keymap);

    // Initialize the encoder
    let pin_a = Input::new(p.P1_06, embassy_nrf::gpio::Pull::None);
    let pin_b = Input::new(p.P1_04, embassy_nrf::gpio::Pull::None);
    let mut encoder = RotaryEncoder::with_phase(pin_a, pin_b, DefaultPhase, 0);

    let mut adc_device = NrfAdc::new(
        saadc,
        [AnalogEventType::Battery],
        embassy_time::Duration::from_secs(12),
        None,
    );
    let mut batt_proc = BatteryProcessor::new(2000, 2806, &keymap);

    // Create a battery monitor that updates the display
    // We need to unsafely get a mutable reference to the display manager
    let display_manager_mut = unsafe {
        let ptr = display_manager as *const DisplayManager<NiceViewDisplay> as *mut DisplayManager<NiceViewDisplay>;
        &mut *ptr
    };
    let mut battery_display_updater = BatteryDisplayUpdater::<ROW, COL, 8, 2>::new(display_manager_mut, &keymap);

    join4(
        run_devices! (
            (matrix, encoder, adc_device) => EVENT_CHANNEL,
        ),
        run_processor_chain! {
            EVENT_CHANNEL => [batt_proc, battery_display_updater],
        },
        keyboard.run(), // Keyboard is special
        run_rmk(&keymap, driver, &stack, &mut storage, rmk_config),
    )
    .await;
}

/// Battery display updater that receives battery events and updates the display
struct BatteryDisplayUpdater<
    'a,
    const ROW: usize,
    const COL: usize,
    const NUM_LAYER: usize,
    const NUM_ENCODER: usize = 0,
> {
    display_manager: &'static mut DisplayManager<NiceViewDisplay>,
    keymap: &'a RefCell<KeyMap<'a, ROW, COL, NUM_LAYER, NUM_ENCODER>>,
}

impl<'a, const ROW: usize, const COL: usize, const NUM_LAYER: usize, const NUM_ENCODER: usize>
    BatteryDisplayUpdater<'a, ROW, COL, NUM_LAYER, NUM_ENCODER>
{
    fn new(
        display_manager: &'static mut DisplayManager<NiceViewDisplay>,
        keymap: &'a RefCell<KeyMap<'a, ROW, COL, NUM_LAYER, NUM_ENCODER>>,
    ) -> Self {
        Self {
            display_manager,
            keymap,
        }
    }
}

impl<'a, const ROW: usize, const COL: usize, const NUM_LAYER: usize, const NUM_ENCODER: usize>
    rmk::input_device::InputProcessor<'a, ROW, COL, NUM_LAYER, NUM_ENCODER>
    for BatteryDisplayUpdater<'a, ROW, COL, NUM_LAYER, NUM_ENCODER>
{
    async fn process(&mut self, event: rmk::event::Event) -> rmk::input_device::ProcessResult {
        use rmk::event::Event;
        use rmk::input_device::ProcessResult;

        match event {
            Event::Battery(percentage) => {
                // Convert u16 percentage (0-10000) to u8 (0-100)
                let percentage_u8 = (percentage / 100).min(100) as u8;
                // Update battery percentage on display
                let _ = self.display_manager.update_battery(percentage_u8, false).await;
                // Show battery bar image based on percentage
                let battery_bar = get_battery_bar(percentage_u8);
                let _ = self.display_manager.show_image(battery_bar).await;
            }
            Event::ChargingState(is_charging) => {
                // Get current battery level from keymap state if available
                // For now, just update charging state with last known battery
                if let Some(battery) = self.display_manager.get_battery_status() {
                    let _ = self
                        .display_manager
                        .update_battery(battery.percentage, is_charging)
                        .await;

                    // Show charging icon when charging
                    if is_charging {
                        let _ = self.display_manager.show_image(&BATTERY_CHARGING).await;
                    } else {
                        let _ = self.display_manager.clear_image().await;
                    }
                }
            }
            _ => {}
        }

        // Continue processing the event
        ProcessResult::Continue(event)
    }

    fn get_keymap(&self) -> &RefCell<KeyMap<'a, ROW, COL, NUM_LAYER, NUM_ENCODER>> {
        self.keymap
    }
}
