use esp_idf_hal::prelude::*;
use esp_idf_hal::gpio::*;
use esp_idf_hal::delay::Delay;
use esp_idf_sys as _;
use dht11::Dht11;
use std::thread;
use std::time::Duration;
use log::info;

fn main() {
    // patch runtime
    esp_idf_sys::link_patches();

    // Initialize the logger
    esp_idf_svc::log::EspLogger::initialize_default();

    info!("Starting ESP32 DHT11 Monitor...");

    // Access peripherals
    let peripherals = Peripherals::take().unwrap();

    // Configure GPIO4 as input/output open-drain for DHT11
    let pin = PinDriver::input_output(peripherals.pins.gpio4.downgrade()).unwrap();

    // Create a delay instance
    let mut delay = Delay::new(50);

    // Initialize the DHT11 sensor
    let mut dht = Dht11::new(pin);

    loop {
        match dht.perform_measurement(&mut delay) {
            Ok(reading) => {
                info!(
                    "Temperature: {}°C, Humidity: {}%",
                    reading.temperature, reading.humidity
                );
            }
            Err(e) => {
                info!("Failed to read DHT11: {:?}", e);
            }
        }

        // Wait 2 seconds before the next reading
        thread::sleep(Duration::from_secs(2));
    }
}