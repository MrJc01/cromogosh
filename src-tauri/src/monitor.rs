use crate::config::AppConfig;
use crate::state::{HealthStatus, PetStateManager};
use std::sync::Arc;
use std::time::Instant;
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex;
use tokio::time::{sleep, Duration};

/// Loop principal de monitoramento — roda indefinidamente
pub async fn start_monitoring(
    app: AppHandle,
    state: Arc<Mutex<PetStateManager>>,
    config: AppConfig,
) {
    println!("[Monitor] 🩺 Iniciando health checks para {} serviço(s)...", config.pets.len());

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .unwrap_or_default();

    loop {
        for pet_cfg in &config.pets {
            let start = Instant::now();
            let result = client.get(&pet_cfg.url).send().await;
            let elapsed = start.elapsed().as_millis() as u64;

            let health = match result {
                Ok(resp) => {
                    let status_code = resp.status().as_u16();
                    if status_code >= 200 && status_code < 300 {
                        if elapsed < 200 {
                            HealthStatus::Ok
                        } else if elapsed < 500 {
                            HealthStatus::Warning
                        } else {
                            HealthStatus::Critical
                        }
                    } else if status_code >= 500 {
                        HealthStatus::Down
                    } else {
                        HealthStatus::Warning
                    }
                }
                Err(e) => {
                    eprintln!("[Monitor] ❌ {} falhou: {}", pet_cfg.name, e);
                    HealthStatus::Down
                }
            };

            let status_str = match health {
                HealthStatus::Ok => "ok",
                HealthStatus::Warning => "warning",
                HealthStatus::Critical => "critical",
                HealthStatus::Down => "down",
            };

            println!(
                "[Monitor] {} {} — {} ({}ms)",
                pet_cfg.icon, pet_cfg.name, status_str, elapsed
            );

            // Atualiza o state
            {
                let mut sm = state.lock().await;
                sm.update_service_health(
                    &pet_cfg.name,
                    &pet_cfg.url,
                    &pet_cfg.icon,
                    health,
                    elapsed,
                );

                // Emite evento para o frontend
                let payload = serde_json::json!({
                    "service": pet_cfg.name,
                    "icon": pet_cfg.icon,
                    "status": status_str,
                    "latency": elapsed,
                    "petStatus": format!("{:?}", sm.state.status).to_lowercase(),
                    "xp": sm.state.xp,
                    "level": sm.state.level,
                });

                if let Err(e) = app.emit("status-update", &payload) {
                    eprintln!("[Monitor] Erro ao emitir evento: {}", e);
                }
            }
        }

        // Aguarda o menor intervalo configurado
        let min_interval = config
            .pets
            .iter()
            .map(|p| p.interval_secs)
            .min()
            .unwrap_or(60);

        sleep(Duration::from_secs(min_interval)).await;
    }
}
