//! cURL 导入解析：解析常见 flag 为请求规格。
//!
//! 支持：-X（方法）、-H（请求头）、-d / --data-raw（请求体）、-u（Basic 认证）、--url（地址）。
//! 解析失败返回中文错误，不静默产出半成品请求。

use anyhow::Result;

use crate::config_store::models::{认证配置, 请求体配置, 请求规格, 键值对};

/// 解析 cURL 命令为请求规格
pub fn 解析(命令: &str) -> Result<请求规格> {
    let 命令 = 命令.trim();
    if !命令.starts_with("curl") {
        anyhow::bail!("不是有效的 cURL 命令（须以 curl 开头）");
    }

    let mut 方法 = "GET".to_string();
    let mut 显式方法 = false;
    let mut url = String::new();
    let mut 请求头: Vec<键值对> = Vec::new();
    let mut 请求体: Option<String> = None;
    let mut 基础用户: Option<String> = None;
    let mut 基础密码 = String::new();

    // 分词：尊重单引号与双引号包裹
    let 参数 = 分词(命令)?;

    let mut 索引 = 1; // 跳过 "curl"
    while 索引 < 参数.len() {
        let 项 = 参数[索引].as_str();
        match 项 {
            "-X" => {
                索引 += 1;
                if 索引 < 参数.len() {
                    方法 = 参数[索引].trim_matches('\'').to_string();
                    显式方法 = true;
                }
            }
            "-H" => {
                索引 += 1;
                if 索引 < 参数.len() {
                    let 头 = 参数[索引].trim_matches('\'').to_string();
                    if let Some((键, 值)) = 头.split_once(':') {
                        请求头.push(键值对::新建(键.trim(), 值.trim().to_string()));
                    }
                }
            }
            "-d" | "--data-raw" | "--data" => {
                索引 += 1;
                if 索引 < 参数.len() {
                    请求体 = Some(参数[索引].trim_matches('\'').to_string());
                }
            }
            "-u" => {
                索引 += 1;
                if 索引 < 参数.len() {
                    let 凭据 = 参数[索引].trim_matches('\'').to_string();
                    if let Some((用户, 密码)) = 凭据.split_once(':') {
                        基础用户 = Some(用户.to_string());
                        基础密码 = 密码.to_string();
                    } else {
                        基础用户 = Some(凭据);
                    }
                }
            }
            "--url" => {
                索引 += 1;
                if 索引 < 参数.len() {
                    url = 参数[索引].trim_matches('\'').to_string();
                }
            }
            _ => {
                // 未识别参数：可能是裸 URL
                if url.is_empty() && (项.starts_with("http://") || 项.starts_with("https://")) {
                    url = 项.trim_matches('\'').to_string();
                }
            }
        }
        索引 += 1;
    }

    if url.is_empty() {
        anyhow::bail!("cURL 命令缺少 URL（用 --url 或裸地址指定）");
    }

    // curl 传入 -d 且未显式指定 -X 时默认使用 POST
    if !显式方法 && 请求体.is_some() {
        方法 = "POST".to_string();
    }

    // 推断请求体类型
    let 请求体配置 = if let Some(体) = 请求体 {
        if 请求头
            .iter()
            .any(|头| 头.键.eq_ignore_ascii_case("content-type") && 头.值.contains("json"))
        {
            请求体配置::Json { 内容: 体 }
        } else {
            请求体配置::原始 {
                内容: 体,
                文本类型: "text/plain".to_string(),
            }
        }
    } else {
        请求体配置::无
    };

    // 认证配置
    let 认证 = if let Some(用户) = 基础用户 {
        认证配置::基础 {
            用户名: 用户,
            密码: 基础密码,
        }
    } else {
        认证配置::无
    };

    Ok(请求规格 {
        方法,
        url,
        参数: Vec::new(),
        请求头,
        认证,
        请求体: 请求体配置,
        前置脚本: None,
        测试脚本: None,
        备注: String::new(),
        请求体草稿: Default::default(),
    })
}

/// 简易分词：空格分隔，尊重单/双引号包裹
fn 分词(命令: &str) -> Result<Vec<String>> {
    let mut 结果 = Vec::new();
    let mut 当前 = String::new();
    let mut 引号: Option<char> = None;
    let mut 转义 = false;

    for 字符 in 命令.chars() {
        if 转义 {
            当前.push(字符);
            转义 = false;
            continue;
        }
        if 字符 == '\\' && 引号.is_some() {
            转义 = true;
            continue;
        }
        match 引号 {
            Some(引) if 字符 == 引 => {
                引号 = None;
                结果.push(当前.clone());
                当前.clear();
            }
            None if 字符 == '\'' || 字符 == '"' => {
                引号 = Some(字符);
            }
            None if 字符.is_whitespace() => {
                if !当前.is_empty() {
                    结果.push(当前.clone());
                    当前.clear();
                }
            }
            _ => 当前.push(字符),
        }
    }
    if !当前.is_empty() {
        结果.push(当前);
    }
    if 引号.is_some() {
        anyhow::bail!("cURL 命令引号不匹配");
    }
    Ok(结果)
}

#[cfg(test)]
mod 测试 {
    use super::*;

    #[test]
    fn 解析基础() {
        let 规格 = 解析("curl -X POST https://api.example.com/users -H 'Content-Type: application/json' -d '{\"a\":1}'").unwrap();
        assert_eq!(规格.方法, "POST");
        assert_eq!(规格.url, "https://api.example.com/users");
        assert_eq!(规格.请求头.len(), 1);
        assert!(matches!(规格.请求体, 请求体配置::Json { .. }));
    }

    #[test]
    fn 解析基本认证() {
        let 规格 = 解析("curl -u admin:pass https://api.example.com").unwrap();
        assert!(matches!(规格.认证, 认证配置::基础 { .. }));
    }

    #[test]
    fn 解析失败返回错误() {
        assert!(解析("wget https://example.com").is_err());
        assert!(解析("curl").is_err());
    }

    #[test]
    fn 仅data时推断为POST() {
        let 规格 = 解析("curl https://api.example.com -d 'a=1'").unwrap();
        assert_eq!(规格.方法, "POST");
    }
}
