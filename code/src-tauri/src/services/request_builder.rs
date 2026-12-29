//! 请求构建服务：环境变量替换、认证头注入、请求体构建。
//!
//! 请求发出前在 Rust 侧完成所有预处理：
//! 1. 替换 URL/参数/请求头/请求体中的 {{环境变量}} 占位符；
//! 2. 按认证配置注入 Authorization / 自定义头；
//! 3. 按请求体配置设置 body 与 Content-Type。

use crate::config_store::models::{请求体配置, 请求规格, 认证配置, 键值对};

/// 环境变量表：变量名 -> 值（仅启用项）
pub type 变量表 = Vec<(String, String)>;

/// 从键值对列表收集启用的变量替换表
pub fn 收集变量(变量: &[键值对]) -> 变量表 {
    变量
        .iter()
        .filter(|项| 项.启用)
        .map(|项| (项.键.clone(), 项.值.clone()))
        .collect()
}

/// 替换文本中的 {{变量名}} 占位符；未定义变量保持原样（避免误删字面模板文本）
pub fn 替换变量(文本: &str, 变量: &变量表) -> String {
    let mut 结果 = 文本.to_string();
    // 反复替换直至无占位符（支持嵌套变量）
    for _ in 0..8 {
        let 替换前 = 结果.clone();
        for (名, 值) in 变量 {
            let 占位符 = format!("{{{{{}}}}}", 名);
            结果 = 结果.replace(&占位符, 值);
        }
        if 结果 == 替换前 {
            break;
        }
    }
    结果
}

/// 递归替换 JSON 值中所有字符串里的 {{变量名}} 占位符
pub fn 替换json值(值: &mut serde_json::Value, 变量: &变量表) {
    match 值 {
        serde_json::Value::String(文本) => {
            *文本 = 替换变量(文本, 变量);
        }
        serde_json::Value::Array(数组) => {
            for 项 in 数组 {
                替换json值(项, 变量);
            }
        }
        serde_json::Value::Object(对象) => {
            for 项 in 对象.values_mut() {
                替换json值(项, 变量);
            }
        }
        _ => {}
    }
}

/// 按认证配置生成注入用的请求头列表（所有字段先做变量替换）
pub fn 认证请求头(认证: &认证配置, 变量: &变量表) -> Vec<(String, String)> {
    match 认证 {
        认证配置::无 => Vec::new(),
        认证配置::Bearer { 令牌 } => vec![(
            "Authorization".to_string(),
            format!("Bearer {}", 替换变量(令牌, 变量)),
        )],
        认证配置::基础 { 用户名, 密码 } => vec![(
            "Authorization".to_string(),
            format!(
                "Basic {}",
                base64_encode(
                    format!(
                        "{}:{}",
                        替换变量(用户名, 变量),
                        替换变量(密码, 变量)
                    )
                    .as_bytes()
                )
            ),
        )],
        认证配置::ApiKey { 键名, 键值, 添加到 } => {
            // 添加到: "请求头" 或 "查询参数"
            if 添加到 == "查询参数" {
                Vec::new() // 查询参数注入在 URL 拼接阶段处理
            } else {
                vec![(替换变量(键名, 变量), 替换变量(键值, 变量))]
            }
        }
    }
}

/// 简易 Base64 编码（标准字母表，无换行）——Basic 认证与二进制响应共用
pub fn base64_encode(字节: &[u8]) -> String {
    const 表: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut 结果 = String::new();
    for 块 in 字节.chunks(3) {
        let 字节0 = *块.first().unwrap_or(&0) as u32;
        let 字节1 = *块.get(1).unwrap_or(&0) as u32;
        let 字节2 = *块.get(2).unwrap_or(&0) as u32;
        let 三字节 = (字节0 << 16) | (字节1 << 8) | 字节2;
        结果.push(表[((三字节 >> 18) & 63) as usize] as char);
        结果.push(表[((三字节 >> 12) & 63) as usize] as char);
        if 块.len() > 1 {
            结果.push(表[((三字节 >> 6) & 63) as usize] as char);
        } else {
            结果.push('=');
        }
        if 块.len() > 2 {
            结果.push(表[(三字节 & 63) as usize] as char);
        } else {
            结果.push('=');
        }
    }
    结果
}

