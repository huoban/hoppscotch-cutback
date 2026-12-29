//! SSE 协议层：reqwest 流式读取 text/event-stream。
//!
//! Rust 解析 event/data/id/retry 字段，逐事件通过 Tauri event 推送前端；
//! 连接中断时按 retry 字段（默认 3 秒）自动重连，并携带 Last-Event-ID。

use std::collections::HashMap;
use std::time::Duration;

use anyhow::{Context, Result};
use futures_util::StreamExt;
use parking_lot::Mutex;
use tauri::{AppHandle, Emitter};

/// 事件名：SSE 数据事件推送
const 事件名: &str = "sse://event";
/// 事件名：SSE 连接状态推送（已连接 / 错误 / 重连中）
const 状态事件名: &str = "sse://status";
/// 默认重连间隔（毫秒）
const 默认重连毫秒: u64 = 3000;

/// 全局 SSE 流注册表（stream_id -> 后台任务句柄）
static 流表: Mutex<Option<HashMap<String, tokio::task::JoinHandle<()>>>> = Mutex::new(None);

/// 建立 SSE 连接并持续推送事件（后台任务，含自动重连）
///
/// 参数：url、请求头。返回流 ID（用于关闭）。
pub async fn 连接(
    应用: AppHandle,
    url: String,
    请求头: Vec<(String, String)>,
) -> Result<String> {
    let 流id = uuid::Uuid::new_v4().to_string();
    let 应用克隆 = 应用.clone();
    let 流id克隆 = 流id.clone();

    let 任务 = tokio::spawn(async move {
        let mut 状态 = 解析状态::default();
        loop {
            match 尝试连接(&应用克隆, &流id克隆, &url, &请求头, &mut 状态).await {
                Ok(()) => {
                    // 服务器正常关闭连接：按重连间隔等待后重连
                    let _ = 应用克隆.emit(
                        状态事件名,
                        serde_json::json!({ "stream_id": 流id克隆, "state": "重连中" }),
                    );
                }
                Err(错误) => {
                    eprintln!("[SSE] 连接失败（{}）：{}", url, 错误);
                    let _ = 应用克隆.emit(
                        状态事件名,
                        serde_json::json!({ "stream_id": 流id克隆, "state": "错误" }),
                    );
                }
            }
            tokio::time::sleep(Duration::from_millis(状态.重连毫秒)).await;
        }
    });

    let mut 表 = 流表.lock();
    if 表.is_none() {
        *表 = Some(HashMap::new());
    }
    表.as_mut().unwrap().insert(流id.clone(), 任务);
    Ok(流id)
}

/// 关闭 SSE 流：从注册表移除并 abort 后台任务
pub fn 关闭(流id: &str) -> Result<()> {
    let 已移除 = {
        let mut 表连接 = 流表.lock();
        let 表 = 表连接
            .as_mut()
            .ok_or_else(|| anyhow::anyhow!("SSE 流注册表未初始化"))?;
        表.remove(流id)
    };
    match 已移除 {
        Some(任务) => {
            任务.abort();
            Ok(())
        }
        None => anyhow::bail!("SSE 流不存在: {流id}"),
    }
}

/// 单次连接解析状态（跨重连保留 最近事件id 与 重连毫秒）
struct 解析状态 {
    事件名: String,
    数据: Vec<String>,
    事件id: Option<String>,
    待重连: Option<u64>,
    最近事件id: Option<String>,
    重连毫秒: u64,
}

impl Default for 解析状态 {
    fn default() -> Self {
        解析状态 {
            事件名: String::new(),
            数据: Vec::new(),
            事件id: None,
            待重连: None,
            最近事件id: None,
            重连毫秒: 默认重连毫秒,
        }
    }
}

impl 解析状态 {
    /// 每次重新连接前清理未完成的单条事件缓冲
    fn 重置单次连接(&mut self) {
        self.事件名.clear();
        self.数据.clear();
        self.事件id = None;
        self.待重连 = None;
    }
}

