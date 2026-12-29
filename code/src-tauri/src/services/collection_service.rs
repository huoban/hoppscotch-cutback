//! 集合服务：树节点 CRUD、查找、JSON 导入导出。
//!
//! 树结构：`文件夹 { id, 名称, 子节点 }` 与 `请求 { id, 名称, 请求 }` 嵌套。
//! 所有操作在内存树完成后整体保存（只更新 collections.json）。
//! 树遍历采用递归内联实现，避免多重可变借用。

use anyhow::{Context, Result};

use crate::config_store::models::{集合节点, 请求规格};
use crate::config_store::ConfigStore;

/// 取节点 ID（辅助）
fn 节点id(节点: &集合节点) -> &str {
    match 节点 {
        集合节点::文件夹 { id, .. } => id,
        集合节点::请求 { id, .. } => id,
    }
}

/// 新建文件夹：父节点 ID（空串表示根级）
pub fn 新建文件夹(存储: &mut ConfigStore, 父id: &str, 名称: &str) -> Result<String> {
    let id = uuid::Uuid::new_v4().to_string();
    let 节点 = 集合节点::文件夹 {
        id: id.clone(),
        名称: 名称.to_string(),
        子节点: Vec::new(),
    };
    插入节点(存储, 父id, 节点)?;
    Ok(id)
}

/// 新建请求条目：保存完整请求规格
pub fn 新建请求条目(
    存储: &mut ConfigStore,
    父id: &str,
    名称: &str,
    请求: 请求规格,
) -> Result<String> {
    let id = uuid::Uuid::new_v4().to_string();
    let 节点 = 集合节点::请求 {
        id: id.clone(),
        名称: 名称.to_string(),
        请求: Box::new(请求),
    };
    插入节点(存储, 父id, 节点)?;
    Ok(id)
}

/// 保存请求条目：名称与目标路径（父id）共同确定一个配置。
/// - 目标路径下已存在同名请求：覆盖保存该请求（同一配置，不新增）
/// - 目标路径下没有同名请求：视为新配置新建条目，原旧配置保持不变
pub fn 保存请求条目(
    存储: &mut ConfigStore,
    父id: &str,
    名称: &str,
    请求: 请求规格,
) -> Result<String> {
    if !父id.is_empty() && !文件夹存在(&存储.集合.树, 父id) {
        anyhow::bail!("父节点不存在: {父id}");
    }
    if let Some(已有id) = 查找同名请求id(&存储.集合.树, 父id, 名称) {
        if 更新请求节点(&mut 存储.集合.树, &已有id, 请求.clone()) {
            存储
                .保存集合(存储.集合.clone())
                .map_err(|e| anyhow::anyhow!("保存集合失败: {e}"))?;
            return Ok(已有id);
        }
    }
    let id = uuid::Uuid::new_v4().to_string();
    let 节点 = 集合节点::请求 {
        id: id.clone(),
        名称: 名称.to_string(),
        请求: Box::new(请求),
    };
    插入节点(存储, 父id, 节点)?;
    Ok(id)
}

/// 目标文件夹是否存在
fn 文件夹存在(树: &[集合节点], 父id: &str) -> bool {
    for 项 in 树 {
        if let 集合节点::文件夹 { id, 子节点, .. } = 项 {
            if id == 父id || 文件夹存在(子节点, 父id) {
                return true;
            }
        }
    }
    false
}

/// 在指定父文件夹（空串=根）下查找同名请求节点 ID
fn 查找同名请求id(树: &[集合节点], 父id: &str, 名称: &str) -> Option<String> {
    if 父id.is_empty() {
        return 树.iter().find_map(|项| match 项 {
            集合节点::请求 {
                id,
                名称: 节点名,
                ..
            } if 节点名 == 名称 => Some(id.clone()),
            _ => None,
        });
    }
    for 项 in 树 {
        if let 集合节点::文件夹 { id, 子节点, .. } = 项 {
            if id == 父id {
                return 子节点.iter().find_map(|子| match 子 {
                    集合节点::请求 {
                        id,
                        名称: 节点名,
                        ..
                    } if 节点名 == 名称 => Some(id.clone()),
                    _ => None,
                });
            }
            if let Some(找到) = 查找同名请求id(子节点, 父id, 名称) {
                return Some(找到);
            }
        }
    }
    None
}

