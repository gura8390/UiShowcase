use eframe::egui;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

pub type ToolReply = Sender<Result<Value, (i64, String)>>;

pub struct McpJob {
    pub name: String,
    pub args: Value,
    pub reply: ToolReply,
}

pub struct McpRuntime {
    pub port: u16,
    pub rx: Receiver<McpJob>,
    pub error: Option<String>,
}

const DEFAULT_PORT: u16 = 48731;

impl McpRuntime {
    pub fn start(ctx: egui::Context) -> Self {
        let desired = std::env::var("UISHOWCASE_MCP_PORT")
            .ok()
            .and_then(|value| value.parse::<u16>().ok())
            .filter(|port| *port > 0)
            .unwrap_or(DEFAULT_PORT);
        let (job_tx, job_rx) = channel::<McpJob>();
        let mut listener: Option<TcpListener> = None;
        for offset in 0..10u32 {
            let port = u32::from(desired) + offset;
            if port > 65_535 {
                break;
            }
            if let Ok(bound) = TcpListener::bind(("127.0.0.1", port as u16)) {
                listener = Some(bound);
                break;
            }
        }
        if listener.is_none() {
            if let Ok(bound) = TcpListener::bind(("127.0.0.1", 0)) {
                listener = Some(bound);
            }
        }
        let Some(listener) = listener else {
            return Self {
                port: 0,
                rx: job_rx,
                error: Some("MCP 本地监听启动失败：127.0.0.1 端口不可用。".to_owned()),
            };
        };
        let port = listener.local_addr().map(|addr| addr.port()).unwrap_or(0);
        thread::spawn(move || {
            for incoming in listener.incoming() {
                match incoming {
                    Ok(stream) => {
                        let tx = job_tx.clone();
                        let ctx = ctx.clone();
                        thread::spawn(move || handle_connection(stream, tx, ctx));
                    }
                    Err(_) => break,
                }
            }
        });
        Self {
            port,
            rx: job_rx,
            error: None,
        }
    }
}

fn tool_names() -> [&'static str; 10] {
    [
        "uishowcase_get_status",
        "uishowcase_list_pages",
        "uishowcase_navigate",
        "uishowcase_get_settings",
        "uishowcase_update_settings",
        "uishowcase_set_autostart",
        "uishowcase_set_chart_demo",
        "uishowcase_open_panel",
        "uishowcase_set_window_visible",
        "uishowcase_quit",
    ]
}

fn tool_definitions() -> Value {
    json!([
        {
            "name": "uishowcase_get_status",
            "description": "读取 UiShowcase 当前运行状态：页面、设置、图表演示状态、弹窗、MCP 端口与自启动状态。",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        },
        {
            "name": "uishowcase_list_pages",
            "description": "列出全部可切换页面及其标识、标题与说明。",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        },
        {
            "name": "uishowcase_navigate",
            "description": "切换 UiShowcase 到指定页面，并立即同步界面状态。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "page": { "type": "string", "enum": ["overview", "charts", "workbench", "controls"], "description": "目标页面标识" }
                },
                "required": ["page"],
                "additionalProperties": false
            }
        },
        {
            "name": "uishowcase_get_settings",
            "description": "读取当前界面设置（主题、密度、强调色、字体、关闭到托盘、自启动最小化）。",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        },
        {
            "name": "uishowcase_update_settings",
            "description": "修改界面设置并持久化保存，界面立即刷新。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "theme_mode": { "type": "string", "enum": ["system", "light", "dark"], "description": "主题模式" },
                    "density_mode": { "type": "string", "enum": ["standard", "compact"], "description": "界面密度" },
                    "accent_preset": { "type": "string", "enum": ["blue", "teal", "indigo", "amber"], "description": "品牌强调色" },
                    "font_choice": { "type": "string", "enum": ["kai", "yahei"], "description": "界面字体" },
                    "sidebar_mode": { "type": "string", "enum": ["full", "compact"], "description": "启动时侧栏形态：full 完整展示，compact 缩略显示" },
                    "close_to_tray": { "type": "boolean", "description": "关闭主窗口时是否隐藏到托盘" },
                    "start_minimized_on_autostart": { "type": "boolean", "description": "登录启动时是否最小化到托盘" }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "uishowcase_set_autostart",
            "description": "启用或停用 Windows 启动文件夹快捷方式开机自启动。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean", "description": "true 启用，false 停用" }
                },
                "required": ["enabled"],
                "additionalProperties": false
            }
        },
        {
            "name": "uishowcase_set_chart_demo",
            "description": "设置统计图演示状态：正常/空/错误、数据表回退以及折线/条形选中项与图例显隐。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "state": { "type": "string", "enum": ["ready", "empty", "error"], "description": "图表数据状态" },
                    "show_table": { "type": "boolean", "description": "是否显示数据表回退视图" },
                    "line_hidden": { "type": "array", "items": { "type": "boolean" }, "minItems": 2, "maxItems": 2, "description": "折线图两个系列是否隐藏" },
                    "line_selected": { "type": ["integer", "null"], "minimum": 0, "maximum": 11, "description": "折线图选中数据点索引，null 清除" },
                    "bar_selected": { "type": ["integer", "null"], "minimum": 0, "maximum": 5, "description": "条形图选中项索引，null 清除" }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "uishowcase_open_panel",
            "description": "打开或关闭 UiShowcase 弹窗：设置、关于、二次确认或全部关闭。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "panel": { "type": "string", "enum": ["none", "settings", "about", "confirm_delete"], "description": "目标弹窗" }
                },
                "required": ["panel"],
                "additionalProperties": false
            }
        },
        {
            "name": "uishowcase_set_window_visible",
            "description": "显示或隐藏 UiShowcase 主窗口（不退出进程）。",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "visible": { "type": "boolean", "description": "true 显示并聚焦，false 隐藏到后台" }
                },
                "required": ["visible"],
                "additionalProperties": false
            }
        },
        {
            "name": "uishowcase_quit",
            "description": "安全退出 UiShowcase，清理托盘图标与服务。",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }
    ])
}