/// 单次连接尝试：建立请求、流式解析并逐事件推送
async fn 尝试连接(
    应用: &AppHandle,
    流id: &str,
    url: &str,
    请求头: &[(String, String)],
    状态: &mut 解析状态,
) -> Result<()> {
    状态.重置单次连接();

    let 客户端 = reqwest::Client::builder()
        .timeout(Duration::from_secs(0)) // 流式不设总超时
        .build()
        .context("创建 HTTP 客户端失败")?;

    let mut 构建器 = 客户端.get(url);
    for (键, 值) in 请求头 {
        if let (Ok(键名), Ok(值头)) = (
            reqwest::header::HeaderName::from_bytes(键.as_bytes()),
            reqwest::header::HeaderValue::from_str(值),
        ) {
            构建器 = 构建器.header(键名, 值头);
        }
    }
    if let Some(id) = 状态.最近事件id.as_deref() {
        if let Ok(头值) = reqwest::header::HeaderValue::from_str(id) {
            构建器 = 构建器.header("Last-Event-ID", 头值);
        }
    }
    构建器 = 构建器.header("Accept", "text/event-stream");

    let 响应 = 构建器
        .send()
        .await
        .context("SSE 连接失败（检查 URL 与网络）")?;
    if !响应.status().is_success() {
        anyhow::bail!("SSE 服务器返回非成功状态: {}", 响应.status());
    }
    let _ = 应用.emit(
        状态事件名,
        serde_json::json!({ "stream_id": 流id, "state": "已连接" }),
    );

    // 流式读取：逐块解析事件块（空行分隔）
    let mut 流 = 响应.bytes_stream();
    let mut 缓冲 = String::new();
    while let Some(块) = 流.next().await {
        let 块 = match 块 {
            Ok(块) => 块,
            Err(_) => break, // 连接中断，触发重连
        };
        // 追加到缓冲，按行处理
        缓冲.push_str(&String::from_utf8_lossy(&块));
        while let Some(换行位置) = 缓冲.find('\n') {
            let 行 = 缓冲[..换行位置].trim_end_matches('\r').to_string();
            缓冲.drain(..换行位置 + 1);
            处理行(应用, 流id, &行, 状态);
        }
    }
    Ok(())
}

/// 处理一行 SSE 字段；空行触发事件分发
fn 处理行(应用: &AppHandle, 流id: &str, 行: &str, 状态: &mut 解析状态) {
    if 行.is_empty() {
        // 空行：分发事件
        if !状态.数据.is_empty() || !状态.事件名.is_empty() {
            let 当前事件名 = if 状态.事件名.is_empty() {
                "message".to_string()
            } else {
                std::mem::take(&mut 状态.事件名)
            };
            let 数据 = 状态.数据.join("\n");
            let id = 状态.事件id.take();
            let 重连毫秒 = 状态.待重连.take();
            let _ = 应用.emit(
                事件名,
                serde_json::json!({
                    "stream_id": 流id,
                    "event": 当前事件名,
                    "data": 数据,
                    "id": id,
                    "retry_ms": 重连毫秒,
                }),
            );
            状态.数据.clear();
        }
        return;
    }
    if let Some((字段, 值)) = 行.split_once(':') {
        let 值 = 值.trim();
        match 字段.trim() {
            "event" => 状态.事件名 = 值.to_string(),
            "data" => 状态.数据.push(值.to_string()),
            "id" => {
                状态.事件id = Some(值.to_string());
                // 记录最近事件 ID，断线重连时作为 Last-Event-ID 发送
                状态.最近事件id = Some(值.to_string());
            }
            "retry" => {
                if let Ok(毫秒) = 值.parse::<u64>() {
                    状态.重连毫秒 = 毫秒.max(100);
                    状态.待重连 = Some(毫秒);
                }
            }
            _ => {} // 忽略未知字段
        }
    }
}
