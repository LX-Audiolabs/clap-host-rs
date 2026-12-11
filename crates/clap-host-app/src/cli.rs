//! Hand-rolled CLI parser — no CLI library (parity with aura-host, YAGNI).

use std::path::PathBuf;

pub const USAGE: &str = "usage: clap-host-rs [--pick | --scan | --plugin <path.clap> [--id <clap-id>] \
                         [--list-params] [--list-presets] \
                         [--pull-preset <key> --out <file>] [--set <id>=<val>]... \
                         [--load-state <file>] [--save-state <file>] \
                         [--load-preset <file>] \
                         [--play | --gui [--output-device <name>] [--input-device <name>] \
                         [--sample-rate <hz>] [--buffer-size <frames>]] \
                         [--list-midi] [--midi-in <name>]] [--list-devices]";

// A CLI flag struct is exactly the case this lint doesn't help — each bool
// is an independent switch, not related state that wants an enum.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Default)]
pub struct Args {
    pub plugin_path: Option<String>,
    pub plugin_id: Option<String>,
    pub scan: bool,
    pub play: bool,
    pub pick: bool,
    pub gui: bool,
    pub output_device: Option<String>,
    pub input_device: Option<String>,
    pub list_devices: bool,
    pub list_params: bool,
    pub list_presets: bool,
    pub pull_preset: Option<String>,
    pub pull_out: Option<PathBuf>,
    pub load_state: Option<PathBuf>,
    pub load_preset: Option<PathBuf>,
    pub save_state: Option<PathBuf>,
    pub sets: Vec<(u32, f64)>,
    pub list_midi: bool,
    pub midi_in: Option<String>,
    pub sample_rate: Option<u32>,
    pub buffer_size: Option<u32>,
}

pub fn parse_args() -> Args {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.is_empty() {
        // Bare `clap-host-rs` opens the interactive plugin picker; main
        // falls back to usage+exit when stdin is not a TTY.
        return Args {
            pick: true,
            ..Args::default()
        };
    }

    let mut a = Args::default();
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--version" | "-V" => {
                let version = clap_host_core::clap_sys::version::CLAP_VERSION;
                println!(
                    "clap-host-rs {} (CLAP {}.{}.{})",
                    env!("CARGO_PKG_VERSION"),
                    version.major,
                    version.minor,
                    version.revision
                );
                std::process::exit(0);
            }
            "--help" | "-h" => {
                println!(
                    "{USAGE}\n\n--version, -V    Show application and CLAP versions\n--help, -h       Show this help"
                );
                std::process::exit(0);
            }
            "--plugin" => {
                i += 1;
                a.plugin_path = argv.get(i).cloned();
            }
            "--id" => {
                i += 1;
                a.plugin_id = argv.get(i).cloned();
            }
            "--output-device" => {
                i += 1;
                a.output_device = argv.get(i).cloned();
            }
            "--input-device" => {
                i += 1;
                a.input_device = argv.get(i).cloned();
            }
            "--midi-in" => {
                i += 1;
                a.midi_in = argv.get(i).cloned();
            }
            "--sample-rate" => {
                i += 1;
                a.sample_rate = argv.get(i).and_then(|s| s.parse().ok());
            }
            "--buffer-size" => {
                i += 1;
                a.buffer_size = argv.get(i).and_then(|s| s.parse().ok());
            }
            "--set" => {
                i += 1;
                if let Some(kv) = argv.get(i).and_then(|s| parse_set(s)) {
                    a.sets.push(kv);
                } else {
                    eprintln!(
                        "error: --set wants <param_id>=<value>, got {:?}",
                        argv.get(i)
                    );
                    std::process::exit(1);
                }
            }
            "--pull-preset" => {
                i += 1;
                a.pull_preset = argv.get(i).cloned();
            }
            "--out" => {
                i += 1;
                a.pull_out = argv.get(i).map(PathBuf::from);
            }
            "--load-state" => {
                i += 1;
                a.load_state = argv.get(i).map(PathBuf::from);
            }
            "--load-preset" => {
                i += 1;
                a.load_preset = argv.get(i).map(PathBuf::from);
            }
            "--save-state" => {
                i += 1;
                a.save_state = argv.get(i).map(PathBuf::from);
            }
            "--list-params" => a.list_params = true,
            "--scan" => a.scan = true,
            "--pick" => a.pick = true,
            "--list-presets" => a.list_presets = true,
            "--play" => a.play = true,
            "--gui" => a.gui = true,
            "--list-devices" => a.list_devices = true,
            "--list-midi" => a.list_midi = true,
            arg => eprintln!("warn: unknown arg {arg}"),
        }
        i += 1;
    }
    a
}

/// `"3=0.5"` → `(3, 0.5)`.
fn parse_set(s: &str) -> Option<(u32, f64)> {
    let (id, val) = s.split_once('=')?;
    Some((id.trim().parse().ok()?, val.trim().parse().ok()?))
}
