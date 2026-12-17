use tauri::Manager;

#[tauri::command]
fn dispatch_api(input: String) -> Result<String, String> {
    oae_app_api::dispatch_json(&input).map_err(|error| error.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            std::env::set_var("OAE_DATA_DIR", data_dir);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![dispatch_api])
        .run(tauri::generate_context!())
        .expect("failed to run OAE native application");
}
