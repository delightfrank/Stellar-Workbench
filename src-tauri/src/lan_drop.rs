use serde::Serialize;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, State};

#[derive(Default)]
struct SharedPool {
    token: String,
    text: String,
    files: Vec<String>,
}

#[derive(Clone, Default)]
pub struct LanDropState {
    running: Arc<AtomicBool>,
    pool: Arc<Mutex<SharedPool>>,
    port: Arc<Mutex<u16>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LanDropInfo {
    pub running: bool,
    pub url: String,
    pub ip: String,
    pub port: u16,
    pub token: String,
}

fn detect_lan_ip() -> String {
    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
        if sock.connect("8.8.8.8:80").is_ok() {
            if let Ok(addr) = sock.local_addr() {
                return addr.ip().to_string();
            }
        }
    }
    "127.0.0.1".to_string()
}

fn gen_token() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(123456);
    format!("{:06}", nanos % 1_000_000)
}

fn send_response(stream: &mut TcpStream, status: &str, content_type: &str, body: &[u8]) {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body);
}

fn url_decode(s: &str) -> String {
    let mut out = Vec::new();
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(b) = u8::from_str_radix(hex, 16) {
                    out.push(b);
                    i += 3;
                    continue;
                }
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn query_param(query: &str, key: &str) -> Option<String> {
    for pair in query.split('&') {
        let mut it = pair.splitn(2, '=');
        if it.next() == Some(key) {
            return it.next().map(url_decode);
        }
    }
    None
}

fn mobile_html(token: &str, shared_text: &str, files: &[String]) -> String {
    let mut file_links = String::new();
    for (idx, p) in files.iter().enumerate() {
        let name = Path::new(p)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| p.clone());
        file_links.push_str(&format!(
            "<a class='fbtn' href='/file?t={token}&i={idx}'>⬇ {name}</a>"
        ));
    }
    if file_links.is_empty() {
        file_links.push_str("<div class='empty'>电脑端暂未添加共享文件</div>");
    }

    format!(
        r#"<!doctype html><html lang="zh-CN"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>星空快传</title>
<style>body{{font-family:system-ui;background:#0b1020;color:#eef4ff;margin:0;padding:18px}}h2{{margin:0 0 14px;font-size:18px;color:#8ab4ff}}.card{{background:#141d38;border:1px solid #2b3b68;border-radius:14px;padding:14px;margin-bottom:14px}}textarea,input{{width:100%;box-sizing:border-box;background:#0b1020;color:#fff;border:1px solid #2b3b68;border-radius:8px;padding:10px;font-size:14px}}button,.fbtn{{display:block;width:100%;box-sizing:border-box;margin-top:8px;padding:10px;border:none;border-radius:10px;background:#3b63c9;color:#fff;font-size:14px;text-align:center;text-decoration:none;cursor:pointer}}.empty{{opacity:.6;font-size:13px}}</style></head>
<body><h2>✦ 星空工作台 · 局域网快传</h2>
<div class="card"><strong>电脑共享的文字：</strong><textarea rows="3" readonly>{shared_text}</textarea></div>
<div class="card"><strong>电脑共享的文件：</strong>{file_links}</div>
<div class="card"><strong>发送文字到电脑剪贴板：</strong><textarea id="txt" rows="3" placeholder="输入文字…"></textarea><button onclick="sendTxt()">发送到电脑</button></div>
<div class="card"><strong>上传文件到电脑 Downloads\StellarDrop：</strong><input id="fi" type="file"><button onclick="upFile()">上传文件</button></div>
<script>
async function sendTxt(){{const v=document.getElementById('txt').value;if(!v)return;await fetch('/text?t={token}',{{method:'POST',body:v}});alert('已发送到电脑剪贴板！');}}
async function upFile(){{const f=document.getElementById('fi').files[0];if(!f)return;await fetch('/upload?t={token}&name='+encodeURIComponent(f.name),{{method:'POST',body:f}});alert('上传成功！');}}
</script></body></html>"#
    )
}

fn handle_client(mut stream: TcpStream, state: &LanDropState, app: &AppHandle) {
    let mut buf = vec![0u8; 65536];
    let Ok(n) = stream.read(&mut buf) else {
        return;
    };
    if n == 0 {
        return;
    }

    let req_bytes = &buf[..n];
    let header_end = req_bytes
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .map(|p| p + 4)
        .unwrap_or(n);
    let header_str = String::from_utf8_lossy(&req_bytes[..header_end]);
    let mut lines = header_str.lines();
    let req_line = lines.next().unwrap_or("");
    let mut parts = req_line.split_whitespace();
    let method = parts.next().unwrap_or("GET");
    let full_path = parts.next().unwrap_or("/");

    let content_len: usize = lines
        .find_map(|l| {
            let lower = l.to_ascii_lowercase();
            lower
                .strip_prefix("content-length:")
                .and_then(|v| v.trim().parse::<usize>().ok())
        })
        .unwrap_or(0);

    let mut body = req_bytes[header_end..].to_vec();
    while body.len() < content_len && body.len() < 64 * 1024 * 1024 {
        let mut chunk = vec![0u8; 16384];
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(m) => body.extend_from_slice(&chunk[..m]),
        }
    }

    let (path, query) = full_path.split_once('?').unwrap_or((full_path, ""));
    let expected_token = state
        .pool
        .lock()
        .map(|p| p.token.clone())
        .unwrap_or_default();
    if query_param(query, "t").as_deref() != Some(expected_token.as_str()) {
        send_response(&mut stream, "403 Forbidden", "text/plain; charset=utf-8", b"Invalid token");
        return;
    }

    match (method, path) {
        ("GET", "/") => {
            let (text, files) = state
                .pool
                .lock()
                .map(|p| (p.text.clone(), p.files.clone()))
                .unwrap_or_default();
            let html = mobile_html(&expected_token, &text, &files);
            send_response(&mut stream, "200 OK", "text/html; charset=utf-8", html.as_bytes());
        }
        ("POST", "/text") => {
            let text = String::from_utf8_lossy(&body).to_string();
            let _ = crate::system_info::write_clipboard_text(text.clone());
            let _ = app.emit("stellar://lan-text-received", text);
            send_response(&mut stream, "200 OK", "text/plain", b"OK");
        }
        ("GET", "/file") => {
            let idx = query_param(query, "i")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(usize::MAX);
            let file_path = state
                .pool
                .lock()
                .ok()
                .and_then(|p| p.files.get(idx).cloned());
            if let Some(fp) = file_path {
                if let Ok(bytes) = fs::read(&fp) {
                    let fname = Path::new(&fp)
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| "file.bin".to_string());
                    let header = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Disposition: attachment; filename=\"{fname}\"\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        bytes.len()
                    );
                    let _ = stream.write_all(header.as_bytes());
                    let _ = stream.write_all(&bytes);
                    return;
                }
            }
            send_response(&mut stream, "404 Not Found", "text/plain", b"Not Found");
        }
        ("POST", "/upload") => {
            let raw_name = query_param(query, "name").unwrap_or_else(|| "upload.bin".to_string());
            let safe_name = Path::new(&raw_name)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "upload.bin".to_string());
            let base = dirs::download_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join("StellarDrop");
            let _ = fs::create_dir_all(&base);
            let dest = base.join(&safe_name);
            if fs::write(&dest, &body).is_ok() {
                let _ = app.emit("stellar://lan-file-received", dest.to_string_lossy().to_string());
                send_response(&mut stream, "200 OK", "text/plain", b"OK");
            } else {
                send_response(&mut stream, "500 Internal Server Error", "text/plain", b"Write failed");
            }
        }
        _ => {
            send_response(&mut stream, "404 Not Found", "text/plain", b"Not Found");
        }
    }
}

