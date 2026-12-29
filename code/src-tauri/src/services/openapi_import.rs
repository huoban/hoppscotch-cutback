//! OpenAPI/Swagger 基础导入：把 paths 与 operations 转为集合请求节点。
//!
//! 支持 OpenAPI 3（paths + requestBody）与 Swagger 2（paths + parameters in body/query/header）。
//! 输入支持 JSON 与 YAML；忽略未知字段。

use anyhow::{Context, Result};
use serde_json::Value;

use crate::config_store::models::{键值对, 认证配置, 集合节点, 请求体配置, 请求规格};

/// 支持的 HTTP 方法（OpenAPI path item 中的小写键）
const 方法列表: [&str; 7] = ["get", "post", "put", "delete", "patch", "head", "options"];

/// 解析 OpenAPI/Swagger 文档，返回 (根文件夹节点, 导入的请求数量)
pub fn 解析(文本: &str) -> Result<(集合节点, usize)> {
    let 根 = 解析文档(文本)?;
    let paths = 根
        .get("paths")
        .and_then(|v| v.as_object())
        .context("未找到 paths 对象（不是有效的 OpenAPI/Swagger 文档）")?;
    let 标题 = 根
        .get("info")
        .and_then(|v| v.get("title"))
        .and_then(|v| v.as_str())
        .filter(|名称| !名称.trim().is_empty())
        .unwrap_or("OpenAPI 导入");
    let 基础地址 = 基础地址(&根);

    let mut 子节点 = Vec::new();
    for (路径, 路径项) in paths {
        let Some(路径对象) = 路径项.as_object() else {
            continue;
        };
        let 路径参数 = 路径对象.get("parameters").and_then(|v| v.as_array());
        for 方法 in 方法列表 {
            let Some(操作) = 路径对象.get(方法).and_then(|v| v.as_object()) else {
                continue;
            };
            let 名称 = 操作
                .get("summary")
                .and_then(|v| v.as_str())
                .filter(|s| !s.trim().is_empty())
                .or_else(|| 操作.get("operationId").and_then(|v| v.as_str()))
                .map(str::to_string)
                .unwrap_or_else(|| format!("{} {}", 方法.to_uppercase(), 路径));
            let 请求 = 构建请求(方法, 路径, &基础地址, 路径参数, 操作);
            子节点.push(集合节点::请求 {
                id: uuid::Uuid::new_v4().to_string(),
                名称,
                请求: Box::new(请求),
            });
        }
    }
    if 子节点.is_empty() {
        anyhow::bail!("未在 paths 中找到可导入的操作（get/post/put/delete/patch/head/options）");
    }
    let 数量 = 子节点.len();
    Ok((
        集合节点::文件夹 {
            id: uuid::Uuid::new_v4().to_string(),
            名称: 标题.to_string(),
            子节点,
        },
        数量,
    ))
}

/// 解析 JSON 或 YAML 文本为 JSON 值
fn 解析文档(文本: &str) -> Result<Value> {
    let 文本 = 文本.trim();
    if 文本.is_empty() {
        anyhow::bail!("导入内容为空");
    }
    if let Ok(值) = serde_json::from_str::<Value>(文本) {
        return Ok(值);
    }
    let yaml: serde_yaml::Value =
        serde_yaml::from_str(文本).context("导入内容既不是有效 JSON 也不是有效 YAML")?;
    serde_json::to_value(yaml).context("YAML 转换为 JSON 失败")
}

/// 提取服务器基础地址（OpenAPI 3 servers / Swagger 2 host + basePath）
fn 基础地址(根: &Value) -> String {
    if let Some(服务) = 根
        .get("servers")
        .and_then(|v| v.as_array())
        .and_then(|列表| 列表.first())
    {
        if let Some(地址) = 服务.get("url").and_then(|v| v.as_str()) {
            return 地址.trim_end_matches('/').to_string();
        }
    }
    let 主机 = 根.get("host").and_then(|v| v.as_str()).unwrap_or("");
    let 路径前缀 = 根.get("basePath").and_then(|v| v.as_str()).unwrap_or("");
    if 主机.is_empty() {
        String::new()
    } else {
        format!("{}{}", 主机, 路径前缀.trim_end_matches('/'))
    }
}

