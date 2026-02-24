use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PetConfig {
    pub name: String,
    pub url: String,
    pub icon: String,
    #[serde(default = "default_interval")]
    pub interval_secs: u64,
}

fn default_interval() -> u64 {
    60
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub pets: Vec<PetConfig>,
    #[serde(default)]
    pub position: Option<Position>,
    #[serde(default = "default_always_on_top")]
    pub always_on_top: bool,
}

fn default_always_on_top() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            pets: vec![
                PetConfig {
                    name: "Example API".to_string(),
                    url: "https://httpbin.org/status/200".to_string(),
                    icon: "🚀".to_string(),
                    interval_secs: 60,
                },
            ],
            position: Some(Position { x: 100, y: 500 }),
            always_on_top: true,
        }
    }
}

/// Retorna o caminho do config: ~/.config/crom-pet/config.json
fn config_path() -> PathBuf {
    let config_dir = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("crom-pet");

    if !config_dir.exists() {
        fs::create_dir_all(&config_dir).ok();
    }

    config_dir.join("config.json")
}

/// Carrega config do disco; cria padrão se não existir
pub fn load_config() -> AppConfig {
    let path = config_path();

    if path.exists() {
        match fs::read_to_string(&path) {
            Ok(content) => {
                match serde_json::from_str::<AppConfig>(&content) {
                    Ok(cfg) => return cfg,
                    Err(e) => {
                        eprintln!("[Config] Erro ao parsear config: {}", e);
                    }
                }
            }
            Err(e) => {
                eprintln!("[Config] Erro ao ler config: {}", e);
            }
        }
    }

    // Cria config padrão
    let default_cfg = AppConfig::default();
    if let Ok(json) = serde_json::to_string_pretty(&default_cfg) {
        fs::write(&path, json).ok();
        println!("[Config] Config padrão criado em: {:?}", path);
    }

    default_cfg
}