#[tauri::command]
pub fn lan_drop_start(app: AppHandle, state: State<'_, LanDropState>) -> Result<LanDropInfo, String> {
    let ip = detect_lan_ip();
    if state.running.load(Ordering::SeqCst) {
        let port = state.port.lock().map(|g| *g).unwrap_or(0);
        let token = state.pool.lock().map(|p| p.token.clone()).unwrap_or_default();
        return Ok(LanDropInfo {
            running: true,
            url: format!("http://{ip}:{port}/?t={token}"),
            ip,
            port,
            token,
        });
    }

    let listener = TcpListener::bind("0.0.0.0:0").map_err(|e| format!("绑定端口失败: {e}"))?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let _ = listener.set_nonblocking(true);

    let token = gen_token();
    if let Ok(mut p) = state.pool.lock() {
        p.token = token.clone();
    }
    if let Ok(mut guard) = state.port.lock() {
        *guard = port;
    }
    state.running.store(true, Ordering::SeqCst);

    let cloned_state = state.inner().clone();
    std::thread::spawn(move || {
        while cloned_state.running.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((stream, _)) => {
                    let _ = stream.set_nonblocking(false);
                    handle_client(stream, &cloned_state, &app);
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(std::time::Duration::from_millis(80));
                }
                Err(_) => break,
            }
        }
    });

    Ok(LanDropInfo {
        running: true,
        url: format!("http://{ip}:{port}/?t={token}"),
        ip,
        port,
        token,
    })
}

#[tauri::command]
pub fn lan_drop_stop(state: State<'_, LanDropState>) -> Result<(), String> {
    state.running.store(false, Ordering::SeqCst);
    Ok(())
}

#[tauri::command]
pub fn lan_drop_set_shared(
    state: State<'_, LanDropState>,
    text: String,
    files: Vec<String>,
) -> Result<(), String> {
    if let Ok(mut p) = state.pool.lock() {
        p.text = text;
        p.files = files;
    }
    Ok(())
}
