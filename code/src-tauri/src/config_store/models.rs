//! 配置数据模型定义
//!
//! 所有持久化到 exe 同级 `apidebug_config/` 的 JSON 文件结构集中在此定义。
//! 每个文件均包含 `schema_version` 字段，便于后续版本迁移。

use serde::{Deserialize, Serialize};

/// 当前配置 schema 版本；低于此版本的文件会触发迁移
pub const 当前模式版本: u32 = 1;

/// HTTP/HTTPS 代理配置
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct 代理配置 {
    /// 代理地址，如 http://127.0.0.1:7890
    pub 地址: String,
    /// 是否启用代理
    pub 启用: bool,
}

/// 应用全局设置（settings.json）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct 设置 {
    pub schema_version: u32,
    /// 代理配置；None 表示未配置
    pub 代理: Option<代理配置>,
    /// 历史记录上限
    pub 历史上限: u32,
    /// 快捷键映射（键名 -> 组合键）
    pub 快捷键: std::collections::HashMap<String, String>,
}

impl Default for 设置 {
    fn default() -> Self {
        设置 {
            schema_version: 当前模式版本,
            代理: None,
            历史上限: 500,
            快捷键: {
                let mut 映射 = std::collections::HashMap::new();
                映射.insert("发送请求".to_string(), "Ctrl+Enter".to_string());
                映射
            },
        }
    }
}

/// 个人工作区（仅个人，无团队概念）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct 个人工作区 {
    pub id: String,
    pub 名称: String,
}

/// 工作区文件（workspaces.json）：仅个人工作区与当前激活工作区
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct 工作区文件 {
    pub schema_version: u32,
    pub 当前激活工作区: String,
    pub 工作区列表: Vec<个人工作区>,
}

impl Default for 工作区文件 {
    fn default() -> Self {
        let 默认工作区 = 个人工作区 {
            id: "个人".to_string(),
            名称: "个人工作区".to_string(),
        };
        工作区文件 {
            schema_version: 当前模式版本,
            当前激活工作区: 默认工作区.id.clone(),
            工作区列表: vec![默认工作区],
        }
    }
}

/// 集合/请求节点类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum 节点类型 {
    /// 文件夹
    文件夹,
    /// 请求
    请求,
}

/// 键值对（Query 参数、Headers、环境变量等通用结构）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct 键值对 {
    pub 键: String,
    pub 值: String,
    /// 是否启用
    pub 启用: bool,
}

impl 键值对 {
    pub fn 新建(键: impl Into<String>, 值: impl Into<String>) -> Self {
        键值对 {
            键: 键.into(),
            值: 值.into(),
            启用: true,
        }
    }
}

/// 认证配置（None / Basic / Bearer / ApiKey）
/// 标签名与前端 types.ts 的 `认证配置` 严格一致；alias 兼容旧版 snake_case 存档。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "类型")]
pub enum 认证配置 {
    /// 无认证
    #[serde(rename = "无")]
    无,
    /// Basic 认证：用户名 + 密码
    #[serde(rename = "基础")]
    基础 { 用户名: String, 密码: String },
    /// Bearer Token
    #[serde(rename = "Bearer", alias = "bearer")]
    Bearer { 令牌: String },
    /// API Key：键值注入方式
    #[serde(rename = "ApiKey", alias = "api_key")]
    ApiKey { 键名: String, 键值: String, 添加到: String },
}

impl Default for 认证配置 {
    fn default() -> Self {
        认证配置::无
    }
}

/// 请求体配置（JSON / Raw / FormData / UrlEncoded / None）
/// 标签名与前端 types.ts 的 `请求体配置` 严格一致；alias 兼容旧版 snake_case 存档。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "类型")]
pub enum 请求体配置 {
    /// JSON
    #[serde(rename = "Json", alias = "json")]
    Json { 内容: String },
    /// 原始文本
    #[serde(rename = "原始")]
    原始 { 内容: String, 文本类型: String },
    /// 表单数据（multipart）
    #[serde(rename = "表单")]
    表单 { 字段: Vec<键值对> },
    /// URL 编码表单
    #[serde(rename = "Url编码", alias = "url编码")]
    Url编码 { 字段: Vec<键值对> },
    /// 无请求体
    #[serde(rename = "无")]
    无,
}

impl Default for 请求体配置 {
    fn default() -> Self {
        请求体配置::无
    }
}

/// 请求体各类型草稿：切换请求体类型时保留此前输入，随请求规格持久化。
/// 旧版存档缺少该字段时按空草稿处理。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct 请求体草稿 {
    /// JSON 文本内容
    #[serde(default)]
    pub json内容: Option<String>,
    /// 原始文本内容
    #[serde(default)]
    pub 原始内容: Option<String>,
    /// 原始文本类型
    #[serde(default)]
    pub 原始文本类型: Option<String>,
    /// 表单字段
    #[serde(default)]
    pub 表单字段: Option<Vec<键值对>>,
    /// URL 编码表单字段
    #[serde(default)]
    pub url编码字段: Option<Vec<键值对>>,
}

