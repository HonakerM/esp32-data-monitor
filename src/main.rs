#[path = "./lib/mod.rs"]
pub mod lib;

use std::{io::Write, net::TcpStream, thread, time::Duration};

use esp_idf_svc::hal::{modem::Modem, prelude::Peripherals};

fn main() {
    // It is necessary to call this function once. Otherwise some patches to the runtime
    // implemented by esp-idf-sys might not link properly. See https://github.com/esp-rs/esp-idf-template/issues/71
    esp_idf_svc::sys::link_patches();

    // Bind the log crate to the ESP Logging facilities
    esp_idf_svc::log::EspLogger::initialize_default();

    log::info!("Hello, world!");

    let config = lib::config::get_config();

    let modem = {
        let peripherals = Peripherals::take().expect("Failed to take peripherals");
        peripherals.modem
    };

    // try to initialize the WiFi
    let _wifi = lib::wifi::wifi(
        &config.wifi,
        modem,
        esp_idf_svc::eventloop::EspSystemEventLoop::take()
            .expect("Failed to take system event loop"),
    )
    .expect("Failed to initialize WiFi");

    let http_server = lib::http::run_http_server().expect("Failed to run HTTP server");

    loop {
        thread::sleep(Duration::from_millis(1000));
    }
}
