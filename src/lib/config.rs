use crate::lib::wifi::WifiConfig;

#[derive(Debug)]
pub struct AppConfig<'a> {
    pub wifi: WifiConfig<'a>,
}

/// This configuration is picked up at compile time by `build.rs` from the
/// file `cfg.toml`.
#[toml_cfg::toml_config]
pub struct Config {
    #[default("GUEST")]
    wifi_ssid: &'static str,
    #[default("")]
    wifi_password: &'static str,
}

pub fn get_config<'a>() -> AppConfig<'a> {
    AppConfig {
        wifi: WifiConfig {
            ssid: CONFIG.wifi_ssid,
            password: CONFIG.wifi_password,
        },
    }
}
