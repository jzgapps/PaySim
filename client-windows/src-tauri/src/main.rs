#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// El WebView descarga el PDF desde la API (fetch con ADMIN_TOKEN) y este
// comando lo guarda en Descargas y lo abre.
#[tauri::command]
fn guardar_pdf(bytes: Vec<u8>) -> Result<String, String> {
    let dir = std::path::PathBuf::from(std::env::var("USERPROFILE").map_err(|e| e.to_string())?).join("Downloads");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let ruta = dir.join(format!("paysim-transacciones-{}.pdf", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e| e.to_string())?.as_secs()));
    std::fs::write(&ruta, bytes).map_err(|e| e.to_string())?;
    let _ = std::process::Command::new("cmd").args(["/C", "start", ""]).arg(&ruta).spawn();
    Ok(ruta.display().to_string())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![guardar_pdf])
        .run(tauri::generate_context!())
        .expect("error al arrancar PaySim Admin");
}
