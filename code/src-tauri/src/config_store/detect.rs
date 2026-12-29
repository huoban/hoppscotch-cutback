//! 启动配置检测：目录创建、可写性检测、文件缺失/损坏/schema 迁移。
//!
//! 检测流程（按需求文档 4.2）：
//! 1. 解析 current_exe().parent()/apidebug_config/；
//! 2. 目录不存在则创建；
//! 3. 不可写则返回中文错误（不静默降级）；
//! 4. 逐文件检测：缺失写默认；损坏备份为 *.corrupt.<时间戳>.bak 后写默认；
//!    schema 版本低则迁移；有效配置保持原样不覆盖。

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::Serialize;

use super::atomic::原子写入文本;
use super::models::*;

/// 单个配置文件的检测结果
#[derive(Debug, Clone, Copy)]
pub enum 文件处置 {
    /// 配置有效，保持原样
    有效,
    /// 文件缺失，已写入默认配置
    已创建默认,
    /// 文件损坏，已备份原文件并写入默认配置
    已备份恢复,
    /// schema 版本较低，已迁移并写回
    已迁移,
}

/// 读取并反序列化配置文件；文件缺失时返回 None，损坏时返回中文错误
fn 读取配置<T: serde::de::DeserializeOwned>(路径: &Path) -> Result<Option<T>, String> {
    if !路径.exists() {
        return Ok(None);
    }
    match fs::read_to_string(路径) {
        Ok(文本) => match serde_json::from_str::<T>(&文本) {
            Ok(数据) => Ok(Some(数据)),
            Err(原因) => Err(format!("JSON 解析失败: {原因}")),
        },
        Err(原因) => Err(format!("读取失败: {原因}")),
    }
}

/// 备份损坏文件为 *.corrupt.<时间戳>.bak
fn 备份损坏文件(路径: &Path) -> Result<PathBuf> {
    let 时间戳 = chrono::Local::now().format("%Y%m%d%H%M%S").to_string();
    let 备份 = 路径.with_extension(format!(
        "corrupt.{时间戳}.bak"
    ));
    // 若同名备份已存在，追加序号避免覆盖旧备份
    let mut 最终备份 = 备份.clone();
    let mut 序号 = 1;
    while 最终备份.exists() {
        最终备份 = 路径.with_extension(format!(
            "corrupt.{时间戳}.{序号}.bak"
        ));
        if 最终备份.exists() {
            序号 += 1;
        }
    }
    fs::rename(路径, &最终备份)
        .with_context(|| format!("备份损坏文件失败: {}", 路径.display()))?;
    Ok(最终备份)
}

/// 检测单个配置文件并返回处置结果
fn 检测单个文件<T>(
    路径: &Path,
    迁移: fn(T) -> Result<T>,
) -> Result<(T, 文件处置)>
where
    T: serde::de::DeserializeOwned
        + Default
        + Serialize
        + 模式版本,
{
    match 读取配置::<T>(路径) {
        Ok(Some(数据)) => {
            // 仅低版本 schema 触发迁移；高版本配置保持原样，避免降级覆盖用户数据
            if 数据.模式版本() < 当前模式版本 {
                let mut 迁移后 = 迁移(数据)?;
                迁移后.设置模式版本(当前模式版本);
                原子写入文本(路径, &serde_json::to_string_pretty(&迁移后)?)?;
                return Ok((迁移后, 文件处置::已迁移));
            }
            Ok((数据, 文件处置::有效))
        }
        Ok(None) => {
            // 文件缺失：写入默认配置
            let 默认 = T::default();
            原子写入文本(路径, &serde_json::to_string_pretty(&默认)?)?;
            Ok((默认, 文件处置::已创建默认))
        }
        Err(原因) => {
            // 损坏：备份原文件后写默认
            let 备份路径 = 备份损坏文件(路径)?;
            let 默认 = T::default();
            原子写入文本(路径, &serde_json::to_string_pretty(&默认)?)?;
            eprintln!("[配置检测] {}(已备份至 {})", 原因, 备份路径.display());
            Ok((默认, 文件处置::已备份恢复))
        }
    }
}

/// 启动配置检测的汇总报告（中文，供前端展示或日志）
#[derive(Debug, Default)]
pub struct 检测报告 {
    pub 处置清单: Vec<(String, 文件处置)>,
}

impl 检测报告 {
    /// 生成中文摘要
    pub fn 中文摘要(&self) -> String {
        if self.处置清单.is_empty() {
            return "配置检测通过，所有配置保持原样。".to_string();
        }
        let mut 文本 = String::from("配置检测完成：\n");
        for (名称, 处置) in &self.处置清单 {
            let 说明 = match 处置 {
                文件处置::有效 => "保持原样".to_string(),
                文件处置::已创建默认 => "缺失，已创建默认".to_string(),
                文件处置::已备份恢复 => "损坏，已备份并恢复默认".to_string(),
                文件处置::已迁移 => "旧版本，已迁移".to_string(),
            };
            文本.push_str(&format!("  - {名称}: {说明}\n"));
        }
        文本
    }
}

