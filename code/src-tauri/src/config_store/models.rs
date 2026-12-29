//! 配置数据模型定义
//!
//! 所有持久化到 exe 同级 `config/` 的 JSON 文件结构集中在此定义。
//! 每个文件均包含 `schema_version` 字段，便于后续版本迁移。

use serde::{Deserialize, Serialize};

/// 当前配置 schema 版本；低于此版本的文件会触发迁移
pub const 当前模式版本: u32 = 1;

/// 主题模式：跟随系统 / 浅色 / 深色
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum 主题模式 {
    /// 跟随系统
    系统,
    /// 浅色
    浅色,
    /// 深色
    深色,
}

impl Default for 主题模式 {
    fn default() -> Self {
        主题模式::系统
    }
}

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
    /// 主题；界面固定中文，无语言字段
    pub 主题: 主题模式,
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
            主题: 主题模式::系统,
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
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "类型", rename_all = "snake_case")]
pub enum 认证配置 {
    /// 无认证
    无,
    /// Basic 认证：用户名 + 密码
    基础 { 用户名: String, 密码: String },
    /// Bearer Token
    Bearer { 令牌: String },
    /// API Key：键值注入方式
    ApiKey { 键名: String, 键值: String, 添加到: String },
}

impl Default for 认证配置 {
    fn default() -> Self {
        认证配置::无
    }
}

/// 请求体配置（JSON / Raw / FormData / UrlEncoded / None）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "类型", rename_all = "snake_case")]
pub enum 请求体配置 {
    /// JSON
    Json { 内容: String },
    /// 原始文本
    原始 { 内容: String, 文本类型: String },
    /// 表单数据（multipart）
    表单 { 字段: Vec<键值对> },
    /// URL 编码表单
    Url编码 { 字段: Vec<键值对> },
    /// 无请求体
    无,
}

impl Default for 请求体配置 {
    fn default() -> Self {
        请求体配置::无
    }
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
    fn 默认工作区存在() {
        let 文件 = 工作区文件::default();
        assert_eq!(文件.工作区列表.len(), 1);
        assert_eq!(文件.当前激活工作区, 文件.工作区列表[0].id);
    }
}
