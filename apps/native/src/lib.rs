#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[tauri::command]
fn dispatch_api(input: String) -> Result<String, String> {
    oae_app_api::dispatch_json(&input).map_err(|error| error.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![dispatch_api])
        .run(tauri::generate_context!())
        .expect("failed to run OAE native application");
}
