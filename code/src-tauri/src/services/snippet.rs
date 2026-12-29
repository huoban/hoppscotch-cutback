//! 代码片段生成服务：输入请求规格，输出常用语言格式。
//!
//! 支持：cURL、fetch、axios、Python requests、Go net/http、Rust reqwest。
//! 纯字符串模板生成，无外部依赖。

use crate::config_store::models::{请求体配置, 请求规格, 认证配置};
use crate::services::request_builder::{base64_encode, 拼接查询参数};

/// 生成代码片段
pub fn 生成(规格: &请求规格, 语言: &str) -> String {
    match 语言 {
        "curl" => 生成Curl(规格),
        "fetch" => 生成Fetch(规格),
        "axios" => 生成Axios(规格),
        "python" => 生成Python(规格),
        "go" => 生成Go(规格),
        "rust" => 生成Rust(规格),
        _ => format!("不支持的语言：{语言}"),
    }
}

/// 求值后的请求地址（Query 参数与查询参数形式的 API Key 拼接进 URL）
fn 求值地址(规格: &请求规格) -> String {
    // 与前端发送前一致：过滤未启用行与键值全空行
    let mut 参数: Vec<(String, String)> = 规格
        .参数
        .iter()
        .filter(|项| 项.启用 && (!项.键.is_empty() || !项.值.is_empty()))
        .map(|项| (项.键.clone(), 项.值.clone()))
        .collect();
    if let 认证配置::ApiKey {
        键名,
        键值,
        添加到,
    } = &规格.认证
    {
        if 添加到 == "查询参数" && !键名.is_empty() {
            参数.push((键名.clone(), 键值.clone()));
        }
    }
    拼接查询参数(规格.url.clone(), &参数)
}

/// 完整请求头：启用项 + 认证注入（Bearer / Basic / 请求头形式 API Key）
fn 全部请求头(规格: &请求规格) -> Vec<(String, String)> {
    let mut 头: Vec<(String, String)> = 规格
        .请求头
        .iter()
        .filter(|项| 项.启用 && !项.键.is_empty())
        .map(|项| (项.键.clone(), 项.值.clone()))
        .collect();
    match &规格.认证 {
        认证配置::无 => {}
        认证配置::Bearer { 令牌 } => {
            if !令牌.is_empty() {
                头.push(("Authorization".into(), format!("Bearer {令牌}")));
            }
        }
        认证配置::基础 { 用户名, 密码 } => {
            if !用户名.is_empty() {
                let 凭据 = base64_encode(format!("{用户名}:{密码}").as_bytes());
                头.push(("Authorization".into(), format!("Basic {凭据}")));
            }
        }
        认证配置::ApiKey {
            键名,
            键值,
            添加到,
        } => {
            if 添加到 != "查询参数" && !键名.is_empty() {
                头.push((键名.clone(), 键值.clone()));
            }
        }
    }
    头
}

/// 请求体文本（cURL -d 等使用）
fn 请求体文本(规格: &请求规格) -> Option<String> {
    match &规格.请求体 {
        请求体配置::Json { 内容 } => Some(内容.clone()),
        请求体配置::原始 { 内容, .. } => Some(内容.clone()),
        请求体配置::Url编码 { 字段 } => Some(
            字段
                .iter()
                .filter(|项| 项.启用)
                .map(|项| format!("{}={}", 项.键, 项.值))
                .collect::<Vec<_>>()
                .join("&"),
        ),
        请求体配置::表单 { 字段 } => Some(
            字段
                .iter()
                .filter(|项| 项.启用)
                .map(|项| format!("{}={}", 项.键, 项.值))
                .collect::<Vec<_>>()
                .join("&"),
        ),
        请求体配置::无 => None,
    }
}

/// shell 单引号字面量转义
fn shell引号(文本: &str) -> String {
    文本.replace('\'', "'\\''")
}