/// 从参数对象提取示例值（兼容 Swagger 2 参数上直接声明 type/default/example）
fn 参数示例(对象: &serde_json::Map<String, Value>) -> String {
    let 值 = 对象
        .get("example")
        .cloned()
        .or_else(|| 对象.get("schema").and_then(模式示例))
        .or_else(|| 模式对象示例(对象))
        .unwrap_or(Value::String(String::new()));
    match 值 {
        Value::String(文本) => 文本,
        Value::Null => String::new(),
        其他 => 其他.to_string(),
    }
}

/// 从 JSON Schema 生成基础示例值（仅生成结构与占位值）
fn 模式示例(模式: &Value) -> Option<Value> {
    模式.as_object().and_then(模式对象示例)
}

/// 模式对象示例值生成
fn 模式对象示例(对象: &serde_json::Map<String, Value>) -> Option<Value> {
    if let Some(示例) = 对象.get("example") {
        return Some(示例.clone());
    }
    if let Some(默认) = 对象.get("default") {
        return Some(默认.clone());
    }
    match 对象.get("type").and_then(|v| v.as_str()) {
        Some("object") => {
            let mut 结果 = serde_json::Map::new();
            if let Some(属性) = 对象.get("properties").and_then(|v| v.as_object()) {
                for (键, 模式项) in 属性 {
                    结果.insert(键.clone(), 模式示例(模式项).unwrap_or(Value::Null));
                }
            }
            Some(Value::Object(结果))
        }
        Some("array") => {
            let 项 = 对象
                .get("items")
                .and_then(模式示例)
                .unwrap_or(Value::Null);
            Some(Value::Array(vec![项]))
        }
        Some("integer") | Some("number") => Some(Value::Number(0.into())),
        Some("boolean") => Some(Value::Bool(false)),
        Some("string") => Some(Value::String(String::new())),
        _ => None,
    }
}

/// 将 operation 转为请求规格
fn 构建请求(
    方法: &str,
    路径: &str,
    基础地址: &str,
    路径参数: Option<&Vec<Value>>,
    操作: &serde_json::Map<String, Value>,
) -> 请求规格 {
    let mut 查询参数 = Vec::new();
    let mut 请求头 = Vec::new();
    let mut 请求体 = 请求体配置::无;

    // 路径级参数 + 操作级参数（Swagger 2 的 body 参数也在此处理）
    let 操作参数 = 操作.get("parameters").and_then(|v| v.as_array());
    for 项 in 路径参数.into_iter().flatten().chain(操作参数.into_iter().flatten()) {
        let Some(对象) = 项.as_object() else {
            continue;
        };
        let 位置 = 对象.get("in").and_then(|v| v.as_str()).unwrap_or("");
        let 名 = 对象.get("name").and_then(|v| v.as_str()).unwrap_or("");
        if 名.is_empty() {
            continue;
        }
        match 位置 {
            "query" => 查询参数.push(键值对 {
                键: 名.to_string(),
                值: 参数示例(对象),
                启用: true,
            }),
            "header" => 请求头.push(键值对 {
                键: 名.to_string(),
                值: 参数示例(对象),
                启用: true,
            }),
            "body" => {
                if let Some(模式) = 对象.get("schema").and_then(模式示例) {
                    请求体 = 请求体配置::Json {
                        内容: serde_json::to_string_pretty(&模式).unwrap_or_default(),
                    };
                }
            }
            _ => {} // path 参数保留在 URL 占位符中
        }
    }

    // OpenAPI 3 requestBody（取 application/json 或第一个媒体类型）
    if matches!(请求体, 请求体配置::无) {
        if let Some(内容) = 操作
            .get("requestBody")
            .and_then(|v| v.get("content"))
            .and_then(|v| v.as_object())
        {
            if let Some(媒体对象) = 内容
                .get("application/json")
                .or_else(|| 内容.values().next())
                .and_then(|v| v.as_object())
            {
                let 示例值 = 媒体对象
                    .get("example")
                    .cloned()
                    .or_else(|| 媒体对象.get("schema").and_then(模式示例))
                    .unwrap_or_else(|| Value::Object(Default::default()));
                请求体 = 请求体配置::Json {
                    内容: serde_json::to_string_pretty(&示例值).unwrap_or_default(),
                };
            }
        }
    }

    let url = if 基础地址.is_empty() {
        路径.to_string()
    } else {
        format!("{}{}", 基础地址, 路径)
    };

    请求规格 {
        方法: 方法.to_uppercase(),
        url,
        参数: 查询参数,
        请求头,
        认证: 认证配置::无,
        请求体,
        前置脚本: None,
        测试脚本: None,
        备注: String::new(),
        请求体草稿: Default::default(),
    }
}

