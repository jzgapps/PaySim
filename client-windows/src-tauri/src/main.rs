#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// Sin comandos Rust: toda la administración es fetch() desde el WebView
// contra la API (CORS `very_permissive`), usando el ADMIN_TOKEN.
fn main() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error al arrancar PaySim Admin");
}