/// 单引号字符串转义（JS/Python/Rust 等单引号字面量）
fn 单引号转义(文本: &str) -> String {
    文本
        .replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

/// Go 双引号字符串转义
fn Go字符串(文本: &str) -> String {
    文本
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

/// cURL 命令
fn 生成Curl(规格: &请求规格) -> String {
    let 地址 = 求值地址(规格);
    let mut 命令 = format!("curl -X {} '{}'", 规格.方法, shell引号(&地址));
    for (键, 值) in 全部请求头(规格) {
        命令.push_str(&format!(
            " -H '{}: {}'",
            shell引号(&键),
            shell引号(&值)
        ));
    }
    if let Some(体) = 请求体文本(规格) {
        命令.push_str(&format!(" -d '{}'", shell引号(&体)));
    }
    命令
}

/// JavaScript fetch
fn 生成Fetch(规格: &请求规格) -> String {
    let 地址 = 求值地址(规格);
    let 头行: Vec<String> = 全部请求头(规格)
        .iter()
        .map(|(键, 值)| {
            format!(
                "    '{}': '{}'",
                单引号转义(键),
                单引号转义(值)
            )
        })
        .collect();
    let mut 代码 = format!(
        "const 响应 = await fetch('{}', {{\n  method: '{}',\n  headers: {{\n{}\n  }}",
        单引号转义(&地址),
        单引号转义(&规格.方法),
        头行.join(",\n"),
    );
    if let Some(体) = 请求体文本(规格) {
        代码.push_str(&format!(",\n  body: '{}'", 单引号转义(&体)));
    }
    代码.push_str("\n});\nconst 数据 = await 响应.json();");
    代码
}

/// JavaScript axios
fn 生成Axios(规格: &请求规格) -> String {
    let 地址 = 求值地址(规格);
    let 头行: Vec<String> = 全部请求头(规格)
        .iter()
        .map(|(键, 值)| {
            format!(
                "      '{}': '{}'",
                单引号转义(键),
                单引号转义(值)
            )
        })
        .collect();
    let mut 代码 = format!(
        "import axios from 'axios';\n\nconst 响应 = await axios({{\n  method: '{}',\n  url: '{}',\n  headers: {{\n{}\n  }}",
        单引号转义(&规格.方法),
        单引号转义(&地址),
        头行.join(",\n"),
    );
    if let Some(体) = 请求体文本(规格) {
        代码.push_str(&format!(",\n  data: '{}'", 单引号转义(&体)));
    }
    代码.push_str("\n});");
    代码
}

/// Python requests
fn 生成Python(规格: &请求规格) -> String {
    let 地址 = 求值地址(规格);
    let 头行: Vec<String> = 全部请求头(规格)
        .iter()
        .map(|(键, 值)| {
            format!(
                "        '{}': '{}',",
                单引号转义(键),
                单引号转义(值)
            )
        })
        .collect();
    let mut 代码 = String::from("import requests\n\n");
    代码.push_str(&format!(
        "响应 = requests.request(\n    method='{}',\n    url='{}',\n    headers={{\n{}\n    }}",
        单引号转义(&规格.方法),
        单引号转义(&地址),
        头行.join("\n"),
    ));
    if let Some(体) = 请求体文本(规格) {
        代码.push_str(&format!(",\n    data='{}'", 单引号转义(&体)));
    }
    代码.push_str("\n)\nprint(响应.status_code)");
    代码
}

/// Go net/http
fn 生成Go(规格: &请求规格) -> String {
    let 地址 = 求值地址(规格);
    let 体 = 请求体文本(规格);
    let mut 导入 = vec!["\"fmt\"", "\"net/http\""];
    if 体.is_some() {
        导入.push("\"strings\"");
    }
    let mut 代码 = format!(
        "package main\n\nimport (\n\t{}\n)\n\nfunc main() {{\n\turl := \"{}\"\n",
        导入.join("\n\t"),
        Go字符串(&地址),
    );
    if let Some(体文本) = &体 {
        代码.push_str(&format!(
            "\tbody := strings.NewReader(\"{}\")\n",
            Go字符串(体文本)
        ));
    }
    let 体参数 = if 体.is_some() { "body" } else { "nil" };
    代码.push_str(&format!(
        "\treq, err := http.NewRequest(\"{}\", url, {})\n\tif err != nil {{\n\t\tpanic(err)\n\t}}\n",
        Go字符串(&规格.方法),
        体参数,
    ));
    for (键, 值) in 全部请求头(规格) {
        代码.push_str(&format!(
            "\treq.Header.Set(\"{}\", \"{}\")\n",
            Go字符串(&键),
            Go字符串(&值)
        ));
    }
    代码.push_str(
        "\tresp, err := http.DefaultClient.Do(req)\n\tif err != nil {\n\t\tpanic(err)\n\t}\n\tdefer resp.Body.Close()\n\tfmt.Println(resp.StatusCode)\n}",
    );
    代码
}

/// Rust reqwest
fn 生成Rust(规格: &请求规格) -> String {
    let 地址 = 求值地址(规格);
    let mut 代码 = String::from("async fn run() -> Result<(), Box<dyn std::error::Error>> {\n");
    代码.push_str(&format!(
        "    let 响应 = reqwest::Client::new()\n        .request(reqwest::Method::{}, {:?})",
        规格.方法, 地址,
    ));
    for (键, 值) in 全部请求头(规格) {
        代码.push_str(&format!("\n        .header({:?}, {:?})", 键, 值));
    }
    if let Some(体) = 请求体文本(规格) {
        代码.push_str(&format!("\n        .body({:?})", 体));
    }
    代码.push_str("\n        .send()\n        .await?\n        .text()\n        .await?;\n    Ok(())\n}");
    代码
}

#[cfg(test)]
mod 测试 {
    use super::*;
    use crate::config_store::models::*;

    fn 测试规格() -> 请求规格 {
        请求规格 {
            方法: "POST".into(),
            url: "https://api.example.com/users".into(),
            参数: vec![键值对::新建("q", "test")],
            请求头: vec![键值对::新建("Content-Type", "application/json")],
            认证: 认证配置::Bearer { 令牌: "tok123".into() },
            请求体: 请求体配置::Json {
                内容: "{\"name\":\"test\"}".into(),
            },
            前置脚本: None,
            测试脚本: None,
            备注: String::new(),
            请求体草稿: Default::default(),
        }
    }

    #[test]
    fn curl_包含方法与请求体() {
        let 规格 = 测试规格();
        let 片段 = 生成(&规格, "curl");
        assert!(片段.contains("-X POST"));
        assert!(片段.contains("https://api.example.com/users"));
        assert!(片段.contains("-d"));
        assert!(片段.contains("Authorization: Bearer tok123"));
    }

    #[test]
    fn fetch_包含方法与地址() {
        let 规格 = 测试规格();
        let 片段 = 生成(&规格, "fetch");
        assert!(片段.contains("method: 'POST'"));
        assert!(片段.contains("https://api.example.com/users"));
        assert!(片段.contains("Authorization"));
    }

    #[test]
    fn python_包含请求库() {
        let 规格 = 测试规格();
        let 片段 = 生成(&规格, "python");
        assert!(片段.contains("import requests"));
        assert!(片段.contains("method='POST'"));
        // Bearer 认证合并进 headers，不产生重复 headers 关键字参数
        assert_eq!(片段.matches("headers=").count(), 1);
        assert!(片段.contains("Bearer tok123"));
    }

    #[test]
    fn go_包含包声明与请求体() {
        let 规格 = 测试规格();
        let 片段 = 生成(&规格, "go");
        assert!(片段.contains("package main"));
        assert!(片段.contains("http.NewRequest"));
        assert!(片段.contains("strings.NewReader"));
        assert!(片段.contains("\"strings\""));
    }

    #[test]
    fn rust_包含reqwest() {
        let 规格 = 测试规格();
        let 片段 = 生成(&规格, "rust");
        assert!(片段.contains("reqwest::Client::new()"));
        assert!(片段.contains("Method::POST"));
        assert!(片段.contains("Authorization"));
    }

    #[test]
    fn axios_包含axios导入() {
        let 规格 = 测试规格();
        let 片段 = 生成(&规格, "axios");
        assert!(片段.contains("import axios"));
        assert!(片段.contains("method: 'POST'"));
    }

    #[test]
    fn 查询参数ApiKey拼接到地址() {
        let mut 规格 = 测试规格();
        规格.认证 = 认证配置::ApiKey {
            键名: "api_key".into(),
            键值: "k1".into(),
            添加到: "查询参数".into(),
        };
        let 片段 = 生成(&规格, "curl");
        assert!(片段.contains("https://api.example.com/users?q=test&api_key=k1"));
    }

    #[test]
    fn 查询参数拼接到各语言地址() {
        let mut 规格 = 测试规格();
        规格.方法 = "GET".into();
        规格.参数 = vec![
            键值对::新建("a", "1"),
            键值对::新建("b", "2 3"),
            键值对 {
                键: "停用".into(),
                值: "x".into(),
                启用: false,
            },
            键值对::新建("", ""),
        ];
        for 语言 in ["curl", "fetch", "axios", "python", "go", "rust"] {
            let 片段 = 生成(&规格, 语言);
            assert!(
                片段.contains("https://api.example.com/users?a=1&b=2%203"),
                "{语言} 片段缺少查询参数：{片段}"
            );
            assert!(!片段.contains("停用"), "{语言} 片段不应包含未启用参数");
        }
    }
}
