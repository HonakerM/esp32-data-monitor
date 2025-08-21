use std::{env, fs::File, io::Write, path::PathBuf};

fn main() {
    // create a generated constants file
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
    let dest_path = out_dir.join("generated_confg.rs");
    let mut file = File::create(&dest_path).expect("Failed to create file");

    let config_const = include_str!("cfg.toml");
    writeln!(
        file,
        "pub const CONFIG_CONSTANT: &str = r#\"{}\"#;",
        config_const
    )
    .expect("Failed to write constant");

    // Inform Cargo to re-run the build script if this environment variable changes
    println!("cargo:rerun-if-env-changed=MY_CUSTOM_ENV_VAR");

    embuild::espidf::sysenv::output();
}
