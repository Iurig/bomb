use esp_idf_svc::hal::{self, delay::FreeRtos, gpio::PinDriver, peripherals::Peripherals};

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    let p = Peripherals::take()?;
    let mut led = PinDriver::output(p.pins.gpio2)?;

    loop {
        led.toggle()?;
        log::info!("blink");
        FreeRtos::delay_ms(500);
    }
}
