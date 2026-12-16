use oae_core::{OperationKind, SafetyContext, VehicleIdentity};
use oae_firmware::{diff_images, parse_intel_hex};
use oae_plugin_api::PluginManifest;
use oae_simulator::VirtualEcu;
use oae_uds::{UdsRequest, UdsResponse};
use oae_vehicle_db::VehicleProfile;

type Out = Result<String, String>;

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

#[tauri::command]
fn about() -> Out {
    Ok("OAE Platform 0.1.0\nStatus: experimental\nPhysical VCI: not implemented\nECU programming: not implemented".into())
}

#[tauri::command]
fn simulate_vin() -> Out {
    let request = UdsRequest::ReadDataByIdentifier { did: 0xF190 };
    let response = VirtualEcu::default().handle(&request);
    match UdsResponse::ensure_for(&request, response).map_err(err)? {
        UdsResponse::Positive { payload, .. } if payload.len() >= 2 => {
            let vin = String::from_utf8_lossy(&payload[2..]).into_owned();
            VehicleIdentity::validate_vin(&vin).map_err(err)?;
            Ok(format!("Synthetic VIN from virtual ECU: {vin}"))
        }
        other => Err(format!("unexpected response: {other:?}")),
    }
}

#[tauri::command]
fn safety_check() -> Out {
    let d = SafetyContext::default().evaluate(OperationKind::Programming);
    Ok(format!("Programming allowed: {}\n- {}", d.allowed, d.reasons.join("\n- ")))
}

#[tauri::command]
fn validate_profile(text: String) -> Out {
    let p = VehicleProfile::from_json(&text).map_err(err)?;
    Ok(format!("Valid profile: {} ({}, {} ECUs)", p.profile_id, p.model, p.ecu_profiles.len()))
}

#[tauri::command]
fn validate_plugin(text: String) -> Out {
    let m = PluginManifest::from_json(&text).map_err(err)?;
    Ok(format!("Valid manifest: {} v{} ({:?})", m.id, m.version, m.kind))
}

#[tauri::command]
fn inspect_hex(text: String) -> Out {
    let image = parse_intel_hex(&text).map_err(err)?;
    let mut out = format!("Data bytes: {}", image.data.len());
    if let (Some(a), Some(b)) = (image.data.keys().next(), image.data.keys().next_back()) {
        out += &format!("\nRange: 0x{a:08X}..=0x{b:08X}");
    }
    if let Some(s) = image.start_address {
        out += &format!("\nStart address: 0x{s:08X}");
    }
    Ok(out)
}

#[tauri::command]
fn diff_bin(before: Vec<u8>, after: Vec<u8>) -> Out {
    let ranges = diff_images(&before, &after);
    let mut out = format!("Changed regions: {}", ranges.len());
    for r in ranges.iter().take(100) {
        out += &format!(
            "\n0x{:08X}..0x{:08X}  before={:02X?} after={:02X?}",
            r.start,
            r.end,
            &r.before[..r.before.len().min(16)],
            &r.after[..r.after.len().min(16)]
        );
    }
    Ok(out)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            about,
            simulate_vin,
            safety_check,
            validate_profile,
            validate_plugin,
            inspect_hex,
            diff_bin
        ])
        .run(tauri::generate_context!())
        .expect("failed to run OAE Platform");
}