/// 统一的 schema 版本访问：各模型通过此 trait 提供版本号
pub trait 模式版本 {
    fn 模式版本(&self) -> u32;
    fn 设置模式版本(&mut self, 版本: u32);
}

macro_rules! 实现模式版本 {
    ($($模型:ty),*) => {
        $(impl 模式版本 for $模型 {
            fn 模式版本(&self) -> u32 {
                self.schema_version
            }
            fn 设置模式版本(&mut self, 版本: u32) {
                self.schema_version = 版本;
            }
        })*
    };
}

实现模式版本!(设置, 工作区文件, 集合文件, 环境文件, 历史文件);

/// 迁移函数占位：当前 schema 版本即最新，迁移为恒等操作
fn 恒等迁移<T>(数据: T) -> Result<T> {
    Ok(数据)
}

/// 执行完整启动检测：创建 apidebug_config/、检测五个配置文件，返回全部数据
pub fn 执行启动检测(配置目录: &Path) -> Result<检测报告> {
    // 1. 目录不存在则创建
    if !配置目录.exists() {
        fs::create_dir_all(配置目录)
            .with_context(|| format!("创建配置目录失败: {}", 配置目录.display()))?;
    }
    // 2. 可写性检测：写入临时探测文件
    let 探测 = 配置目录.join(".写探测.tmp");
    match fs::write(&探测, "1") {
        Ok(_) => {
            let _ = fs::remove_file(&探测);
        }
        Err(原因) => {
            return Err(anyhow::anyhow!(
                "配置目录不可写（{}）。请以可写目录运行程序，或检查目录权限。",
                原因
            ))
        }
    }

    let mut 报告 = 检测报告::default();

    // 3. 逐文件检测（顺序与需求文档一致）
    let (设置, 处置) = 检测单个文件::<设置>(&配置目录.join("settings.json"), 恒等迁移)?;
    报告.处置清单.push(("settings.json".to_string(), 处置));
    let (工作区, 处置) = 检测单个文件::<工作区文件>(&配置目录.join("workspaces.json"), 恒等迁移)?;
    报告.处置清单.push(("workspaces.json".to_string(), 处置));
    let (集合, 处置) = 检测单个文件::<集合文件>(&配置目录.join("collections.json"), 恒等迁移)?;
    报告.处置清单.push(("collections.json".to_string(), 处置));
    let (环境, 处置) = 检测单个文件::<环境文件>(&配置目录.join("environments.json"), 恒等迁移)?;
    报告.处置清单.push(("environments.json".to_string(), 处置));
    let (历史, 处置) = 检测单个文件::<历史文件>(&配置目录.join("history.json"), 恒等迁移)?;
    报告.处置清单.push(("history.json".to_string(), 处置));

    // 4. 关键字段校验（ID 唯一性等）
    校验关键字段(&设置, &工作区, &集合, &环境, &历史);

    // 将检测结果暂存到目录下，供 ConfigStore 加载
    // （通过返回值携带，由调用方持有）
    Ok(报告)
}

/// 关键字段校验：工作区 ID 唯一性、集合节点 ID 唯一性、环境结构等
fn 校验关键字段(
    设置: &设置,
    工作区: &工作区文件,
    集合: &集合文件,
    环境: &环境文件,
    历史: &历史文件,
) {
    // 工作区 ID 唯一性
    let mut 工作区标识: std::collections::HashSet<&String> = std::collections::HashSet::new();
    for 工作区项 in &工作区.工作区列表 {
        if !工作区标识.insert(&工作区项.id) {
            eprintln!("[配置校验] 工作区 ID 重复: {}", 工作区项.id);
        }
    }
    if !工作区.工作区列表.iter().any(|w| w.id == 工作区.当前激活工作区) {
        eprintln!("[配置校验] 激活工作区不存在，可用的工作区：{} 个", 工作区.工作区列表.len());
    }
    // 集合节点 ID 唯一性（枚举变体各自取 id）
    let mut 节点标识: std::collections::HashSet<&String> = std::collections::HashSet::new();
    for 节点 in 遍历集合节点(集合) {
        let 节点id = match 节点 {
            集合节点::文件夹 { id, .. } | 集合节点::请求 { id, .. } => id,
        };
        if !节点标识.insert(节点id) {
            eprintln!("[配置校验] 集合节点 ID 重复: {节点id}");
        }
    }
    // 历史上限合理性
    if 设置.历史上限 == 0 || 设置.历史上限 > 10000 {
        eprintln!("[配置校验] 历史上限异常（{}），建议范围 1-10000", 设置.历史上限);
    }
    // 环境结构校验
    for 环境项 in &环境.环境列表 {
        let mut 变量标识: std::collections::HashSet<&String> = std::collections::HashSet::new();
        for 变量 in &环境项.变量 {
            if !变量标识.insert(&变量.键) {
                eprintln!(
                    "[配置校验] 环境「{}」变量键重复: {}",
                    环境项.名称, 变量.键
                );
            }
        }
    }
    // 历史条目数量不超过上限
    if 历史.条目.len() as u32 > 设置.历史上限.max(1) {
        eprintln!(
            "[配置校验] 历史条目数（{}）超过上限（{}），将在保存时压缩",
            历史.条目.len(),
            设置.历史上限
        );
    }
}

