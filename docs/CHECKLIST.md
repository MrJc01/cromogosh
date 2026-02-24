# ✅ Crom-Pet — Roadmap de Execução

## Fase 1: Setup & Ghost Window
- [ ] Inicializar projeto Tauri v2
- [ ] Configurar `tauri.conf.json` — transparente, sem bordas, skip taskbar
- [ ] Implementar click-through no Rust (`set_ignore_cursor_events`)
- [ ] Validar que a janela ghost aparece no desktop

## Fase 2: O Coração (Health Engine)
- [ ] Criar `src-tauri/src/monitor.rs` — polling com `reqwest`
- [ ] Implementar leitura de `config.json` com lista de URLs
- [ ] Sistema de eventos Tauri para disparar status ao Frontend
- [ ] Classificação de saúde: OK / Warning / Critical / Down

## Fase 3: A Alma (Pet UI & Interação)
- [ ] Criar componente visual do Pet (quadrado + emoji)
- [ ] State machine visual com 5 estados
- [ ] Animações CSS (correr, tremer, pulsar, encolher)
- [ ] Animação "correr para a casinha"
- [ ] Ícone do serviço no canto do quadrado

## Fase 4: A Fome (Extensão Browser)
- [ ] Criar servidor HTTP interno no Tauri (porta 13370)
- [ ] Endpoint `POST /active` para receber pings
- [ ] Extensão Chrome/Firefox (Manifest V3)
- [ ] Detecção de domínio ativo e notificação ao servidor local
- [ ] Lógica de XP por interação

## Fase 5: Memória (Persistência & Gamificação)
- [ ] Persistir estado em `~/.config/crom-pet/state.json`
- [ ] Sistema de níveis e evolução visual
- [ ] Wallpaper dinâmico (opcional, via `gsettings`)

## Fase 6: Release
- [ ] Benchmark de recursos (< 50MB RAM)
- [ ] Empacotamento `.deb` / AppImage
- [ ] Documentação final + README
