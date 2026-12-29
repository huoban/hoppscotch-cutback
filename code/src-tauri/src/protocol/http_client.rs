//! HTTP 协议层：reqwest 客户端构建与请求发送。
//!
//! Rust 后端发请求天然无 CORS 限制；代理从设置读取并启用。
//! 响应收集：状态码、响应头、耗时、大小、正文（文本直返，小二进制 base64，大体积摘要化）。

use std::time::Instant;

use anyhow::{Context, Result};
use reqwest::header::HeaderValue;
use reqwest::{Client, Method};

use crate::config_store::models::请求规格;
use crate::services::request_builder::{self, 处理后的请求, 变量表};

/// 响应正文类型
#[derive(Debug, Clone, serde::Serialize)]
#[serde(tag = "类型", rename_all = "snake_case")]
pub enum 响应正文 {
    /// 文本类正文（JSON/XML/HTML/纯文本等）
    文本 {
        /// 正文内容
        内容: String,
        /// 响应 Content-Type
        内容类型: String,
    },
    /// 二进制正文（图片等小体积直接 base64 返回）
    二进制 {
        /// base64 编码内容
        内容: String,
        /// 原始字节数
        字节数: u64,
    },
    /// 体积过大未携带正文，仅返回摘要
    过大摘要 {
        /// 字节数
        字节数: u64,
        /// Content-Type
        内容类型: String,
    },
}

/// HTTP 响应载荷（IPC 返回给前端）
#[derive(Debug, Clone, serde::Serialize)]
pub struct 响应载荷 {
    /// HTTP 状态码
    pub 状态码: u16,
    /// 响应头（键值列表）
    pub 响应头: Vec<(String, String)>,
    /// 总耗时（毫秒）
    pub 耗时毫秒: u64,
    /// 响应体字节数
    pub 大小字节: u64,
    /// 响应正文
    pub 正文: 响应正文,
    /// 请求最终 URL（重定向后）
    pub 最终url: String,
    /// 测试脚本断言结果（由命令层填充）
    #[serde(default)]
    pub 断言: Vec<crate::services::script_engine::断言结果>,
    /// 测试脚本执行错误（中文；由命令层填充，不阻断响应返回）
    #[serde(default)]
    pub 脚本错误: Option<String>,
}

/// 单条响应体体积上限：超过则不携带正文，仅返回摘要
const 正文上限: u64 = 2 * 1024 * 1024;

/// 构建带代理配置的 reqwest 客户端
pub fn 构建客户端(
    代理: Option<&crate::config_store::models::代理配置>,
) -> Result<Client> {
    let mut 构建器 = Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .connect_timeout(std::time::Duration::from_secs(10));
    if let Some(代理配置) = 代理 {
        if 代理配置.启用 && !代理配置.地址.is_empty() {
            构建器 = 构建器.proxy(
                reqwest::Proxy::all(&代理配置.地址)
                    .context(format!("代理地址无效: {}", 代理配置.地址))?,
            );
        }
    }
    构建器.build().context("创建 HTTP 客户端失败")
}

/// 发送 HTTP 请求：预处理 → 构建 → 发送 → 收集响应
pub async fn 发送请求(
    spec: &请求规格,
    变量: &变量表,
    客户端: &Client,
) -> Result<响应载荷> {
    let 处理 = request_builder::预处理(spec, 变量);
    发送已处理(&处理, 客户端).await
}

/// 发送已预处理请求
async fn 发送已处理(处理: &处理后的请求, 客户端: &Client) -> Result<响应载荷> {
    // 方法解析：未知方法回退 GET
    let 方法 = Method::from_bytes(处理.方法.as_bytes()).unwrap_or(Method::GET);

    let mut 构建器 = 客户端.request(方法, &处理.url);

    // 请求头注入（含认证头）
    for (键, 值) in &处理.请求头 {
        if let (Ok(键名), Ok(值头)) = (
            reqwest::header::HeaderName::from_bytes(键.as_bytes()),
            HeaderValue::from_str(值),
        ) {
            构建器 = 构建器.header(键名, 值头);
        }
    }

    // 请求体：FormData 走 multipart；其余走文本正文
    if !处理.表单字段.is_empty() {
        let mut 表单 = reqwest::multipart::Form::new();
        for (键, 值) in &处理.表单字段 {
            表单 = 表单.text(键.clone(), 值.clone());
        }
        构建器 = 构建器.multipart(表单);
    } else if let Some(正文) = &处理.请求体 {
        if let Some(类型) = &处理.内容类型 {
            if let Ok(类型头) = HeaderValue::from_str(类型) {
                构建器 = 构建器.header("content-type", 类型头);
            }
        }
        构建器 = 构建器.body(正文.clone());
    }

    let 开始 = Instant::now();
    let 响应 = 构建器
        .send()
        .await
        .context("发送请求失败（检查 URL 与网络连接）")?;
    let 耗时毫秒 = 开始.elapsed().as_millis() as u64;

    let 状态码 = 响应.status().as_u16();
    let 最终url = 响应.url().to_string();
    let 响应头: Vec<(String, String)> = 响应
        .headers()
        .iter()
        .map(|(键, 值)| {
            (
                键.as_str().to_string(),
                值.to_str().unwrap_or("<二进制>").to_string(),
            )
        })
        .collect();

    // 收集正文
    let 正文类型 = 响应
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let (正文, 大小字节) = 收集正文(响应, &正文类型).await?;

    Ok(响应载荷 {
        状态码,
        响应头,
        耗时毫秒,
        大小字节,
        正文,
        最终url,
        断言: Vec::new(),
        脚本错误: None,
    })
}

/// 收集正文：文本直返；小二进制 base64；大体积摘要化。返回 (正文, 实际字节数)
async fn 收集正文(
    响应: reqwest::Response,
    内容类型: &str,
) -> Result<(响应正文, u64)> {
    let 声明长度 = 响应.content_length();
    if let Some(长度) = 声明长度 {
        if 长度 > 正文上限 {
            return Ok((
                响应正文::过大摘要 {
                    字节数: 长度,
                    内容类型: 内容类型.to_string(),
                },
                长度,
            ));
        }
    }
    let 字节 = 响应.bytes().await.context("读取响应体失败")?;
    let 大小 = 字节.len() as u64;
    if 大小 > 正文上限 {
        return Ok((
            响应正文::过大摘要 {
                字节数: 大小,
                内容类型: 内容类型.to_string(),
            },
            大小,
        ));
    }

    // 判断文本类：Content-Type 特征
    let 是文本 = 内容类型.is_empty()
        || 内容类型.contains("json")
        || 内容类型.contains("xml")
        || 内容类型.contains("html")
        || 内容类型.contains("text")
        || 内容类型.contains("javascript")
        || 内容类型.contains("svg");

    if 是文本 {
        let 内容 = String::from_utf8_lossy(&字节).to_string();
        return Ok((
            响应正文::文本 {
                内容,
                内容类型: 内容类型.to_string(),
            },
            大小,
        ));
    }

    // 小二进制：base64 返回
    Ok((
        响应正文::二进制 {
            内容: request_builder::base64_encode(&字节),
            字节数: 大小,
        },
        大小,
    ))
}
