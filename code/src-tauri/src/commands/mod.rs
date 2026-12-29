//! 命令层：薄封装，参数反序列化、调用 ConfigStore/服务层、映射中文错误。
//!
//! 业务逻辑下沉到 config_store / services / protocol；本层不写业务逻辑。
//! 所有命令集中在本模块定义，保证 tauri 宏生成的隐藏函数在同一作用域。

use crate::config_store::models::*;
use crate::config_store::ConfigStore;
use crate::protocol::http_client;
use crate::services::collection_service;
use crate::services::request_builder::{收集变量, 变量表};
use crate::services::script_engine::{self, 脚本环境};
use uuid::Uuid;

/// 收集当前激活环境变量表
fn 当前变量表() -> Result<变量表, String> {
    let 存储 = ConfigStore::全局().map_err(|e| e.to_string())?;
    let mut 变量表 = Vec::new();
    if let Some(激活id) = &存储.环境.当前激活环境 {
        if let Some(环境项) = 存储.环境.环境列表.iter().find(|e| &e.id == 激活id) {
            变量表 = 收集变量(&环境项.变量);
        }
    }
    Ok(变量表)
}

/// 将脚本修改后的变量回写到激活环境并持久化（仅当存在激活环境）
fn 回写环境变量(变量: &变量表) {
    let 结果 = ConfigStore::修改(|存储| {
        let Some(激活id) = 存储.环境.当前激活环境.clone() else {
            return Ok(());
        };
        let Some(环境项) = 存储.环境.环境列表.iter_mut().find(|e| e.id == 激活id) else {
            return Ok(());
        };
        for (名, 值) in 变量 {
            if let Some(已有) = 环境项.变量.iter_mut().find(|项| 项.键 == *名) {
                已有.值 = 值.clone();
            } else {
                环境项
                    .变量
                    .push(键值对 {
                        键: 名.clone(),
                        值: 值.clone(),
                        启用: true,
                    });
            }
        }
        let 新环境 = 存储.环境.clone();
        存储.保存环境(新环境)
    });
    if let Err(错误) = 结果 {
        eprintln!("[环境变量] 脚本变量回写失败: {错误}");
    }
}

/// 执行前置脚本：回写请求头与变量表，并把变量变更持久化到激活环境
fn 执行前置脚本(
    脚本: &str,
    规格: &mut 请求规格,
    变量: &mut 变量表,
) -> Result<(), String> {
    let mut 环境 = 脚本环境::新建(变量);
    环境.请求头 = 规格
        .请求头
        .iter()
        .filter(|项| 项.启用 && !项.键.is_empty())
        .map(|项| (项.键.clone(), 项.值.clone()))
        .collect();
    script_engine::执行(脚本, &mut 环境, 2000)
        .map_err(|e| format!("前置脚本执行失败：{e}"))?;
    *变量 = 环境.变量.into_iter().collect();
    for (键, 值) in 环境.请求头 {
        if let Some(已有) = 规格
            .请求头
            .iter_mut()
            .find(|项| 项.键.eq_ignore_ascii_case(&键))
        {
            已有.值 = 值;
            已有.启用 = true;
        } else {
            规格.请求头.push(键值对 { 键, 值, 启用: true });
        }
    }
    回写环境变量(变量);
    Ok(())
}

/// 执行测试脚本：填充断言与脚本错误（不中断响应返回），并持久化变量变更
fn 执行测试脚本(
    脚本: &str,
    变量: &变量表,
    载荷: &mut http_client::响应载荷,
) {
    let mut 环境 = 脚本环境::新建(变量);
    环境.响应状态码 = Some(载荷.状态码);
    环境.响应正文 = match &载荷.正文 {
        http_client::响应正文::文本 { 内容, .. } => 内容.clone(),
        http_client::响应正文::二进制 { 内容, .. } => 内容.clone(),
        _ => String::new(),
    };
    环境.响应头 = 载荷.响应头.clone();
    match script_engine::执行(脚本, &mut 环境, 2000) {
        Ok(断言) => 载荷.断言 = 断言,
        Err(错误) => 载荷.脚本错误 = Some(format!("测试脚本执行失败：{错误}")),
    }
    let 新变量: 变量表 = 环境.变量.into_iter().collect();
    if 新变量 != *变量 {
        回写环境变量(&新变量);
    }
}

