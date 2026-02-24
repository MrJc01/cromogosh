# 🐾 Crom-Pet (Status-Gotchi)

> Um Tamagotchi que monitora a saúde dos seus serviços.

![Status](https://img.shields.io/badge/status-em%20desenvolvimento-yellow)
![Stack](https://img.shields.io/badge/stack-Tauri%20v2%20%2B%20Rust-orange)

## O que é?

**Crom-Pet** é um desktop pet para Linux que vive na sua área de trabalho e reflete em tempo real a saúde dos seus serviços (APIs, sites, microsserviços). Construído com Tauri v2 (Rust + HTML/CSS/JS), consome menos de 50MB de RAM.

## Como funciona?

| O pet... | Quando... |
|---|---|
| 🙂 Fica parado | Serviço online, tudo OK |
| 😋 Come | Você está usando o site (via extensão) |
| 🦖 Cresce | Uptime longo e contínuo |
| 🤢 Fica doente | Latência alta ou warnings |
| 💀 Morre | Serviço fora do ar |

## Stack

- **Tauri v2** — Janela transparente, sem bordas
- **Rust** — Health checks, servidor local, state management
- **HTML/CSS/JS** — UI do pet, animações
- **Extensão Browser** — Detecta navegação e alimenta o pet

## Desenvolvimento

```bash
# Pré-requisitos: Rust, Node.js, Tauri CLI
cargo install tauri-cli

# Rodar em modo dev
cargo tauri dev
```

## Configuração

Edite `~/.config/crom-pet/config.json`:

```json
{
  "pets": [
    {
      "name": "Minha API",
      "url": "https://api.example.com/health",
      "icon": "🚀",
      "interval_secs": 60
    }
  ]
}
```

## Docs

- [Planejamento](docs/PLANNING.md) — Visão do produto e mecânicas
- [Arquitetura](docs/ARCHITECTURE.md) — Stack e diagramas técnicos
- [Checklist](docs/CHECKLIST.md) — Roadmap de execução

## Licença

MIT
