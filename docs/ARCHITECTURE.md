# 🏗️ Crom-Pet — Arquitetura Técnica

## Stack Tecnológica

| Camada | Tecnologia | Propósito |
|---|---|---|
| **Runtime** | Tauri v2 (Rust) | Janela transparente, IPC, lifecycle |
| **Frontend** | HTML/CSS/JS (Vanilla) | Renderização do pet, animações |
| **HTTP Client** | `reqwest` (Rust) | Health checks dos serviços |
| **Servidor Local** | `axum` ou `tiny_http` | Receber pings da extensão (porta 13370) |
| **Async Runtime** | `tokio` | Agendamento de polling, servidor HTTP |
| **Persistência** | JSON file | Estado do pet, XP, config de serviços |
| **Extensão** | Manifest V3 (Chrome/Firefox) | Detectar navegação e notificar o Tauri |

---

## Diagrama de Módulos

```
┌─────────────────────────────────────────────────┐
│                   TAURI APP                      │
│                                                  │
│  ┌──────────────┐    ┌─────────────────────┐    │
│  │  Frontend     │◄──│  Tauri Events (IPC)  │    │
│  │  (HTML/CSS/JS)│    └─────────┬───────────┘    │
│  │  Pet UI +     │              │                 │
│  │  Animations   │    ┌─────────┴───────────┐    │
│  └──────────────┘    │   Rust Backend        │    │
│                      │                       │    │
│                      │  ┌─────────────────┐  │    │
│                      │  │  monitor.rs     │  │    │
│                      │  │  (Health Engine)│  │    │
│                      │  └─────────────────┘  │    │
│                      │                       │    │
│                      │  ┌─────────────────┐  │    │
│                      │  │  server.rs      │  │    │
│                      │  │  (Local HTTP)   │  │    │
│                      │  └─────────────────┘  │    │
│                      │                       │    │
│                      │  ┌─────────────────┐  │    │
│                      │  │  state.rs       │  │    │
│                      │  │  (Pet State)    │  │    │
│                      │  └─────────────────┘  │    │
│                      └───────────────────────┘    │
└─────────────────────────────────────────────────┘
         ▲                          ▲
         │ WebView                  │ HTTP :13370
         │                          │
    ┌────┴─────┐            ┌───────┴───────┐
    │  System   │            │  Browser Ext  │
    │  Tray     │            │  (Manifest V3)│
    └──────────┘            └───────────────┘
```

---

## Fluxo de Dados

1. **Health Check Loop** (`monitor.rs`)
   - `tokio::spawn` roda a cada 60s
   - Faz `GET` em cada URL cadastrada em `config.json`
   - Calcula latência e classifica: `OK | Warning | Critical | Down`
   - Emite evento Tauri `status-update` para o frontend

2. **Extensão → Servidor Local** (`server.rs`)
   - Extensão detecta domínio ativo via `content_script`
   - Envia `POST http://localhost:13370/active { domain: "..." }`
   - Servidor incrementa XP do pet associado àquele domínio
   - Emite evento Tauri `pet-fed` para o frontend

3. **Frontend reage** (JS)
   - Escuta eventos `status-update` e `pet-fed`
   - Atualiza emoji, cor e animação do pet
   - Gerencia animação de entrada/saída (casinha)

---

## Configuração do Usuário

Arquivo: `~/.config/crom-pet/config.json`

```json
{
  "pets": [
    {
      "name": "Presk API",
      "url": "https://api.presk.com.br/health",
      "icon": "🏥",
      "interval_secs": 60
    },
    {
      "name": "MyShopping",
      "url": "https://myshopping.app/ping",
      "icon": "🛒",
      "interval_secs": 30
    }
  ],
  "position": { "x": 100, "y": 500 },
  "always_on_top": false
}
```

---

## Janela Tauri (Ghost Window)

```json
// tauri.conf.json (seção relevante)
{
  "app": {
    "windows": [
      {
        "label": "pet",
        "title": "Crom-Pet",
        "width": 200,
        "height": 200,
        "transparent": true,
        "decorations": false,
        "alwaysOnTop": false,
        "resizable": false,
        "skipTaskbar": true
      }
    ]
  }
}
```