/// 递归更新请求节点（仅匹配请求节点，名称不变）
fn 更新请求节点(树: &mut [集合节点], 目标id: &str, 请求: 请求规格) -> bool {
    for 项 in 树.iter_mut() {
        match 项 {
            集合节点::请求 {
                id,
                请求: 请求字段,
                ..
            } if id == 目标id => {
                **请求字段 = 请求;
                return true;
            }
            集合节点::文件夹 { 子节点, .. } => {
                if 更新请求节点(子节点, 目标id, 请求.clone()) {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

/// 向父节点（空串=根）插入节点；父不存在时报错
fn 插入节点(存储: &mut ConfigStore, 父id: &str, 节点: 集合节点) -> Result<()> {
    if 父id.is_empty() {
        存储.集合.树.push(节点);
    } else {
        // 先查找父文件夹的子节点列表引用，再插入（避免所有权冲突）
        let 父列表 = 查找子节点列表(&mut 存储.集合.树, 父id)
            .ok_or_else(|| anyhow::anyhow!("父节点不存在: {父id}"))?;
        父列表.push(节点);
    }
    存储
        .保存集合(存储.集合.clone())
        .map_err(|e| anyhow::anyhow!("保存集合失败: {e}"))?;
    Ok(())
}

/// 递归查找 ID 匹配的文件夹，返回其子节点列表的可变引用
fn 查找子节点列表<'a>(
    树: &'a mut Vec<集合节点>,
    父id: &str,
) -> Option<&'a mut Vec<集合节点>> {
    for 项 in 树.iter_mut() {
        if let 集合节点::文件夹 { id, 子节点, .. } = 项 {
            if id == 父id {
                return Some(子节点);
            }
            if let Some(找到) = 查找子节点列表(子节点, 父id) {
                return Some(找到);
            }
        }
    }
    None
}

/// 重命名节点
pub fn 重命名节点(存储: &mut ConfigStore, 节点id: &str, 名称: &str) -> Result<()> {
    if !重命名递归(&mut 存储.集合.树, 节点id, 名称) {
        anyhow::bail!("集合节点不存在: {节点id}");
    }
    存储
        .保存集合(存储.集合.clone())
        .map_err(|e| anyhow::anyhow!("保存集合失败: {e}"))?;
    Ok(())
}

/// 递归重命名
fn 重命名递归(树: &mut [集合节点], 目标id: &str, 名称: &str) -> bool {
    for 项 in 树.iter_mut() {
        match 项 {
            集合节点::文件夹 { id, 名称: 名称字段, .. } if id == 目标id => {
                *名称字段 = 名称.to_string();
                return true;
            }
            集合节点::请求 { id, 名称: 名称字段, .. } if id == 目标id => {
                *名称字段 = 名称.to_string();
                return true;
            }
            集合节点::文件夹 { 子节点, .. } => {
                if 重命名递归(子节点, 目标id, 名称) {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

/// 删除节点
pub fn 删除节点(存储: &mut ConfigStore, 节点id: &str) -> Result<()> {
    if !删除递归(&mut 存储.集合.树, 节点id) {
        anyhow::bail!("集合节点不存在: {节点id}");
    }
    存储
        .保存集合(存储.集合.clone())
        .map_err(|e| anyhow::anyhow!("保存集合失败: {e}"))?;
    Ok(())
}

/// 递归删除
fn 删除递归(树: &mut Vec<集合节点>, 目标id: &str) -> bool {
    for 索引 in 0..树.len() {
        // 先尝试在子文件夹中递归查找
        if let 集合节点::文件夹 { 子节点, .. } = &mut 树[索引] {
            if 删除递归(子节点, 目标id) {
                return true;
            }
        }
        if 节点id(&树[索引]) == 目标id {
            树.remove(索引);
            return true;
        }
    }
    false
}

/// 导出集合树为 Hoppscotch 兼容 JSON 文本（数组根）
pub fn 导出集合(存储: &ConfigStore) -> Result<String> {
    fn 转换(节点: &集合节点) -> serde_json::Value {
        match 节点 {
            集合节点::文件夹 { id, 名称, 子节点 } => {
                let mut 对象 = serde_json::Map::new();
                对象.insert("id".into(), serde_json::Value::String(id.clone()));
                对象.insert("name".into(), serde_json::Value::String(名称.clone()));
                对象.insert(
                    "children".into(),
                    serde_json::Value::Array(子节点.iter().map(转换).collect()),
                );
                serde_json::Value::Object(对象)
            }
            集合节点::请求 { id, 名称, 请求 } => {
                let mut 对象 = serde_json::Map::new();
                对象.insert("id".into(), serde_json::Value::String(id.clone()));
                对象.insert("name".into(), serde_json::Value::String(名称.clone()));
                对象.insert(
                    "request".into(),
                    serde_json::to_value(&**请求).unwrap_or_default(),
                );
                serde_json::Value::Object(对象)
            }
        }
    }
    let 根 = serde_json::Value::Array(存储.集合.树.iter().map(转换).collect());
    serde_json::to_string_pretty(&根).context("序列化集合失败")
}

/// 导入集合树 JSON（Hoppscotch v2 风格：数组根，文件夹含 children，请求含 request）
pub fn 导入集合(存储: &mut ConfigStore, 文本: &str) -> Result<usize> {
    let 根: serde_json::Value =
        serde_json::from_str(文本).context("导入文件不是有效 JSON")?;
    let 数组 = match 根 {
        serde_json::Value::Array(数组) => 数组,
        _ => anyhow::bail!("导入文件根节点必须是数组"),
    };
    let 节点: Vec<集合节点> = 数组
        .iter()
        .map(解析节点)
        .collect::<Result<Vec<集合节点>>>()?;
    let 数量 = 节点.len();
    存储.集合.树 = 节点;
    存储
        .保存集合(存储.集合.clone())
        .map_err(|e| anyhow::anyhow!("保存集合失败: {e}"))?;
    Ok(数量)
}

/// 解析单个导入节点：有 children 视为文件夹，否则视为请求
fn 解析节点(值: &serde_json::Value) -> Result<集合节点> {
    let 对象 = 值.as_object().context("集合节点必须是对象")?;
    let id = 对象
        .get("id")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    let 名称 = 对象
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("未命名")
        .to_string();

    if let Some(子数组) = 对象.get("children").and_then(|v| v.as_array()) {
        let 子节点 = 解析子节点(子数组)?;
        Ok(集合节点::文件夹 {
            id,
            名称,
            子节点,
        })
    } else {
        let 请求 = 对象
            .get("request")
            .and_then(|v| serde_json::from_value::<请求规格>(v.clone()).ok())
            .unwrap_or(默认请求());
        Ok(集合节点::请求 {
            id,
            名称,
            请求: Box::new(请求),
        })
    }
}

/// 解析子节点数组
fn 解析子节点(数组: &[serde_json::Value]) -> Result<Vec<集合节点>> {
    数组
        .iter()
        .map(解析节点)
        .collect::<Result<Vec<集合节点>>>()
}

/// 默认请求规格（导入缺省字段时使用）
fn 默认请求() -> 请求规格 {
    请求规格 {
        方法: "GET".into(),
        url: String::new(),
        参数: Vec::new(),
        请求头: Vec::new(),
        认证: crate::config_store::models::认证配置::无,
        请求体: crate::config_store::models::请求体配置::无,
        前置脚本: None,
        测试脚本: None,
        备注: String::new(),
        请求体草稿: Default::default(),
    }
}

#[cfg(test)]
mod 测试 {
    use super::*;

    fn 测试存储() -> ConfigStore {
        // 每个测试独立子目录（原子计数器保证唯一），避免并行写冲突
        use std::sync::atomic::{AtomicU64, Ordering};
        static 计数: AtomicU64 = AtomicU64::new(0);
        let 序号 = 计数.fetch_add(1, Ordering::SeqCst);
        let 目录 = std::env::temp_dir().join(format!(
            "apidebug-test-collection-{}-{}",
            std::process::id(),
            序号
        ));
        ConfigStore {
            目录,
            设置: crate::config_store::models::设置::default(),
            工作区: crate::config_store::models::工作区文件::default(),
            集合: crate::config_store::models::集合文件::default(),
            环境: crate::config_store::models::环境文件::default(),
            历史: crate::config_store::models::历史文件::default(),
        }
    }

    #[test]
    fn 树增删改查() {
        let mut 存储 = 测试存储();
        // 根级新建文件夹
        let 文件夹id = 新建文件夹(&mut 存储, "", "测试目录").unwrap();
        assert_eq!(存储.集合.树.len(), 1);
        // 文件夹内新建请求
        let 请求id = 新建请求条目(
            &mut 存储,
            &文件夹id,
            "GET 示例",
            默认请求(),
        )
        .unwrap();
        assert_eq!(存储.集合.树[0].子节点计数(), 1);
        // 重命名
        重命名节点(&mut 存储, &请求id, "新名字").unwrap();
        // 删除请求与文件夹
        删除节点(&mut 存储, &请求id).unwrap();
        删除节点(&mut 存储, &文件夹id).unwrap();
        assert!(存储.集合.树.is_empty());
    }

    #[test]
    fn 保存请求条目按名称与路径覆盖或新建() {
        let mut 存储 = 测试存储();
        let 目录1 = 新建文件夹(&mut 存储, "", "目录1").unwrap();
        let 目录2 = 新建文件夹(&mut 存储, "", "目录2").unwrap();
        let 请求id = 新建请求条目(&mut 存储, &目录1, "原请求", 默认请求()).unwrap();

        // 名称与路径相同：覆盖同一个配置
        let mut 新请求 = 默认请求();
        新请求.url = "https://example.com/api".into();
        新请求.备注 = "测试备注".into();
        let 返回id = 保存请求条目(&mut 存储, &目录1, "原请求", 新请求.clone()).unwrap();
        assert_eq!(返回id, 请求id);
        assert_eq!(存储.集合.树[0].子节点计数(), 1);
        match &存储.集合.树[0] {
            集合节点::文件夹 { 子节点, .. } => match &子节点[0] {
                集合节点::请求 { 名称, 请求, .. } => {
                    assert_eq!(名称, "原请求");
                    assert_eq!(请求.备注, "测试备注");
                    assert_eq!(请求.url, "https://example.com/api");
                }
                _ => panic!("应为请求节点"),
            },
            _ => panic!("应为文件夹节点"),
        }

        // 路径不同、名称相同：视为新配置，原配置不动
        let mut 移动请求 = 默认请求();
        移动请求.url = "https://example.com/new".into();
        let 新id = 保存请求条目(&mut 存储, &目录2, "原请求", 移动请求.clone()).unwrap();
        assert_ne!(新id, 请求id);
        assert_eq!(存储.集合.树[0].子节点计数(), 1);
        assert_eq!(存储.集合.树[1].子节点计数(), 1);
        match &存储.集合.树[0] {
            集合节点::文件夹 { 子节点, .. } => match &子节点[0] {
                集合节点::请求 { 请求, .. } => {
                    assert_eq!(请求.url, "https://example.com/api");
                    assert_eq!(请求.备注, "测试备注");
                }
                _ => panic!("应为请求节点"),
            },
            _ => panic!("应为文件夹节点"),
        }

        // 路径相同、名称不同：视为新配置，原配置不动
        let 名称新id = 保存请求条目(&mut 存储, &目录1, "新名字", 默认请求()).unwrap();
        assert_ne!(名称新id, 请求id);
        assert_eq!(存储.集合.树[0].子节点计数(), 2);

        // 目标路径下已有同名配置：覆盖该配置而非重复新建
        let 覆盖id = 保存请求条目(&mut 存储, &目录1, "新名字", 默认请求()).unwrap();
        assert_eq!(覆盖id, 名称新id);
        assert_eq!(存储.集合.树[0].子节点计数(), 2);

        // 根路径下新建与覆盖
        let 根id = 保存请求条目(&mut 存储, "", "根请求", 默认请求()).unwrap();
        let 根覆盖id = 保存请求条目(&mut 存储, "", "根请求", 默认请求()).unwrap();
        assert_eq!(根id, 根覆盖id);
        assert_eq!(存储.集合.树.len(), 3);
    }

    #[test]
    fn 导入导出往返() {
        let mut 存储 = 测试存储();
        let 文件夹id = 新建文件夹(&mut 存储, "", "目录").unwrap();
        新建请求条目(
            &mut 存储,
            &文件夹id,
            "请求",
            默认请求(),
        )
        .unwrap();
        let 文本 = 导出集合(&存储).unwrap();
        // 清空后导入
        存储.集合.树.clear();
        let 数量 = 导入集合(&mut 存储, &文本).unwrap();
        assert_eq!(数量, 1);
        assert_eq!(存储.集合.树.len(), 1);
    }
}

/// 辅助：文件夹子节点计数（测试用）
#[cfg(test)]
impl 集合节点 {
    fn 子节点计数(&self) -> usize {
        match self {
            集合节点::文件夹 { 子节点, .. } => 计算节点数(子节点),
            集合节点::请求 { .. } => 0,
        }
    }
}

#[cfg(test)]
fn 计算节点数(节点: &[集合节点]) -> usize {
    let mut 数 = 0;
    for 节点 in 节点 {
        数 += 1 + 计算节点数(match 节点 {
            集合节点::文件夹 { 子节点, .. } => 子节点,
            集合节点::请求 { .. } => &[],
        });
    }
    数
}
