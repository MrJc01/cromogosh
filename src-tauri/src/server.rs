use crate::state::PetStateManager;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::Arc;
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex;

const PORT: u16 = 13370;

/// Servidor HTTP minimalista na porta 13370 para receber pings da extensão
pub async fn start_server(app: AppHandle, state: Arc<Mutex<PetStateManager>>) {
    let addr = format!("127.0.0.1:{}", PORT);

    let listener = match TcpListener::bind(&addr) {
        Ok(l) => {
            println!("[Server] 🌐 Escutando em http://{}", addr);
            l
        }
        Err(e) => {
            eprintln!("[Server] ❌ Falha ao iniciar servidor: {}", e);
            return;
        }
    };

    // Rodar I/O bloqueante em thread dedicada
    let handle = tokio::task::spawn_blocking(move || {
        for stream in listener.incoming() {
            match stream {
                Ok(mut stream) => {
                    let app = app.clone();
                    let state = state.clone();

                    // Ler request
                    let mut reader = BufReader::new(stream.try_clone().unwrap());
                    let mut request_line = String::new();
                    reader.read_line(&mut request_line).ok();

                    // Ler headers para pegar Content-Length
                    let mut content_length: usize = 0;
                    loop {
                        let mut header = String::new();
                        reader.read_line(&mut header).ok();
                        if header.trim().is_empty() {
                            break;
                        }
                        if header.to_lowercase().starts_with("content-length:") {
                            if let Ok(len) = header.split(':').nth(1).unwrap_or("0").trim().parse() {
                                content_length = len;
                            }
                        }
                    }

                    // Ler body
                    let mut body = vec![0u8; content_length];
                    if content_length > 0 {
                        std::io::Read::read_exact(&mut reader, &mut body).ok();
                    }
                    let body_str = String::from_utf8_lossy(&body).to_string();

                    // CORS headers
                    let cors = "Access-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: POST, GET, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type\r\n";

                    if request_line.starts_with("OPTIONS") {
                        let response = format!("HTTP/1.1 204 No Content\r\n{cors}Content-Length: 0\r\n\r\n");
                        stream.write_all(response.as_bytes()).ok();
                        continue;
                    }

                    if request_line.starts_with("POST /active") {
                        // Parse domain do body
                        let domain = if let Ok(json) = serde_json::from_str::<serde_json::Value>(&body_str) {
                            json.get("domain")
                                .and_then(|d| d.as_str())
                                .unwrap_or("unknown")
                                .to_string()
                        } else {
                            "unknown".to_string()
                        };

                        // Alimenta o pet
                        let rt = tokio::runtime::Handle::current();
                        rt.block_on(async {
                            let mut sm = state.lock().await;
                            sm.feed(&domain);

                            let payload = serde_json::json!({
                                "domain": domain,
                                "xp": sm.state.xp,
                                "level": sm.state.level,
                                "feeds": sm.state.total_feeds,
                            });

                            app.emit("pet-fed", &payload).ok();
                        });

                        let resp_body = r#"{"ok":true}"#;
                        let response = format!(
                            "HTTP/1.1 200 OK\r\n{cors}Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                            resp_body.len(),
                            resp_body
                        );
                        stream.write_all(response.as_bytes()).ok();
                    } else if request_line.starts_with("GET /status") {
                        let rt = tokio::runtime::Handle::current();
                        let resp_body = rt.block_on(async {
                            let sm = state.lock().await;
                            serde_json::to_string(&sm.state).unwrap_or_else(|_| "{}".to_string())
                        });

                        let response = format!(
                            "HTTP/1.1 200 OK\r\n{cors}Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                            resp_body.len(),
                            resp_body
                        );
                        stream.write_all(response.as_bytes()).ok();
                    } else {
                        let response = format!("HTTP/1.1 404 Not Found\r\n{cors}Content-Length: 0\r\n\r\n");
                        stream.write_all(response.as_bytes()).ok();
                    }
                }
                Err(e) => {
                    eprintln!("[Server] Erro na conexão: {}", e);
                }
            }
        }
    });

    handle.await.ok();
}