fn find_header_end(buffer: &[u8]) -> Option<usize> {
    buffer
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .map(|position| position + 4)
}

fn send_http(stream: &mut TcpStream, status: &str, body: &str) {
    let body_bytes = body.as_bytes();
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n",
        body_bytes.len()
    );
    let _ = stream.write_all(header.as_bytes());
    if !body_bytes.is_empty() {
        let _ = stream.write_all(body_bytes);
    }
    let _ = stream.flush();
}

fn rpc_error(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

fn tool_text(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_else(|_| "{}".to_owned())
}

fn handle_rpc(message: &Value, job_tx: &Sender<McpJob>, ctx: &egui::Context) -> Option<Value> {
    let Some(id) = message.get("id").cloned() else {
        return None;
    };
    let method = message
        .get("method")
        .and_then(Value::as_str)
        .unwrap_or_default();
    match method {
        "initialize" => Some(json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "protocolVersion": "2025-06-18",
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "UiShowcase", "version": env!("CARGO_PKG_VERSION") },
                "instructions": "本地 UiShowcase 界面展示应用 MCP：可切换页面、读写设置、设置图表演示状态、打开面板并控制窗口。"
            }
        })),
        "ping" => Some(json!({ "jsonrpc": "2.0", "id": id, "result": {} })),
        "tools/list" => Some(json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": { "tools": tool_definitions() }
        })),
        "tools/call" => {
            let params = message.get("params").cloned().unwrap_or_else(|| json!({}));
            let Some(name) = params.get("name").and_then(Value::as_str) else {
                return Some(rpc_error(id, -32602, "tools/call 缺少工具名 name。"));
            };
            if !tool_names().contains(&name) {
                return Some(rpc_error(id, -32602, &format!("未知工具：{name}")));
            }
            let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            let (reply_tx, reply_rx) = channel::<Result<Value, (i64, String)>>();
            let job = McpJob {
                name: name.to_owned(),
                args,
                reply: reply_tx,
            };
            if job_tx.send(job).is_err() {
                return Some(rpc_error(id, -32000, "界面线程不可用，MCP 调用未送达。"));
            }
            ctx.request_repaint();
            let result = match reply_rx.recv_timeout(Duration::from_secs(8)) {
                Ok(result) => result,
                Err(_) => {
                    return Some(rpc_error(id, -32000, "界面线程在 8 秒内未响应 MCP 调用。"));
                }
            };
            let tool_result = match result {
                Ok(payload) => json!({
                    "content": [{ "type": "text", "text": tool_text(&payload) }],
                    "structuredContent": payload,
                    "isError": false
                }),
                Err((code, text)) => json!({
                    "content": [{ "type": "text", "text": text }],
                    "structuredContent": { "error": { "code": code, "message": text } },
                    "isError": true
                }),
            };
            Some(json!({ "jsonrpc": "2.0", "id": id, "result": tool_result }))
        }
        other => Some(rpc_error(id, -32601, &format!("不支持的方法：{other}"))),
    }
}

fn handle_connection(mut stream: TcpStream, job_tx: Sender<McpJob>, ctx: egui::Context) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    let mut buffer = Vec::new();
    let mut chunk = [0u8; 4096];
    let header_end = loop {
        match stream.read(&mut chunk) {
            Ok(0) => return,
            Ok(read) => {
                buffer.extend_from_slice(&chunk[..read]);
                if let Some(position) = find_header_end(&buffer) {
                    break position;
                }
                if buffer.len() > 64 * 1024 {
                    send_http(&mut stream, "431 Request Header Fields Too Large", "{}");
                    return;
                }
            }
            Err(_) => return,
        }
    };
    let header_text = String::from_utf8_lossy(&buffer[..header_end]).to_string();
    let mut lines = header_text.lines();
    let request_line = lines.next().unwrap_or_default();
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or_default();
    let path = parts.next().unwrap_or_default();
    if method != "POST" || path != "/mcp" {
        send_http(&mut stream, "405 Method Not Allowed", r#"{"error":"仅支持 POST /mcp"}"#);
        return;
    }
    let content_length = lines
        .find_map(|line| {
            let (key, value) = line.split_once(':')?;
            if key.trim().eq_ignore_ascii_case("content-length") {
                value.trim().parse::<usize>().ok()
            } else {
                None
            }
        })
        .unwrap_or(0);
    if content_length > 1024 * 1024 {
        send_http(&mut stream, "413 Payload Too Large", "{}");
        return;
    }
    let total = header_end + content_length;
    while buffer.len() < total {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(read) => buffer.extend_from_slice(&chunk[..read]),
            Err(_) => break,
        }
    }
    if buffer.len() < total {
        send_http(&mut stream, "400 Bad Request", r#"{"error":"请求体不完整"}"#);
        return;
    }
    let body = String::from_utf8_lossy(&buffer[header_end..total]).to_string();
    let message: Value = match serde_json::from_str(&body) {
        Ok(value) => value,
        Err(error) => {
            send_http(
                &mut stream,
                "400 Bad Request",
                &rpc_error(Value::Null, -32700, &format!("JSON 解析失败：{error}")).to_string(),
            );
            return;
        }
    };
    match handle_rpc(&message, &job_tx, &ctx) {
        Some(response) => send_http(&mut stream, "200 OK", &response.to_string()),
        None => send_http(&mut stream, "202 Accepted", ""),
    }
}