/// 发送 HTTP 请求
///
/// 参数：请求规格（前端面板组装的完整请求描述）
/// 返回：响应载荷（状态码/响应头/耗时/大小/正文）
///
/// 流程：读取当前激活环境变量 → 预处理（变量替换/认证/Body）→ reqwest 发送
/// → 收集响应 → 追加历史记录 → 返回响应载荷。
#[tauri::command]
pub async fn send_http_request(
    spec: 请求规格,
) -> Result<http_client::响应载荷, String> {
    // 1. 读取当前激活环境变量
    let mut 变量: 变量表 = 当前变量表()?;

    // 2. 执行前置脚本（受限 JS：env / request 对象）
    let mut 有效规格 = spec.clone();
    if let Some(脚本) = spec.前置脚本.as_deref() {
        if !脚本.trim().is_empty() {
            执行前置脚本(脚本, &mut 有效规格, &mut 变量)?;
        }
    }

    // 3. 构建客户端（应用代理设置）
    let 存储 = ConfigStore::全局().map_err(|e| e.to_string())?;
    let 代理设置 = 存储.设置.代理.as_ref();
    let 客户端 = http_client::构建客户端(代理设置).map_err(|e| e.to_string())?;

    // 4. 发送请求
    let mut 载荷 = http_client::发送请求(&有效规格, &变量, &客户端)
        .await
        .map_err(|e| e.to_string())?;

    // 5. 执行测试脚本（错误不丢响应，记录到 脚本错误）
    if let Some(脚本) = spec.测试脚本.as_deref() {
        if !脚本.trim().is_empty() {
            执行测试脚本(脚本, &变量, &mut 载荷);
        }
    }

    // 6. 追加历史记录（失败不阻断响应返回；写锁内原地修改保证后续读取立即生效）
    let 环境名 = {
        let 存储 = ConfigStore::全局().map_err(|e| e.to_string())?;
        存储
            .环境
            .环境列表
            .iter()
            .find(|e| Some(&e.id) == 存储.环境.当前激活环境.as_ref())
            .map(|e| e.名称.clone())
            .unwrap_or_default()
    };
    let 条目 = 历史条目 {
        id: Uuid::new_v4().to_string(),
        方法: spec.方法.clone(),
        url: spec.url.clone(),
        时间: chrono::Local::now().to_rfc3339(),
        环境名,
        状态码: Some(载荷.状态码),
        耗时毫秒: Some(载荷.耗时毫秒),
        请求: Box::new(spec.clone()),
    };
    if let Err(错误) = ConfigStore::修改(|存储| 存储.追加历史(条目)) {
        eprintln!("[历史记录] 保存失败: {错误}");
    }

    Ok(载荷)
}

/// 读取当前设置
#[tauri::command]
pub fn 读取设置() -> Result<设置, String> {
    Ok(ConfigStore::全局().map_err(|e| e.to_string())?.设置.clone())
}

/// 保存设置（只更新 settings.json）
#[tauri::command]
pub fn 保存设置(设置: 设置) -> Result<(), String> {
    ConfigStore::修改(|存储| {
        存储.设置 = 设置.clone();
        存储.保存设置(设置)
    })
    .map_err(|e| e.to_string())
}

/// 读取集合树
#[tauri::command]
pub fn 读取集合() -> Result<集合文件, String> {
    Ok(ConfigStore::全局().map_err(|e| e.to_string())?.集合.clone())
}

/// 保存集合树（只更新 collections.json）
#[tauri::command]
pub fn 保存集合(集合: 集合文件) -> Result<(), String> {
    ConfigStore::修改(|存储| {
        存储.集合 = 集合.clone();
        存储.保存集合(集合)
    })
    .map_err(|e| e.to_string())
}

/// 读取环境与变量
#[tauri::command]
pub fn 读取环境() -> Result<环境文件, String> {
    Ok(ConfigStore::全局().map_err(|e| e.to_string())?.环境.clone())
}

/// 保存环境（只更新 environments.json）
#[tauri::command]
pub fn 保存环境(环境: 环境文件) -> Result<(), String> {
    ConfigStore::修改(|存储| {
        存储.环境 = 环境.clone();
        存储.保存环境(环境)
    })
    .map_err(|e| e.to_string())
}

/// 读取历史记录
#[tauri::command]
pub fn 读取历史() -> Result<历史文件, String> {
    Ok(ConfigStore::全局().map_err(|e| e.to_string())?.历史.clone())
}

/// 清空历史记录
#[tauri::command]
pub fn 清空历史() -> Result<(), String> {
    ConfigStore::修改(|存储| 存储.清空历史()).map_err(|e| e.to_string())
}

/// 删除单条历史记录
#[tauri::command]
pub fn 删除历史(标识: String) -> Result<(), String> {
    ConfigStore::修改(|存储| 存储.删除历史条目(&标识)).map_err(|e| e.to_string())
}

