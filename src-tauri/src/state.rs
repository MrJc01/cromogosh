use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PetStatus {
    Idle,
    Eating,
    Growing,
    Sick,
    Dead,
}

impl Default for PetStatus {
    fn default() -> Self {
        PetStatus::Idle
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HealthStatus {
    Ok,
    Warning,
    Critical,
    Down,
}

impl Default for HealthStatus {
    fn default() -> Self {
        HealthStatus::Ok
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceHealth {
    pub name: String,
    pub url: String,
    pub icon: String,
    pub status: HealthStatus,
    pub latency_ms: u64,
    pub last_check: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PetState {
    pub xp: u64,
    pub level: u32,
    pub status: PetStatus,
    pub total_uptime_secs: u64,
    pub total_feeds: u64,
    pub services: Vec<ServiceHealth>,
    pub last_updated: u64,
}

impl Default for PetState {
    fn default() -> Self {
        Self {
            xp: 0,
            level: 1,
            status: PetStatus::Idle,
            total_uptime_secs: 0,
            total_feeds: 0,
            services: vec![],
            last_updated: now(),
        }
    }
}

pub struct PetStateManager {
    pub state: PetState,
}

impl PetStateManager {
    pub fn load_or_default() -> Self {
        let path = state_path();
        let state = if path.exists() {
            match fs::read_to_string(&path) {
                Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
                Err(_) => PetState::default(),
            }
        } else {
            PetState::default()
        };

        Self { state }
    }

    pub fn save(&self) {
        let path = state_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).ok();
        }
        if let Ok(json) = serde_json::to_string_pretty(&self.state) {
            fs::write(&path, json).ok();
        }
    }

    /// Alimenta o pet (extensão detectou interação)
    pub fn feed(&mut self, domain: &str) {
        self.state.xp += 1;
        self.state.total_feeds += 1;
        self.state.status = PetStatus::Eating;
        self.state.last_updated = now();
        self.check_level_up();
        self.save();
        println!("[Pet] 😋 Alimentado! Domain: {} | XP: {} | Level: {}", domain, self.state.xp, self.state.level);
    }

    /// Atualiza o status de saúde de um serviço
    pub fn update_service_health(&mut self, name: &str, url: &str, icon: &str, status: HealthStatus, latency_ms: u64) {
        let timestamp = now();

        // Atualiza ou insere o serviço
        if let Some(svc) = self.state.services.iter_mut().find(|s| s.url == url) {
            svc.status = status;
            svc.latency_ms = latency_ms;
            svc.last_check = timestamp;
        } else {
            self.state.services.push(ServiceHealth {
                name: name.to_string(),
                url: url.to_string(),
                icon: icon.to_string(),
                status,
                latency_ms,
                last_check: timestamp,
            });
        }

        // Atualiza status do pet baseado na saúde geral
        self.state.status = self.calculate_pet_status();
        self.state.last_updated = timestamp;

        // XP por uptime
        if status == HealthStatus::Ok {
            self.state.xp += 1;
            self.state.total_uptime_secs += 60; // ~1 min por check
        }

        self.check_level_up();
        self.save();
    }

    fn calculate_pet_status(&self) -> PetStatus {
        if self.state.services.is_empty() {
            return PetStatus::Idle;
        }

        let has_down = self.state.services.iter().any(|s| s.status == HealthStatus::Down);
        let has_critical = self.state.services.iter().any(|s| s.status == HealthStatus::Critical);
        let has_warning = self.state.services.iter().any(|s| s.status == HealthStatus::Warning);

        if has_down {
            PetStatus::Dead
        } else if has_critical {
            PetStatus::Sick
        } else if has_warning {
            PetStatus::Sick
        } else if self.state.level >= 3 {
            PetStatus::Growing
        } else {
            PetStatus::Idle
        }
    }

    fn check_level_up(&mut self) {
        let new_level = match self.state.xp {
            0..=99 => 1,      // Ovo
            100..=499 => 2,   // Filhote
            500..=1999 => 3,  // Adulto
            _ => 4,           // Lendário
        };

        if new_level > self.state.level {
            self.state.level = new_level;
            println!("[Pet] 🎉 Level Up! Agora é nível {}", new_level);
        }
    }
}

fn state_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("crom-pet")
        .join("state.json")
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