#[cfg(test)]
mod 测试 {
    use super::*;

    #[test]
    fn 解析openaijson() {
        let 文档 = r##"{
          "openapi": "3.0.0",
          "info": { "title": "示例接口" },
          "servers": [{ "url": "https://api.example.com" }],
          "paths": {
            "/users": {
              "get": {
                "summary": "查询用户",
                "parameters": [
                  { "name": "page", "in": "query", "schema": { "type": "integer", "default": 1 } },
                  { "name": "X-Token", "in": "header", "schema": { "type": "string" } }
                ]
              },
              "post": {
                "summary": "创建用户",
                "requestBody": {
                  "content": {
                    "application/json": {
                      "schema": {
                        "type": "object",
                        "properties": { "name": { "type": "string" } }
                      }
                    }
                  }
                }
              }
            }
          }
        }"##;
        let (节点, 数量) = 解析(文档).unwrap();
        assert_eq!(数量, 2);
        match 节点 {
            集合节点::文件夹 { 名称, 子节点, .. } => {
                assert_eq!(名称, "示例接口");
                assert_eq!(子节点.len(), 2);
                match &子节点[0] {
                    集合节点::请求 { 名称, 请求, .. } => {
                        assert_eq!(名称, "查询用户");
                        assert_eq!(请求.方法, "GET");
                        assert_eq!(请求.url, "https://api.example.com/users");
                        assert_eq!(请求.参数.len(), 1);
                        assert_eq!(请求.参数[0].值, "1");
                        assert_eq!(请求.请求头.len(), 1);
                    }
                    _ => panic!("预期请求节点"),
                }
                match &子节点[1] {
                    集合节点::请求 { 请求, .. } => {
                        assert_eq!(请求.方法, "POST");
                        match &请求.请求体 {
                            请求体配置::Json { 内容 } => {
                                assert!(内容.contains("\"name\""));
                            }
                            _ => panic!("预期 JSON 请求体"),
                        }
                    }
                    _ => panic!("预期请求节点"),
                }
            }
            _ => panic!("预期根文件夹节点"),
        }
    }

    #[test]
    fn 解析yaml与swagger2() {
        let 文档 = r#"
swagger: "2.0"
info:
  title: 用户服务
host: "http://localhost:8080"
basePath: "/api"
paths:
  /users/{id}:
    get:
      operationId: getUser
      parameters:
        - name: id
          in: path
          required: true
          type: string
        - name: verbose
          in: query
          type: boolean
          default: true
"#;
        let (节点, 数量) = 解析(文档).unwrap();
        assert_eq!(数量, 1);
        match 节点 {
            集合节点::文件夹 { 名称, 子节点, .. } => {
                assert_eq!(名称, "用户服务");
                match &子节点[0] {
                    集合节点::请求 { 名称, 请求, .. } => {
                        assert_eq!(名称, "getUser");
                        assert_eq!(请求.url, "http://localhost:8080/api/users/{id}");
                        assert_eq!(请求.参数.len(), 1);
                        assert_eq!(请求.参数[0].值, "true");
                    }
                    _ => panic!("预期请求节点"),
                }
            }
            _ => panic!("预期根文件夹节点"),
        }
    }

    #[test]
    fn 缺少paths或操作时报错() {
        assert!(解析("{\"openapi\":\"3.0.0\"}").is_err());
        assert!(解析("{\"paths\": {}}").is_err());
        assert!(解析("").is_err());
    }
}
