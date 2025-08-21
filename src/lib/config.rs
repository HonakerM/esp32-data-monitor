use serde::Deserialize;
use toml;

include!(concat!(env!("OUT_DIR"), "/generated_confg.rs"));

use crate::lib::wifi::WifiConfig;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub wifi: WifiConfig,
}

pub fn get_config() -> Config {
    let mut config: Config =
        toml::from_str(CONFIG_CONSTANT).expect("Failed to parse default_config.toml");
    config
}