/// 处理后的请求（变量替换与认证注入后的最终形态）
pub struct 处理后的请求 {
    /// HTTP 方法原文（未知方法按 GET 发送）
    pub 方法: String,
    /// 最终 URL（含 Query 参数与 ApiKey 查询注入）
    pub url: String,
    /// 最终请求头（含认证注入）
    pub 请求头: Vec<(String, String)>,
    /// 请求体文本；None 表示无请求体
    pub 请求体: Option<String>,
    /// 请求体 Content-Type；None 表示无请求体
    pub 内容类型: Option<String>,
    /// FormData 表单字段（非空时走 multipart/form-data）
    pub 表单字段: Vec<(String, String)>,
}

/// 完整预处理请求规格：变量替换 → 认证注入 → Body 构建
pub fn 预处理(spec: &请求规格, 变量: &变量表) -> 处理后的请求 {
    // 1. 变量替换
    let url = 替换变量(&spec.url, 变量);
    let mut 参数: Vec<(String, String)> = spec
        .参数
        .iter()
        .filter(|项| 项.启用)
        .map(|项| (替换变量(&项.键, 变量), 替换变量(&项.值, 变量)))
        .collect();
    let mut 请求头: Vec<(String, String)> = spec
        .请求头
        .iter()
        .filter(|项| 项.启用)
        .map(|项| (替换变量(&项.键, 变量), 替换变量(&项.值, 变量)))
        .collect();

    // 2. 认证注入（认证字段已做变量替换；Basic 也以 Authorization 头注入）
    请求头.extend(认证请求头(&spec.认证, 变量));

    // 3. Body 构建
    let (请求体, 内容类型, 表单字段) = 构建请求体(&spec.请求体, 变量);

    // 4. URL 拼接：query 参数 + ApiKey 查询注入
    let mut api键值: Option<(String, String)> = None;
    if let 认证配置::ApiKey { 键名, 键值, 添加到 } = &spec.认证 {
        if 添加到 == "查询参数" {
            api键值 = Some((替换变量(键名, 变量), 替换变量(键值, 变量)));
        }
    }
    if let Some((键, 值)) = api键值 {
        参数.push((键, 值));
    }
    let url = 拼接查询参数(url, &参数);

    处理后的请求 {
        方法: spec.方法.clone(),
        url,
        请求头,
        请求体,
        内容类型,
        表单字段,
    }
}

/// 构建请求体：返回 (正文文本, Content-Type, FormData 字段列表)
fn 构建请求体(
    体: &请求体配置,
    变量: &变量表,
) -> (Option<String>, Option<String>, Vec<(String, String)>) {
    match 体 {
        请求体配置::无 => (None, None, Vec::new()),
        请求体配置::Json { 内容 } => (
            Some(替换变量(内容, 变量)),
            Some("application/json".to_string()),
            Vec::new(),
        ),
        请求体配置::原始 { 内容, 文本类型 } => (
            Some(替换变量(内容, 变量)),
            Some(if 文本类型.is_empty() {
                "text/plain".to_string()
            } else {
                映射文本类型(文本类型)
            }),
            Vec::new(),
        ),
        请求体配置::表单 { 字段 } => {
            // multipart/form-data：由 reqwest 生成 boundary，此处只返回字段列表
            let 表单字段: Vec<(String, String)> = 字段
                .iter()
                .filter(|项| 项.启用)
                .map(|项| (替换变量(&项.键, 变量), 替换变量(&项.值, 变量)))
                .collect();
            (None, None, 表单字段)
        }
        请求体配置::Url编码 { 字段 } => {
            let 字段: Vec<(String, String)> = 字段
                .iter()
                .filter(|项| 项.启用)
                .map(|项| (替换变量(&项.键, 变量), 替换变量(&项.值, 变量)))
                .collect();
            (
                Some(urlencoding(&字段)),
                Some("application/x-www-form-urlencoded".to_string()),
                Vec::new(),
            )
        }
    }
}

/// 文本类型占位符映射（前端原始体下拉）
fn 映射文本类型(文本类型: &str) -> String {
    match 文本类型 {
        "text/html" => "text/html".to_string(),
        "application/xml" => "application/xml".to_string(),
        "application/javascript" => "application/javascript".to_string(),
        "text/plain" => "text/plain".to_string(),
        _ => 文本类型.to_string(),
    }
}

/// 简易 URL 编码（表单字段）
fn urlencoding(字段: &[(String, String)]) -> String {
    字段
        .iter()
        .map(|(键, 值)| {
            format!(
                "{}={}",
                编码部分(键),
                编码部分(值)
            )
        })
        .collect::<Vec<_>>()
        .join("&")
}

