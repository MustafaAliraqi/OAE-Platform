#![forbid(unsafe_code)]

use std::error::Error;
use std::fs;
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
    command: Command,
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
