#[path = "./lib/mod.rs"]
mod lib;

fn main() {
    // It is necessary to call this function once. Otherwise some patches to the runtime
    // implemented by esp-idf-sys might not link properly. See https://github.com/esp-rs/esp-idf-template/issues/71
    esp_idf_svc::sys::link_patches();

    // Bind the log crate to the ESP Logging facilities
    esp_idf_svc::log::EspLogger::initialize_default();

    log::info!("Hello, world!");

    let mut config = lib::config::get_config();
    log::info!("Using WiFi Config: {:?}", config.wifi);

    // try to initialize the WiFi
    // lib::wifi::wifi(
    //     "your_ssid",
    //     "your_password",
    //     esp_idf_svc::hal::peripheral::Peripheral::take().expect("Failed to take peripheral"),
    //     esp_idf_svc::eventloop::EspSystemEventLoop::take().expect("Failed to take system event loop"),
    // )
}