fn 编码部分(部分: &str) -> String {
    let mut 结果 = String::new();
    for 字节 in 部分.bytes() {
        match 字节 {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                结果.push(字节 as char)
            }
            _ => 结果.push_str(&format!("%{:02X}", 字节)),
        }
    }
    结果
}

/// 将 query 参数拼接到 URL
pub fn 拼接查询参数(url: String, 参数: &[(String, String)]) -> String {
    if 参数.is_empty() {
        return url;
    }
    let 已有查询 = url.contains('?');
    let 拼接: Vec<String> = 参数
        .iter()
        .map(|(键, 值)| format!("{}={}", 编码部分(键), 编码部分(值)))
        .collect();
    let 标记 = if 已有查询 { '&' } else { '?' };
    format!("{}{}{}", url, 标记, 拼接.join("&"))
}

#[cfg(test)]
mod 测试 {
    use super::*;
    use crate::config_store::models::*;

    #[test]
    fn 变量替换基础() {
        let 变量 = vec![("主机".to_string(), "http://x.com".to_string())];
        assert_eq!(替换变量("{{主机}}/api", &变量), "http://x.com/api");
        // 未定义变量保持原样
        assert_eq!(替换变量("{{缺失}}", &变量), "{{缺失}}");
    }

    #[test]
    fn 变量替换嵌套() {
        let 变量 = vec![
            ("基础".to_string(), "v1".to_string()),
            ("完整".to_string(), "{{基础}}/x".to_string()),
        ];
        assert_eq!(替换变量("{{完整}}", &变量), "v1/x");
    }

    #[test]
    fn 测试Bearer认证头() {
        let 头 = 认证请求头(
            &认证配置::Bearer { 令牌: "tok123".into() },
            &vec![],
        );
        assert_eq!(头, vec![("Authorization".to_string(), "Bearer tok123".to_string())]);
    }

    #[test]
    fn 认证字段变量替换() {
        let 变量 = vec![("令牌".to_string(), "hidden-token".to_string())];
        let 头 = 认证请求头(
            &认证配置::Bearer { 令牌: "{{令牌}}".into() },
            &变量,
        );
        assert_eq!(
            头,
            vec![("Authorization".to_string(), "Bearer hidden-token".to_string())]
        );
        let 头 = 认证请求头(
            &认证配置::ApiKey {
                键名: "X-{{头部}}".into(),
                键值: "{{令牌}}".into(),
                添加到: "请求头".into(),
            },
            &vec![
                ("头部".to_string(), "Key".to_string()),
                ("令牌".to_string(), "v".to_string()),
            ],
        );
        assert_eq!(头, vec![("X-Key".to_string(), "v".to_string())]);
    }

    #[test]
    fn json值递归变量替换() {
        let mut 值 = serde_json::json!({
            "name": "{{名称}}",
            "items": ["{{名称}}", 1, {"nested": "{{名称}}"}],
            "number": 42
        });
        let 变量 = vec![("名称".to_string(), "测试".to_string())];
        替换json值(&mut 值, &变量);
        assert_eq!(值["name"], "测试");
        assert_eq!(值["items"][0], "测试");
        assert_eq!(值["items"][2]["nested"], "测试");
        assert_eq!(值["number"], 42);
    }

    #[test]
    fn 测试Base64编码() {
        assert_eq!(base64_encode(b"user:pass"), "dXNlcjpwYXNz");
        assert_eq!(base64_encode(b"a"), "YQ==");
        assert_eq!(base64_encode(b"ab"), "YWI=");
    }

    #[test]
    fn 预处理注入认证与查询() {
        let spec = 请求规格 {
            方法: "GET".into(),
            url: "http://x.com/api".into(),
            参数: vec![],
            请求头: vec![键值对::新建("X-测试", "1")],
            认证: 认证配置::ApiKey {
                键名: "X-Api-Key".into(),
                键值: "k1".into(),
                添加到: "查询参数".into(),
            },
            请求体: 请求体配置::无,
            前置脚本: None,
            测试脚本: None,
            备注: String::new(),
            请求体草稿: Default::default(),
        };
        let 处理 = 预处理(&spec, &vec![]);
        assert!(处理.url.contains("X-Api-Key=k1"));
        assert!(处理.url.starts_with("http://x.com/api?"));
    }

    #[test]
    fn 测试Url编码() {
        assert_eq!(编码部分("a b&c"), "a%20b%26c");
    }
}
