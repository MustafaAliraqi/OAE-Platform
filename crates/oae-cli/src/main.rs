#![forbid(unsafe_code)]

use std::error::Error;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

use clap::{Parser, Subcommand};
use oae_core::{OperationKind, SafetyContext, VehicleIdentity};
use oae_firmware::{diff_images, parse_intel_hex};
use oae_plugin_api::PluginManifest;
use oae_simulator::VirtualEcu;
use oae_uds::{UdsRequest, UdsResponse};
use oae_vehicle_db::VehicleProfile;

#[derive(Debug, Parser)]
#[command(
    name = "oae",
    version,
    about = "Open Automotive Engineering Platform tools"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Print platform and implementation status.
    About,
    /// Query the built-in virtual ECU for its synthetic VIN-shaped payload (DID F190).
    SimulateVin,
    /// Show the default-deny programming policy.
    SafetyCheck,
    /// Validate a versioned vehicle/ECU profile JSON file.
    ValidateVehicleProfile {
        #[arg(value_name = "PATH")]
        path: PathBuf,
    },
    /// Validate a plugin manifest JSON file and its requested permissions.
    ValidatePluginManifest {
        #[arg(value_name = "PATH")]
        path: PathBuf,
    },
    /// Inspect an Intel HEX file without modifying it.
    InspectIntelHex {
        #[arg(value_name = "PATH")]
        path: PathBuf,
    },
    /// Compare two binary files and print contiguous changed regions.
    DiffBinary {
        #[arg(value_name = "BEFORE")]
        before: PathBuf,
        #[arg(value_name = "AFTER")]
        after: PathBuf,
    },
}

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error}");
        std::process::exit(2);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();

    match cli.command {
        Some(command) => run_command(command),
        None => interactive_menu(),
    }
}

fn interactive_menu() -> Result<(), Box<dyn Error>> {
    loop {
        println!();
        println!("==============================================");
        println!("       OAE - Automotive Engineering Platform");
        println!("==============================================");
        println!("  1. About this platform");
        println!("  2. Run virtual ECU VIN simulation");
        println!("  3. Check programming safety policy");
        println!("  4. Validate a vehicle profile");
        println!("  5. Validate a plugin manifest");
        println!("  6. Inspect an Intel HEX file");
        println!("  7. Compare two binary files");
        println!("  0. Exit");
        print!("Select an option: ");
        io::stdout().flush()?;

        let mut choice = String::new();
        if io::stdin().read_line(&mut choice)? == 0 {
            break;
        }

        match choice.trim() {
            "1" => run_command(Command::About)?,
            "2" => run_command(Command::SimulateVin)?,
            "3" => run_command(Command::SafetyCheck)?,
            "4" => {
                if let Some(path) = prompt_path("Vehicle profile JSON path")? {
                    run_command(Command::ValidateVehicleProfile { path })?;
                }
            }
            "5" => {
                if let Some(path) = prompt_path("Plugin manifest JSON path")? {
                    run_command(Command::ValidatePluginManifest { path })?;
                }
            }
            "6" => {
                if let Some(path) = prompt_path("Intel HEX file path")? {
                    run_command(Command::InspectIntelHex { path })?;
                }
            }
            "7" => {
                let before = prompt_path("Original binary file path")?;
                let after = if before.is_some() {
                    prompt_path("New binary file path")?
                } else {
                    None
                };

                if let (Some(before), Some(after)) = (before, after) {
                    run_command(Command::DiffBinary { before, after })?;
                }
            }
            "0" => break,
            _ => println!("Unknown option. Choose a number from the menu."),
        }
    }

    println!("OAE Platform closed.");
    Ok(())
}

fn prompt_path(prompt: &str) -> Result<Option<PathBuf>, Box<dyn Error>> {
    print!("{prompt}: ");
    io::stdout().flush()?;

    let mut input = String::new();
    if io::stdin().read_line(&mut input)? == 0 {
        return Ok(None);
    }

    let value = input.trim().trim_matches('"').trim();
    if value.is_empty() {
        return Ok(None);
    }

    Ok(Some(PathBuf::from(value)))
}

fn run_command(command: Command) -> Result<(), Box<dyn Error>> {
    match command {
        Command::About => {
            println!("OAE Platform 0.1.0");
            println!("Status: experimental foundation");
            println!("Physical VCI support: not implemented");
            println!("Physical ECU programming: not implemented");
        }
        Command::SimulateVin => {
            let mut ecu = VirtualEcu::default();
            let request = UdsRequest::ReadDataByIdentifier { did: 0xF190 };
            let response = ecu.handle(&request);
            match UdsResponse::ensure_for(&request, response)? {
                UdsResponse::Positive { payload, .. } if payload.len() >= 2 => {
                    let vin = String::from_utf8_lossy(&payload[2..]);
                    VehicleIdentity::validate_vin(&vin)?;
                    println!("Synthetic virtual ECU VIN-shaped payload: {vin}");
                }
                other => return Err(format!("unexpected simulator response: {other:?}").into()),
            }
        }
        Command::SafetyCheck => {
            let decision = SafetyContext::default().evaluate(OperationKind::Programming);
            println!("Programming allowed: {}", decision.allowed);
            for reason in decision.reasons {
                println!("- {reason}");
            }
        }
        Command::ValidateVehicleProfile { path } => {
            let input = fs::read_to_string(&path)?;
            let profile = VehicleProfile::from_json(&input)?;
            println!(
                "Valid vehicle profile: {} ({}, {} ECUs)",
                profile.profile_id,
                profile.model,
                profile.ecu_profiles.len()
            );
        }
        Command::ValidatePluginManifest { path } => {
            let input = fs::read_to_string(&path)?;
            let manifest = PluginManifest::from_json(&input)?;
            println!(
                "Valid plugin manifest: {} v{} ({:?})",
                manifest.id, manifest.version, manifest.kind
            );
        }
        Command::InspectIntelHex { path } => {
            let input = fs::read_to_string(&path)?;
            let image = parse_intel_hex(&input)?;
            println!(
                "Intel HEX records decoded into {} data bytes",
                image.data.len()
            );
            if let (Some(first), Some(last)) =
                (image.data.keys().next(), image.data.keys().next_back())
            {
                println!("Address range: 0x{first:08X}..=0x{last:08X}");
            }
            if let Some(start) = image.start_address {
                println!("Start address: 0x{start:08X}");
            }
        }
        Command::DiffBinary { before, after } => {
            let before_data = fs::read(before)?;
            let after_data = fs::read(after)?;
            let ranges = diff_images(&before_data, &after_data);
            println!("Changed regions: {}", ranges.len());
            for range in ranges {
                println!(
                    "0x{:08X}..0x{:08X}  before=[{}] after=[{}]",
                    range.start,
                    range.end,
                    format_hex(&range.before),
                    format_hex(&range.after)
                );
            }
        }
    }

    Ok(())
}

fn format_hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}
