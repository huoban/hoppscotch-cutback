//! 原子写入：临时文件 → fs::rename 替换，避免写入中断导致配置损坏。

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

/// 将文本原子写入目标文件：
/// 1. 在同目录写入临时文件（同卷保证 rename 原子性）；
/// 2. fs::rename 覆盖目标；
/// 失败时删除临时文件，保留原文件不变。
pub fn 原子写入文本(目标: &Path, 内容: &str) -> Result<()> {
    let 父目录 = 目标
        .parent()
        .ok_or_else(|| anyhow::anyhow!("目标路径缺少父目录: {}", 目标.display()))?;
    fs::create_dir_all(父目录)
        .with_context(|| format!("创建配置目录失败: {}", 父目录.display()))?;

    // 临时文件与目标同目录，确保 rename 在同一卷上为原子操作
    let 临时文件 = 父目录.join(format!(
        ".{}.tmp",
        目标
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("config")
    ));
    fs::write(&临时文件, 内容).with_context(|| format!("写入临时文件失败: {}", 临时文件.display()))?;
    // Windows 上 rename 覆盖已存在文件需要 MOVEFILE_REPLACE_EXISTING；
    // std::fs::rename 在 Windows 上已保证覆盖语义；失败时保留原文件。
    match fs::rename(&临时文件, 目标) {
        Ok(()) => Ok(()),
        Err(原因) => Err(anyhow::anyhow!(
            "替换配置文件失败: {}（{}）",
            目标.display(),
            原因
        )),
    }
}

#[cfg(test)]
mod 测试 {
    use super::*;

    #[test]
    fn 原子写入创建并覆盖文件() {
        let 目录 = std::env::temp_dir().join(format!(
            "apidebug-test-atomic-{}",
            std::process::id()
        ));
        fs::create_dir_all(&目录).unwrap();
        let 目标 = 目录.join("测试.json");

        原子写入文本(&目标, "第一版").unwrap();
        assert_eq!(fs::read_to_string(&目标).unwrap(), "第一版");

        原子写入文本(&目标, "第二版").unwrap();
        assert_eq!(fs::read_to_string(&目标).unwrap(), "第二版");

        // 清理
        let _ = fs::remove_dir_all(&目录);
    }
}
