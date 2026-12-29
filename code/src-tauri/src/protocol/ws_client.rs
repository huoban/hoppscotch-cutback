//! WebSocket 协议层：tokio-tungstenite 连接管理。
//!
//! 连接注册表：connection_id -> 发送通道；后台读任务通过 Tauri event 推送消息，
//! 同时消费发送通道把前端消息写入流。关闭通过 abort 读任务实现。

use std::collections::HashMap;

use anyhow::{Context, Result};
use futures_util::{SinkExt, StreamExt};
use parking_lot::Mutex;
use tauri::{AppHandle, Emitter};
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::connect_async;

/// WebSocket 发送载荷
#[derive(Debug)]
pub struct WsPayload {
    /// 帧内容
    pub 内容: Vec<u8>,
    /// 是否文本帧
    pub 文本: bool,
}

/// 全局连接注册表（connection_id -> 发送通道 + 读任务句柄）
static 连接表: Mutex<Option<HashMap<String, 连接>>> = Mutex::new(None);

/// 连接条目：发送通道与读任务
struct 连接 {
    /// 前端 ws_send 命令写入的发送通道
    发送: mpsc::UnboundedSender<WsPayload>,
    /// 读任务句柄（关闭时 abort）
    任务: tokio::task::JoinHandle<()>,
}

/// 事件名：WebSocket 消息推送（前端按 connection_id 过滤）
const 事件名: &str = "ws://event";

/// 建立 WebSocket 连接，返回连接 ID
///
/// 后台任务：读循环（emit 消息到前端）+ 写循环（消费发送通道写入流）。
/// 请求头通过握手请求注入（变量替换已在命令层完成）。
pub async fn 连接(
    应用: AppHandle,
    url: String,
    请求头: Vec<(String, String)>,
) -> Result<String> {
    // URL 校验
    if !(url.starts_with("ws://") || url.starts_with("wss://")) {
        anyhow::bail!("WebSocket URL 必须以 ws:// 或 wss:// 开头");
    }

    // 构建握手请求并注入自定义请求头
    let mut 请求 = tokio_tungstenite::tungstenite::client::IntoClientRequest::into_client_request(
        url.as_str(),
    )
    .context("WebSocket URL 无效")?;
    for (键, 值) in &请求头 {
        let 名 = tokio_tungstenite::tungstenite::http::HeaderName::from_bytes(键.as_bytes())
            .with_context(|| format!("WebSocket 请求头名称无效: {键}"))?;
        let 头值 = tokio_tungstenite::tungstenite::http::HeaderValue::from_str(值)
            .with_context(|| format!("WebSocket 请求头值无效: {键}"))?;
        请求.headers_mut().insert(名, 头值);
    }

    // 建立连接
    let (mut 流, _) = connect_async(请求)
        .await
        .context("WebSocket 连接失败（检查 URL 与网络）")?;

    let (发送端, mut 接收端) = mpsc::unbounded_channel::<WsPayload>();

    let 连接id = uuid::Uuid::new_v4().to_string();
    let 应用克隆 = 应用.clone();
    let 连接id克隆 = 连接id.clone();

    // 后台任务：读写循环
    let 任务 = tokio::spawn(async move {
        loop {
            tokio::select! {
                // 读取远端消息 → emit 前端
                Some(消息) = 流.next() => {
                    match 消息 {
                        Ok(文本) if 文本.is_text() => {
                            if let Ok(内容) = 文本.into_text() {
                                let _ = 应用克隆.emit(
                                    事件名,
                                    serde_json::json!({
                                        "connection_id": 连接id克隆,
                                        "text": true,
                                        "data": 内容.to_string(),
                                        "timestamp_ms": chrono::Utc::now().timestamp_millis(),
                                    }),
                                );
                            }
                        }
                        Ok(二进制) if 二进制.is_binary() => {
                            let 内容 = 二进制.into_data();
                            let _ = 应用克隆.emit(
                                事件名,
                                serde_json::json!({
                                    "connection_id": 连接id克隆,
                                    "text": false,
                                    "data": String::from_utf8_lossy(&内容).to_string(),
                                    "timestamp_ms": chrono::Utc::now().timestamp_millis(),
                                }),
                            );
                        }
                        _ => break, // 关闭帧或连接错误
                    }
                }
                // 前端发送消息 → 写入流
                Some(载荷) = 接收端.recv() => {
                    if 载荷.文本 {
                        if 流
                            .send(Message::Text(tokio_tungstenite::tungstenite::Utf8Bytes::from(
                                String::from_utf8_lossy(&载荷.内容).to_string(),
                            )))
                            .await
                            .is_err()
                        {
                            break;
                        }
                    } else if 流
                        .send(Message::Binary(tokio_tungstenite::tungstenite::Bytes::from(
                            载荷.内容,
                        )))
                        .await
                        .is_err()
                    {
                        break;
                    }
                }
            }
        }
        // 任务结束：从注册表移除自身
        if let Some(表) = 连接表.lock().as_mut() {
            表.remove(&连接id克隆);
        }
    });

    // 注册
    {
        let mut 表 = 连接表.lock();
        if 表.is_none() {
            *表 = Some(HashMap::new());
        }
        表.as_mut().unwrap().insert(
            连接id.clone(),
            连接 {
                发送: 发送端,
                任务,
            },
        );
    }
    Ok(连接id)
}

/// 发送消息：文本或二进制
pub fn 发送(连接id: &str, 内容: Vec<u8>, 文本: bool) -> Result<()> {
    let 表连接 = 连接表.lock();
    let 表 = 表连接
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("连接注册表未初始化"))?;
    let 连接 = 表
        .get(连接id)
        .ok_or_else(|| anyhow::anyhow!("WebSocket 连接不存在: {连接id}"))?;
    连接
        .发送
        .send(WsPayload {
            内容,
            文本,
        })
        .map_err(|e| anyhow::anyhow!("发送失败（连接已关闭）: {e}"))?;
    Ok(())
}

/// 关闭连接：从注册表移除并 abort 后台任务（释放底层连接）
pub fn 关闭(连接id: &str) -> Result<()> {
    let 已移除 = {
        let mut 表连接 = 连接表.lock();
        let 表 = 表连接
            .as_mut()
            .ok_or_else(|| anyhow::anyhow!("连接注册表未初始化"))?;
        表.remove(连接id)
    };
    match 已移除 {
        Some(连接) => {
            连接.任务.abort();
            Ok(())
        }
        None => anyhow::bail!("WebSocket 连接不存在: {连接id}"),
    }
}