/// HTTP 请求规格（前端面板组装后传给 Rust 的完整请求描述）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct 请求规格 {
    /// HTTP 方法（GET/POST/PUT/DELETE/PATCH/HEAD/OPTIONS）
    pub 方法: String,
    /// URL，支持 {{环境变量}} 占位符
    pub url: String,
    /// Query 参数
    pub 参数: Vec<键值对>,
    /// 请求头
    pub 请求头: Vec<键值对>,
    /// 认证配置
    pub 认证: 认证配置,
    /// 请求体
    pub 请求体: 请求体配置,
    /// Pre-Request 脚本（受限 JS 环境）
    pub 前置脚本: Option<String>,
    /// Post-Request 测试脚本
    pub 测试脚本: Option<String>,
    /// 用户备注（随请求配置保存；旧配置缺省为空串）
    #[serde(default)]
    pub 备注: String,
    /// 请求体各类型草稿（切换保留并随请求配置保存；旧配置缺省为空）
    #[serde(default)]
    pub 请求体草稿: 请求体草稿,
}

/// 集合/请求树节点
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "类型", rename_all = "snake_case")]
pub enum 集合节点 {
    /// 文件夹：可包含子节点
    文件夹 {
        id: String,
        名称: String,
        /// 子节点
        子节点: Vec<集合节点>,
    },
    /// 请求：保存完整请求规格
    请求 {
        id: String,
        名称: String,
        请求: Box<请求规格>,
    },
}

/// 集合文件（collections.json）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct 集合文件 {
    pub schema_version: u32,
    pub 工作区标识: String,
    pub 树: Vec<集合节点>,
}

impl Default for 集合文件 {
    fn default() -> Self {
        集合文件 {
            schema_version: 当前模式版本,
            工作区标识: "个人".to_string(),
            树: Vec::new(),
        }
    }
}

/// 环境（environments.json 中的条目）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct 环境 {
    pub id: String,
    pub 名称: String,
    /// 变量键值对
    pub 变量: Vec<键值对>,
}

/// 环境文件（environments.json）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct 环境文件 {
    pub schema_version: u32,
    pub 工作区标识: String,
    pub 环境列表: Vec<环境>,
    /// 当前激活环境；None 表示无激活环境
    pub 当前激活环境: Option<String>,
}

impl Default for 环境文件 {
    fn default() -> Self {
        环境文件 {
            schema_version: 当前模式版本,
            工作区标识: "个人".to_string(),
            环境列表: Vec::new(),
            当前激活环境: None,
        }
    }
}

/// 历史记录条目（history.json）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct 历史条目 {
    /// 唯一标识
    pub id: String,
    /// HTTP 方法
    pub 方法: String,
    /// 请求 URL（已还原变量占位符原文）
    pub url: String,
    /// 发起时间（ISO 8601）
    pub 时间: String,
    /// 当时激活的环境名；无则空串
    pub 环境名: String,
    /// 响应状态码；请求失败则为 None
    pub 状态码: Option<u16>,
    /// 响应耗时（毫秒）
    pub 耗时毫秒: Option<u64>,
    /// 保存的请求规格，用于恢复请求
    pub 请求: Box<请求规格>,
}

/// 历史文件（history.json）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct 历史文件 {
    pub schema_version: u32,
    pub 条目: Vec<历史条目>,
}

impl Default for 历史文件 {
    fn default() -> Self {
        历史文件 {
            schema_version: 当前模式版本,
            条目: Vec::new(),
        }
    }
}

