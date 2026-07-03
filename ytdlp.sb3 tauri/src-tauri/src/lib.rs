use std::process::Command;
use tauri::Manager;
use std::os::windows::process::CommandExt;
use std::sync::{Arc, Mutex};

const CREATE_NO_WINDOW: u32 = 0x08000000;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // MAGIA PORTABLE: Forzamos a que busque la carpeta 'resources' pegada al .exe en la carpeta temporal
            let exe_dir = std::env::current_exe().unwrap().parent().unwrap().to_path_buf();
            let resource_path = exe_dir.join("resources").join("backend");
            
            let bun_exe = resource_path.join("bun.exe");
            let server_js = resource_path.join("server.js");

            let child = Command::new(&bun_exe)
                .arg(&server_js)
                .current_dir(&resource_path)
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
                .expect("Fallo al iniciar el backend de Bun");

            let child_arc = Arc::new(Mutex::new(child));
            let child_clone = Arc::clone(&child_arc);

            let main_window = app.get_webview_window("main").unwrap();
            main_window.on_window_event(move |event| {
                if let tauri::WindowEvent::Destroyed = event {
                    if let Ok(mut guard) = child_clone.lock() {
                        let _ = guard.kill();
                    }
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}