#![forbid(unsafe_code)]

use clap::{Parser, Subcommand};
use oae_core::{OperationKind, SafetyContext, VehicleIdentity};
use oae_simulator::VirtualEcu;
use oae_uds::{UdsRequest, UdsResponse};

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
    /// Query the built-in virtual ECU for its example VIN DID (F190).
    SimulateVin,
    /// Show the default-deny programming policy.
    SafetyCheck,
}

fn main() {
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
            match UdsResponse::ensure_for(&request, response) {
                Ok(UdsResponse::Positive { payload, .. }) if payload.len() >= 2 => {
                    let vin = String::from_utf8_lossy(&payload[2..]);
                    match VehicleIdentity::validate_vin(&vin) {
                        Ok(()) => println!("Virtual ECU VIN: {vin}"),
                        Err(error) => eprintln!("Simulator returned invalid VIN: {error}"),
                    }
                }
                Ok(other) => println!("Unexpected simulator response: {other:?}"),
                Err(error) => eprintln!("UDS response error: {error}"),
            }
        }
        Command::SafetyCheck => {
            let decision = SafetyContext::default().evaluate(OperationKind::Programming);
            println!("Programming allowed: {}", decision.allowed);
            for reason in decision.reasons {
                println!("- {reason}");
            }
        }
    }
}