#[cfg(test)]
mod 测试 {
    use super::*;

    #[test]
    fn 默认设置可序列化往返() {
        let 设置 = 设置::default();
        let 文本 = serde_json::to_string(&设置).unwrap();
        let 还原: 设置 = serde_json::from_str(&文本).unwrap();
        assert_eq!(还原.schema_version, 当前模式版本);
        assert_eq!(还原.历史上限, 500);
    }

    #[test]
    fn 旧请求规格缺少备注可反序列化() {
        let 文本 = r#"{"方法":"GET","url":"","参数":[],"请求头":[],"认证":{"类型":"无"},"请求体":{"类型":"无"},"前置脚本":null,"测试脚本":null}"#;
        let 规格: 请求规格 = serde_json::from_str(文本).unwrap();
        assert_eq!(规格.备注, "");
        assert!(规格.请求体草稿.json内容.is_none());
        assert!(规格.请求体草稿.表单字段.is_none());
    }

    #[test]
    fn 请求体草稿随请求规格保存往返() {
        let 前端文本 = r#"{
            "方法":"POST","url":"https://example.com","参数":[],"请求头":[],
            "认证":{"类型":"Bearer","令牌":"tok"},
            "请求体":{"类型":"表单","字段":[{"键":"当前","值":"1","启用":true}]},
            "前置脚本":null,"测试脚本":null,"备注":"备注",
            "请求体草稿":{
                "json内容":"{\"a\":1}",
                "原始内容":"raw-body",
                "原始文本类型":"application/json",
                "表单字段":[{"键":"保留","值":"2","启用":true}],
                "url编码字段":[{"键":"u","值":"3","启用":true}]
            }
        }"#;
        let 规格: 请求规格 = serde_json::from_str(前端文本).unwrap();
        assert_eq!(规格.请求体草稿.json内容.as_deref(), Some("{\"a\":1}"));
        assert_eq!(规格.请求体草稿.原始内容.as_deref(), Some("raw-body"));
        assert_eq!(
            规格.请求体草稿.原始文本类型.as_deref(),
            Some("application/json")
        );
        assert_eq!(规格.请求体草稿.表单字段.as_ref().unwrap()[0].键, "保留");
        assert_eq!(规格.请求体草稿.url编码字段.as_ref().unwrap()[0].键, "u");

        let 序列化 = serde_json::to_string(&规格).unwrap();
        let 还原: 请求规格 = serde_json::from_str(&序列化).unwrap();
        assert_eq!(还原.请求体草稿.表单字段.as_ref().unwrap()[0].值, "2");
        assert!(matches!(还原.请求体, 请求体配置::表单 { .. }));
    }

    #[test]
    fn 前端请求体标签可反序列化并保持原名() {
        let 文本 = r#"[
            {"类型":"无"},
            {"类型":"Json","内容":"{\"a\":1}"},
            {"类型":"原始","内容":"abc","文本类型":"text/plain"},
            {"类型":"表单","字段":[{"键":"a","值":"1","启用":true}]},
            {"类型":"Url编码","字段":[{"键":"b","值":"2","启用":true}]}
        ]"#;
        let 列表: Vec<请求体配置> = serde_json::from_str(文本).unwrap();
        assert!(matches!(列表[0], 请求体配置::无));
        assert!(matches!(列表[1], 请求体配置::Json { .. }));
        assert!(matches!(列表[2], 请求体配置::原始 { .. }));
        assert!(matches!(列表[3], 请求体配置::表单 { .. }));
        assert!(matches!(列表[4], 请求体配置::Url编码 { .. }));
        let 序列化 = serde_json::to_string(&列表).unwrap();
        assert!(序列化.contains(r#""类型":"Json""#), "{序列化}");
        assert!(序列化.contains(r#""类型":"Url编码""#), "{序列化}");
        // 兼容旧版 snake_case 存档
        let 旧Json: 请求体配置 =
            serde_json::from_str(r#"{"类型":"json","内容":"{}"}"#).unwrap();
        assert!(matches!(旧Json, 请求体配置::Json { .. }));
        let 旧编码: 请求体配置 =
            serde_json::from_str(r#"{"类型":"url编码","字段":[]}"#).unwrap();
        assert!(matches!(旧编码, 请求体配置::Url编码 { .. }));
    }

    #[test]
    fn 前端认证标签可反序列化并保持原名() {
        let 文本 = r#"[
            {"类型":"无"},
            {"类型":"基础","用户名":"u","密码":"p"},
            {"类型":"Bearer","令牌":"tok"},
            {"类型":"ApiKey","键名":"X-Key","键值":"v","添加到":"请求头"}
        ]"#;
        let 列表: Vec<认证配置> = serde_json::from_str(文本).unwrap();
        assert!(matches!(列表[0], 认证配置::无));
        assert!(matches!(列表[1], 认证配置::基础 { .. }));
        assert!(matches!(列表[2], 认证配置::Bearer { .. }));
        assert!(matches!(列表[3], 认证配置::ApiKey { .. }));
        let 序列化 = serde_json::to_string(&列表).unwrap();
        assert!(序列化.contains(r#""类型":"Bearer""#), "{序列化}");
        assert!(序列化.contains(r#""类型":"ApiKey""#), "{序列化}");
        // 兼容旧版 snake_case 存档
        let 旧Bearer: 认证配置 =
            serde_json::from_str(r#"{"类型":"bearer","令牌":"t"}"#).unwrap();
        assert!(matches!(旧Bearer, 认证配置::Bearer { .. }));
        let 旧ApiKey: 认证配置 =
            serde_json::from_str(r#"{"类型":"api_key","键名":"k","键值":"v","添加到":"请求头"}"#)
                .unwrap();
        assert!(matches!(旧ApiKey, 认证配置::ApiKey { .. }));
    }

    #[test]
    fn 默认工作区存在() {
        let 文件 = 工作区文件::default();
        assert_eq!(文件.工作区列表.len(), 1);
        assert_eq!(文件.当前激活工作区, 文件.工作区列表[0].id);
    }
}
