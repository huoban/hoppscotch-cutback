//! ConfigStore：配置存储的唯一入口。
//!
//! 职责：
//! - 基于可执行文件所在目录解析 `apidebug_config/`（不使用 %APPDATA%）；
//! - 启动时执行检测流程（detect 模块）；
//! - 提供五个配置文件的内存状态与原子保存（保存时只更新对应文件）。

pub mod atomic;
pub mod detect;
pub mod models;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde::Serialize;

use models::*;

/// 全局 ConfigStore 句柄（进程内单例）
static 全局存储: Lazy<RwLock<Option<ConfigStore>>> = Lazy::new(|| RwLock::new(None));

/// 配置存储：持有五个配置文件的内存状态
#[derive(Clone)]
pub struct ConfigStore {
    /// exe 同级 apidebug_config/ 目录绝对路径
    pub 目录: PathBuf,
    pub 设置: 设置,
    /// 工作区数据由保存命令与后续模块读取
    #[allow(dead_code)]
    pub 工作区: 工作区文件,
    pub 集合: 集合文件,
    pub 环境: 环境文件,
    pub 历史: 历史文件,
}

impl ConfigStore {
    /// 解析 exe 同级 apidebug_config/ 目录
    pub fn 解析目录() -> Result<PathBuf> {
        let 可执行文件 = std::env::current_exe()
            .context("无法定位可执行文件路径")?;
        let 启动目录 = 可执行文件
            .parent()
            .context("可执行文件路径缺少父目录")?
            .to_path_buf();
        Ok(启动目录.join("apidebug_config"))
    }

    /// 启动时执行完整检测并初始化全局存储；失败返回中文错误
    pub fn 启动初始化() -> Result<detect::检测报告> {
        let 目录 = Self::解析目录()?;
        let 报告 = detect::执行启动检测(&目录)?;

        // 重新读取一次检测后的文件内容（检测阶段已写默认或迁移）
        let 设置 = 读取单文件::<设置>(&目录.join("settings.json"))?;
        let 工作区 = 读取单文件::<工作区文件>(&目录.join("workspaces.json"))?;
        let 集合 = 读取单文件::<集合文件>(&目录.join("collections.json"))?;
        let 环境 = 读取单文件::<环境文件>(&目录.join("environments.json"))?;
        let 历史 = 读取单文件::<历史文件>(&目录.join("history.json"))?;

        *全局存储.write() = Some(ConfigStore {
            目录,
            设置,
            工作区,
            集合,
            环境,
            历史,
        });
        Ok(报告)
    }

    /// 获取全局存储快照（只读场景；修改请用 `修改`，否则内存态不会更新）
    pub fn 全局() -> Result<ConfigStore> {
        全局存储
            .read()
            .clone()
            .ok_or_else(|| anyhow::anyhow!("配置存储尚未初始化"))
    }

    /// 在写锁中原地修改全局存储：内存状态立即生效，文件由操作内保存方法写盘
    pub fn 修改<R>(操作: impl FnOnce(&mut ConfigStore) -> Result<R>) -> Result<R> {
        let mut 锁 = 全局存储.write();
        let 存储 = 锁
            .as_mut()
            .ok_or_else(|| anyhow::anyhow!("配置存储尚未初始化"))?;
        操作(存储)
    }

    /// 保存设置：只更新 settings.json
    pub fn 保存设置(&self, 设置: 设置) -> Result<()> {
        self.保存单文件("settings.json", 设置)
    }

    /// 保存集合：只更新 collections.json
    pub fn 保存集合(&self, 集合: 集合文件) -> Result<()> {
        self.保存单文件("collections.json", 集合)
    }

    /// 保存环境：只更新 environments.json
    pub fn 保存环境(&self, 环境: 环境文件) -> Result<()> {
        self.保存单文件("environments.json", 环境)
    }

    /// 保存历史：只更新 history.json；条目超过上限时压缩丢弃最旧记录
    pub fn 保存历史(&mut self) -> Result<()> {
        let 上限 = self.设置.历史上限.max(1) as usize;
        if self.历史.条目.len() > 上限 {
            // 丢弃最旧（列表头部为最旧），保留最近的上限条
            let 丢弃数 = self.历史.条目.len() - 上限;
            self.历史.条目.drain(0..丢弃数);
        }
        self.保存单文件("history.json", self.历史.clone())
    }

    /// 追加一条历史记录并保存
    pub fn 追加历史(&mut self, 条目: 历史条目) -> Result<()> {
        self.历史.条目.push(条目);
        self.保存历史()
    }

    /// 清空历史记录
    pub fn 清空历史(&mut self) -> Result<()> {
        self.历史.条目.clear();
        self.保存历史()
    }

    /// 删除单条历史记录
    pub fn 删除历史条目(&mut self, 标识: &str) -> Result<()> {
        self.历史.条目.retain(|项| 项.id != 标识);
        self.保存历史()
    }

    fn 保存单文件<T: Serialize>(&self, 文件名: &str, 数据: T) -> Result<()> {
        let 路径 = self.目录.join(文件名);
        let 文本 = serde_json::to_string_pretty(&数据)
            .with_context(|| format!("序列化配置失败: {文件名}"))?;
        atomic::原子写入文本(&路径, &文本)
            .with_context(|| format!("保存配置失败: {文件名}"))
    }
}

/// 读取单个配置文件（缺失或损坏时返回默认并记录）
fn 读取单文件<T: Default + serde::de::DeserializeOwned>(路径: &Path) -> Result<T> {
    if !路径.exists() {
        return Ok(T::default());
    }
    let 文本 = std::fs::read_to_string(路径)?;
    match serde_json::from_str(&文本) {
        Ok(数据) => Ok(数据),
        Err(原因) => {
            eprintln!("[配置读取] {} 损坏（{}），使用默认配置", 路径.display(), 原因);
            Ok(T::default())
        }
    }
}