/// 集合：新建文件夹（父节点 ID；空串表示根级）
#[tauri::command]
pub fn 集合新建文件夹(父id: String, 名称: String) -> Result<String, String> {
    ConfigStore::修改(|存储| collection_service::新建文件夹(存储, &父id, &名称))
        .map_err(|e| e.to_string())
}

/// 集合：保存请求条目（目标父路径+名称已存在则覆盖，否则新建；原旧配置不动）
#[tauri::command]
pub fn 集合保存请求(
    父id: String,
    名称: String,
    请求: 请求规格,
) -> Result<String, String> {
    ConfigStore::修改(|存储| collection_service::保存请求条目(存储, &父id, &名称, 请求))
        .map_err(|e| e.to_string())
}

/// 集合：重命名节点
#[tauri::command]
pub fn 集合重命名(节点id: String, 名称: String) -> Result<(), String> {
    ConfigStore::修改(|存储| collection_service::重命名节点(存储, &节点id, &名称))
        .map_err(|e| e.to_string())
}

/// 集合：删除节点（含子节点）
#[tauri::command]
pub fn 集合删除(节点id: String) -> Result<(), String> {
    ConfigStore::修改(|存储| collection_service::删除节点(存储, &节点id))
        .map_err(|e| e.to_string())
}

/// 集合：导出为 Hoppscotch 兼容 JSON 文本
#[tauri::command]
pub fn 集合导出() -> Result<String, String> {
    let 存储 = ConfigStore::全局().map_err(|e| e.to_string())?;
    collection_service::导出集合(&存储).map_err(|e| e.to_string())
}

/// 集合：导入 Hoppscotch 兼容 JSON（替换当前树）；返回导入条目数
#[tauri::command]
pub fn 集合导入(文本: String) -> Result<usize, String> {
    ConfigStore::修改(|存储| collection_service::导入集合(存储, &文本))
        .map_err(|e| e.to_string())
}

/// WebSocket：建立连接，返回连接 ID（URL 与请求头支持环境变量占位符）
#[tauri::command]
pub async fn ws_connect(
    app: tauri::AppHandle,
    url: String,
    headers: Vec<(String, String)>,
) -> Result<String, String> {
    let 变量 = 当前变量表()?;
    let url = crate::services::request_builder::替换变量(&url, &变量);
    let headers: Vec<(String, String)> = headers
        .into_iter()
        .map(|(键, 值)| {
            (
                crate::services::request_builder::替换变量(&键, &变量),
                crate::services::request_builder::替换变量(&值, &变量),
            )
        })
        .collect();
    crate::protocol::ws_client::连接(app, url, headers)
        .await
        .map_err(|e| e.to_string())
}

/// WebSocket：发送消息（文本或二进制）
#[tauri::command]
pub fn ws_send(connection_id: String, data: Vec<u8>, text: bool) -> Result<(), String> {
    crate::protocol::ws_client::发送(&connection_id, data, text).map_err(|e| e.to_string())
}

/// WebSocket：关闭连接
#[tauri::command]
pub fn ws_close(connection_id: String) -> Result<(), String> {
    crate::protocol::ws_client::关闭(&connection_id).map_err(|e| e.to_string())
}

/// SSE：建立事件流（后台任务自动重连），返回流 ID（URL 与请求头支持环境变量占位符）
#[tauri::command]
pub async fn sse_connect(
    app: tauri::AppHandle,
    url: String,
    headers: Vec<(String, String)>,
) -> Result<String, String> {
    let 变量 = 当前变量表()?;
    let url = crate::services::request_builder::替换变量(&url, &变量);
    let headers: Vec<(String, String)> = headers
        .into_iter()
        .map(|(键, 值)| {
            (
                crate::services::request_builder::替换变量(&键, &变量),
                crate::services::request_builder::替换变量(&值, &变量),
            )
        })
        .collect();
    crate::protocol::sse_client::连接(app, url, headers)
        .await
        .map_err(|e| e.to_string())
}

/// SSE：关闭事件流
#[tauri::command]
pub fn sse_close(stream_id: String) -> Result<(), String> {
    crate::protocol::sse_client::关闭(&stream_id).map_err(|e| e.to_string())
}