/// 深度优先遍历集合树节点（含文件夹与请求）
fn 遍历集合节点(集合: &集合文件) -> Vec<&集合节点> {
    fn 递归<'a>(节点: &'a 集合节点, 结果: &mut Vec<&'a 集合节点>) {
        结果.push(节点);
        if let 集合节点::文件夹 { 子节点, .. } = 节点 {
            for 子 in 子节点 {
                递归(子, 结果);
            }
        }
    }
    let mut 结果 = Vec::new();
    for 根 in &集合.树 {
        递归(根, &mut 结果);
    }
    结果
}

#[cfg(test)]
mod 测试 {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    /// 每个测试独立临时目录
    fn 临时目录(前缀: &str) -> PathBuf {
        static 计数: AtomicU64 = AtomicU64::new(0);
        let 序号 = 计数.fetch_add(1, Ordering::SeqCst);
        let 目录 = std::env::temp_dir().join(format!(
            "apidebug-test-detect-{}-{}-{}",
            std::process::id(),
            前缀,
            序号
        ));
        let _ = fs::remove_dir_all(&目录);
        目录
    }

    #[test]
    fn 首次启动创建五个默认配置() {
        let 目录 = 临时目录("create");
        let 报告 = 执行启动检测(&目录).unwrap();
        assert_eq!(报告.处置清单.len(), 5);
        for (名称, 处置) in &报告.处置清单 {
            assert!(matches!(处置, 文件处置::已创建默认), "{名称}");
            assert!(目录.join(名称).exists());
        }
        let _ = fs::remove_dir_all(&目录);
    }

    #[test]
    fn 有效配置保持原样不覆盖() {
        let 目录 = 临时目录("keep");
        执行启动检测(&目录).unwrap();
        // 写入自定义设置
        let 原设置 = fs::read_to_string(目录.join("settings.json")).unwrap();
        let 修改后 = 原设置.replace("\"历史上限\": 500", "\"历史上限\": 123");
        fs::write(目录.join("settings.json"), &修改后).unwrap();

        let 报告 = 执行启动检测(&目录).unwrap();
        let 设置处置 = 报告
            .处置清单
            .iter()
            .find(|(名称, _)| 名称 == "settings.json")
            .map(|(_, 处置)| *处置)
            .unwrap();
        assert!(matches!(设置处置, 文件处置::有效));
        assert_eq!(fs::read_to_string(目录.join("settings.json")).unwrap(), 修改后);
        let _ = fs::remove_dir_all(&目录);
    }

    #[test]
    fn 损坏文件备份并恢复默认() {
        let 目录 = 临时目录("corrupt");
        fs::create_dir_all(&目录).unwrap();
        fs::write(目录.join("settings.json"), "{ 损坏 json").unwrap();

        let 报告 = 执行启动检测(&目录).unwrap();
        let 设置处置 = 报告
            .处置清单
            .iter()
            .find(|(名称, _)| 名称 == "settings.json")
            .map(|(_, 处置)| *处置)
            .unwrap();
        assert!(matches!(设置处置, 文件处置::已备份恢复));
        // 原文件备份为 *.corrupt.<时间戳>.bak
        let 备份数 = fs::read_dir(&目录)
            .unwrap()
            .filter_map(|项| 项.ok())
            .filter(|项| {
                项.file_name()
                    .to_string_lossy()
                    .contains(".corrupt.")
            })
            .count();
        assert_eq!(备份数, 1);
        // 新文件为有效默认配置
        let 新设置: 设置 =
            serde_json::from_str(&fs::read_to_string(目录.join("settings.json")).unwrap()).unwrap();
        assert_eq!(新设置.历史上限, 500);
        let _ = fs::remove_dir_all(&目录);
    }

    #[test]
    fn 低版本schema迁移并保留数据() {
        let 目录 = 临时目录("migrate");
        fs::create_dir_all(&目录).unwrap();
        let mut 设置 = 设置::default();
        设置.历史上限 = 777;
        设置.schema_version = 0;
        fs::write(
            目录.join("settings.json"),
            serde_json::to_string_pretty(&设置).unwrap(),
        )
        .unwrap();

        let 报告 = 执行启动检测(&目录).unwrap();
        let 设置处置 = 报告
            .处置清单
            .iter()
            .find(|(名称, _)| 名称 == "settings.json")
            .map(|(_, 处置)| *处置)
            .unwrap();
        assert!(matches!(设置处置, 文件处置::已迁移));
        let 迁移后: 设置 =
            serde_json::from_str(&fs::read_to_string(目录.join("settings.json")).unwrap()).unwrap();
        assert_eq!(迁移后.schema_version, 当前模式版本);
        assert_eq!(迁移后.历史上限, 777);
        let _ = fs::remove_dir_all(&目录);
    }
}
