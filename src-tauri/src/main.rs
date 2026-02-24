mod config;
mod monitor;
mod server;
mod state;

use state::PetStateManager;
use std::sync::Arc;
use tokio::sync::Mutex;

#[cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
fn main() {
    let state_manager = Arc::new(Mutex::new(PetStateManager::load_or_default()));

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(state_manager.clone())
        .setup(move |app| {
            let app_handle = app.handle().clone();

            // Carrega a configuração dos serviços
            let cfg = config::load_config();
            println!(
                "[Crom-Pet] Configuração carregada: {} serviço(s)",
                cfg.pets.len()
            );

            // Spawna um thread dedicado para rodar as tasks async
            let monitor_handle = app_handle.clone();
            let monitor_sm = state_manager.clone();
            let monitor_cfg = cfg.clone();

            let server_handle = app_handle.clone();
            let server_sm = state_manager.clone();

            std::thread::spawn(move || {
                let rt = tokio::runtime::Runtime::new()
                    .expect("Falha ao criar runtime tokio");

                rt.block_on(async {
                    // Inicia o Health Monitor
                    let m_handle = monitor_handle.clone();
                    let m_sm = monitor_sm.clone();
                    let m_cfg = monitor_cfg.clone();
                    tokio::spawn(async move {
                        monitor::start_monitoring(m_handle, m_sm, m_cfg).await;
                    });

                    // Inicia o servidor HTTP local (porta 13370)
                    tokio::spawn(async move {
                        server::start_server(server_handle, server_sm).await;
                    });

                    // Manter o runtime vivo
                    loop {
                        tokio::time::sleep(tokio::time::Duration::from_secs(3600)).await;
                    }
                });
            });

            println!("[Crom-Pet] 🐾 Iniciado com sucesso!");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![get_pet_state, get_config])
        .run(tauri::generate_context!())
        .expect("Erro ao iniciar o Crom-Pet");
}

#[tauri::command]
async fn get_pet_state(
    state: tauri::State<'_, Arc<Mutex<PetStateManager>>>,
) -> Result<serde_json::Value, String> {
    let sm = state.lock().await;
    serde_json::to_value(&sm.state).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_config() -> Result<serde_json::Value, String> {
    let cfg = config::load_config();
    serde_json::to_value(&cfg).map_err(|e| e.to_string())
}