/// GraphQL：发送查询（endpoint POST {query, variables, operationName}）
///
/// 支持环境变量替换（endpoint/query/variables）、自定义请求头、前置脚本与测试脚本/断言。
#[tauri::command]
pub async fn graphql_request(
    endpoint: String,
    query: String,
    variables: serde_json::Value,
    operation_name: Option<String>,
    headers: Vec<键值对>,
    前置脚本: Option<String>,
    测试脚本: Option<String>,
) -> Result<http_client::响应载荷, String> {
    let mut 变量 = 当前变量表()?;
    let endpoint = crate::services::request_builder::替换变量(&endpoint, &变量);

    // 变量替换（查询与变量 JSON 字符串字段递归替换，避免引号破坏 JSON）
    let 替换后查询 = crate::services::request_builder::替换变量(&query, &变量);
    let mut 替换后变量 = variables.clone();
    crate::services::request_builder::替换json值(&mut 替换后变量, &变量);

    // 构建 JSON 请求体
    let mut 体 = serde_json::Map::new();
    体.insert("query".into(), serde_json::Value::String(替换后查询));
    if !替换后变量.is_null() {
        let 是空对象 = 替换后变量
            .as_object()
            .map(|对象| 对象.is_empty())
            .unwrap_or(false);
        if !是空对象 {
            体.insert("variables".into(), 替换后变量);
        }
    }
    if let Some(名) = operation_name {
        if !名.is_empty() {
            体.insert("operationName".into(), serde_json::Value::String(名));
        }
    }
    let 体文本 = serde_json::to_string(&serde_json::Value::Object(体))
        .map_err(|e| e.to_string())?;

    // 自定义请求头 + 默认 Content-Type（用户已提供则不重复添加）
    let mut 请求头: Vec<键值对> = headers
        .into_iter()
        .filter(|项| 项.启用 && !项.键.trim().is_empty())
        .collect();
    if !请求头
        .iter()
        .any(|项| 项.键.eq_ignore_ascii_case("content-type"))
    {
        请求头.push(键值对::新建("Content-Type", "application/json"));
    }

    // 构建 GraphQL 规格并复用 HTTP 发送链路
    let mut spec = 请求规格 {
        方法: "POST".into(),
        url: endpoint,
        参数: Vec::new(),
        请求头,
        认证: 认证配置::无,
        请求体: 请求体配置::Json { 内容: 体文本 },
        前置脚本: None,
        测试脚本: None,
        备注: String::new(),
        请求体草稿: Default::default(),
    };

    if let Some(脚本) = 前置脚本.as_deref() {
        if !脚本.trim().is_empty() {
            执行前置脚本(脚本, &mut spec, &mut 变量)?;
        }
    }

    let 存储 = ConfigStore::全局().map_err(|e| e.to_string())?;
    let 代理设置 = 存储.设置.代理.as_ref();
    let 客户端 = http_client::构建客户端(代理设置).map_err(|e| e.to_string())?;
    let mut 载荷 = http_client::发送请求(&spec, &变量, &客户端)
        .await
        .map_err(|e| e.to_string())?;

    if let Some(脚本) = 测试脚本.as_deref() {
        if !脚本.trim().is_empty() {
            执行测试脚本(脚本, &变量, &mut 载荷);
        }
    }

    Ok(载荷)
}

/// 代码片段：生成指定语言的代码片段
#[tauri::command]
pub fn 生成代码片段(语言: String, spec: crate::config_store::models::请求规格) -> Result<String, String> {
    Ok(crate::services::snippet::生成(&spec, &语言))
}

/// 导入：解析 cURL 命令为请求规格
#[tauri::command]
pub fn 导入curl(命令: String) -> Result<crate::config_store::models::请求规格, String> {
    crate::services::curl_import::解析(&命令).map_err(|e| e.to_string())
}

/// 导入：解析 OpenAPI/Swagger（JSON/YAML）并追加到集合树；返回导入的请求条目数
#[tauri::command]
pub fn 导入openapi(文本: String) -> Result<usize, String> {
    ConfigStore::修改(|存储| {
        let (节点, 数量) = crate::services::openapi_import::解析(&文本)?;
        存储.集合.树.push(节点);
        存储
            .保存集合(存储.集合.clone())
            .map_err(|e| anyhow::anyhow!("保存集合失败: {e}"))?;
        Ok(数量)
    })
    .map_err(|e| e.to_string())
}

/// 设置主窗口标题：固定基础标题 + 可选当前配置路径（空则不追加路径）
#[tauri::command]
pub fn 设置窗口标题(窗口: tauri::WebviewWindow, 配置路径: Option<String>) -> Result<(), String> {
    let 基础标题 = format!("API 调试工具 {}", env!("CARGO_PKG_VERSION"));
    let 标题 = match 配置路径.as_deref().map(str::trim) {
        Some(路径) if !路径.is_empty() => format!("{基础标题} 当前配置 {路径}"),
        _ => 基础标题,
    };
    窗口.set_title(&标题).map_err(|e| e.to_string())
}
