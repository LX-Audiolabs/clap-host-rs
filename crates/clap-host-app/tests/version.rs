#[test]
fn version_is_available_without_devices_or_plugins() {
    for flag in ["--version", "-V"] {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_clap-host-rs"))
            .arg(flag)
            .output()
            .expect("run host");
        assert!(output.status.success());
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(stdout.contains(env!("CARGO_PKG_VERSION")));
        assert!(stdout.contains("CLAP 1.2.10"));
    }
}
