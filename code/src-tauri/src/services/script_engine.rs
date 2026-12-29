//! 受限脚本引擎：boa_engine 隔离上下文执行 Pre-Request 与 Test 脚本。
//!
//! 仅暴露受限全局：
//! - env：getVariable / setVariable（环境变量读写）
//! - request：getHeader / setHeader（请求头微调）
//! - response：status / bodyText / headers（测试脚本读取响应）
//! - test：expect(条件, 说明)（断言收集）
//!
//! 不暴露文件系统与任意网络访问；使用线程局部状态与函数指针注册（无 unsafe 捕获），
//! 设置循环迭代上限 + 通道超时双重保护，超时或异常返回中文错误。

use std::cell::RefCell;
use std::collections::HashMap;
use std::time::Duration;

use anyhow::Result;
use boa_engine::object::ObjectInitializer;
use boa_engine::prelude::NativeFunction;
use boa_engine::vm::RuntimeLimits;
use boa_engine::{js_string, property::Attribute, Context, JsError, JsNativeError, JsResult, JsValue, Source};

/// 断言结果
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct 断言结果 {
    /// 断言说明（用户提供的说明文本）
    pub 表达式: String,
    /// 是否通过
    pub 通过: bool,
    /// 失败说明
    pub 说明: String,
}

/// 脚本执行环境：变量表、响应信息与请求头
pub struct 脚本环境 {
    /// 环境变量表（变量名 -> 值）
    pub 变量: HashMap<String, String>,
    /// 当前响应状态码（测试脚本用）
    pub 响应状态码: Option<u16>,
    /// 当前响应正文（测试脚本用；二进制为 base64）
    pub 响应正文: String,
    /// 当前响应头（测试脚本用）
    pub 响应头: Vec<(String, String)>,
    /// 请求头表（前置脚本可追加）
    pub 请求头: Vec<(String, String)>,
}

impl 脚本环境 {
    /// 从变量键值对构造（环境变量）
    pub fn 新建(变量: &[(String, String)]) -> Self {
        脚本环境 {
            变量: 变量.iter().cloned().collect(),
            响应状态码: None,
            响应正文: String::new(),
            响应头: Vec::new(),
            请求头: Vec::new(),
        }
    }
}

// ---- 线程局部状态（每个脚本执行线程独立） ----
thread_local! {
    static 当前变量: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    static 当前请求头: RefCell<Vec<(String, String)>> = RefCell::new(Vec::new());
    static 当前断言: RefCell<Vec<断言结果>> = RefCell::new(Vec::new());
}

/// 宿主错误：中文消息包装为 JsError
fn 宿主错误(消息: &str) -> JsError {
    JsError::from(JsNativeError::typ().with_message(消息))
}

/// 参数转 Rust 字符串
fn 参数文本(参数: &[JsValue], 序: usize, 上下文: &mut Context) -> JsResult<String> {
    参数[序]
        .to_string(上下文)
        .map(|值| 值.to_std_string().unwrap_or_default())
}

// ---- 宿主函数（函数指针，读取线程局部状态） ----

fn env_get(_this: &JsValue, 参数: &[JsValue], 上下文: &mut Context) -> JsResult<JsValue> {
    if 参数.len() != 1 {
        return Err(宿主错误("getVariable 需要 1 个参数"));
    }
    let 名 = 参数文本(参数, 0, 上下文)?;
    let 值 = 当前变量.with(|表| 表.borrow().get(&名).cloned().unwrap_or_default());
    Ok(JsValue::from(boa_engine::JsString::from(&值[..])))
}

fn env_set(_this: &JsValue, 参数: &[JsValue], 上下文: &mut Context) -> JsResult<JsValue> {
    if 参数.len() != 2 {
        return Err(宿主错误("setVariable 需要 2 个参数"));
    }
    let 名 = 参数文本(参数, 0, 上下文)?;
    let 值 = 参数文本(参数, 1, 上下文)?;
    当前变量.with(|表| {
        表.borrow_mut().insert(名, 值);
    });
    Ok(JsValue::undefined())
}

fn request_get_header(_this: &JsValue, 参数: &[JsValue], 上下文: &mut Context) -> JsResult<JsValue> {
    if 参数.len() != 1 {
        return Err(宿主错误("getHeader 需要 1 个参数"));
    }
    let 名 = 参数文本(参数, 0, 上下文)?;
    let 值 = 当前请求头.with(|表| {
        表.borrow()
            .iter()
            .find(|(键, _)| 键.eq_ignore_ascii_case(&名))
            .map(|(_, 值)| 值.clone())
            .unwrap_or_default()
    });
    Ok(JsValue::from(boa_engine::JsString::from(&值[..])))
}

fn request_set_header(_this: &JsValue, 参数: &[JsValue], 上下文: &mut Context) -> JsResult<JsValue> {
    if 参数.len() != 2 {
        return Err(宿主错误("setHeader 需要 2 个参数"));
    }
    let 键 = 参数文本(参数, 0, 上下文)?;
    let 值 = 参数文本(参数, 1, 上下文)?;
    当前请求头.with(|表| {
        表.borrow_mut().push((键, 值));
    });
    Ok(JsValue::undefined())
}

fn test_expect(_this: &JsValue, 参数: &[JsValue], 上下文: &mut Context) -> JsResult<JsValue> {
    if 参数.is_empty() {
        return Err(宿主错误("expect 至少需要条件"));
    }
    let 通过 = 参数[0].to_boolean();
    // 第二个参数为可读说明（用户提供的断言描述）
    let 说明 = if 参数.len() > 1 {
        参数文本(参数, 1, 上下文)?
    } else {
        String::from("条件判断")
    };
    当前断言.with(|表| {
        表.borrow_mut().push(断言结果 {
            表达式: 说明.clone(),
            通过,
            说明: if 通过 {
                String::new()
            } else {
                format!("断言失败：{说明}")
            },
        });
    });
    Ok(JsValue::undefined())
}

/// 执行脚本（通道超时 + 循环迭代上限保护）
///
/// 参数：脚本代码、环境、超时毫秒。返回断言结果列表。
pub fn 执行(
    代码: &str,
    环境: &mut 脚本环境,
    超时毫秒: u64,
) -> Result<Vec<断言结果>> {
    if 代码.trim().is_empty() {
        return Ok(Vec::new());
    }

    let 输入代码 = 代码.to_string();
    let 输入变量 = 环境.变量.clone();
    let 输入请求头 = 环境.请求头.clone();
    let 响应状态码 = 环境.响应状态码;
    let 响应正文 = 环境.响应正文.clone();
    let 响应头 = 环境.响应头.clone();

    // 通道传递结果：超时则放弃等待（线程受循环上限约束会自然结束）
    let (发送端, 接收端) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let 产出 = 执行内部(
            输入代码,
            输入变量,
            输入请求头,
            响应状态码,
            响应正文,
            响应头,
        );
        let _ = 发送端.send(产出);
    });

    match 接收端.recv_timeout(Duration::from_millis(超时毫秒.max(100))) {
        Ok(产出) => {
            if let Some(错误) = 产出.错误 {
                return Err(anyhow::anyhow!("{错误}"));
            }
            // 回写脚本对变量与请求头的修改
            环境.变量 = 产出.变量;
            环境.请求头 = 产出.请求头;
            Ok(产出.断言)
        }
        Err(_) => Err(anyhow::anyhow!(
            "脚本执行超时（{} ms），已中止",
            超时毫秒
        )),
    }
}

/// 单次脚本执行产出
struct 执行产出 {
    断言: Vec<断言结果>,
    变量: HashMap<String, String>,
    请求头: Vec<(String, String)>,
    错误: Option<String>,
}

/// 脚本线程内部：构建受限上下文并执行脚本
fn 执行内部(
    代码: String,
    变量: HashMap<String, String>,
    请求头: Vec<(String, String)>,
    响应状态码: Option<u16>,
    响应正文: String,
    响应头: Vec<(String, String)>,
) -> 执行产出 {
    // 初始化线程局部状态
    当前变量.with(|表| *表.borrow_mut() = 变量);
    当前请求头.with(|表| *表.borrow_mut() = 请求头);
    当前断言.with(|表| 表.borrow_mut().clear());

    let mut 上下文 = Context::default();
    // 运行时限制：防止死循环与过度递归（超时外再兜底，保证后台线程可自行结束）
    let mut 限制 = RuntimeLimits::default();
    限制.set_loop_iteration_limit(5_000_000);
    限制.set_recursion_limit(200);
    上下文.set_runtime_limits(限制);

    if let Err(错误) = 注册全局对象(&mut 上下文, 响应状态码, &响应正文, &响应头) {
        return 执行产出 {
            断言: Vec::new(),
            变量: HashMap::new(),
            请求头: Vec::new(),
            错误: Some(format!("注册脚本全局对象失败：{错误}")),
        };
    }

    let 执行错误 = 上下文
        .eval(Source::from_bytes(代码.as_bytes()))
        .err()
        .map(|e| format!("脚本执行出错（检查语法与调用）：{e}"));

    let 断言 = 当前断言.with(|表| 表.borrow().clone());
    let 变量结果 = 当前变量.with(|表| 表.borrow().clone());
    let 请求头结果 = 当前请求头.with(|表| 表.borrow().clone());

    执行产出 {
        断言,
        变量: 变量结果,
        请求头: 请求头结果,
        错误: 执行错误,
    }
}

/// 注册 env / request / response / test 四个受限全局对象
fn 注册全局对象(
    上下文: &mut Context,
    响应状态码: Option<u16>,
    响应正文: &str,
    响应头: &[(String, String)],
) -> std::result::Result<(), String> {
    // ---- env ----
    let mut env初始化 = ObjectInitializer::new(上下文);
    env初始化
        .function(NativeFunction::from_fn_ptr(env_get), js_string!("getVariable"), 1)
        .function(NativeFunction::from_fn_ptr(env_set), js_string!("setVariable"), 2);
    let env对象 = env初始化.build();
    上下文
        .global_object()
        .set(js_string!("env"), env对象, false, 上下文)
        .map_err(|e| format!("注册 env 对象失败：{e}"))?;

    // ---- request ----
    let mut request初始化 = ObjectInitializer::new(上下文);
    request初始化
        .function(NativeFunction::from_fn_ptr(request_get_header), js_string!("getHeader"), 1)
        .function(NativeFunction::from_fn_ptr(request_set_header), js_string!("setHeader"), 2);
    let request对象 = request初始化.build();
    上下文
        .global_object()
        .set(js_string!("request"), request对象, false, 上下文)
        .map_err(|e| format!("注册 request 对象失败：{e}"))?;

    // ---- response（status / bodyText / headers） ----
    // 先构建 headers 对象，再构建 response（ObjectInitializer 独占借用上下文）
    let mut 头初始化 = ObjectInitializer::new(上下文);
    for (键, 值) in 响应头 {
        头初始化.property(
            boa_engine::JsString::from(&键.to_lowercase()[..]),
            JsValue::from(boa_engine::JsString::from(&值[..])),
            Attribute::all(),
        );
    }
    let 头对象 = 头初始化.build();

    let mut response初始化 = ObjectInitializer::new(上下文);
    response初始化.property(
        js_string!("status"),
        JsValue::from(响应状态码.unwrap_or(0)),
        Attribute::all(),
    );
    response初始化.property(
        js_string!("bodyText"),
        JsValue::from(boa_engine::JsString::from(响应正文)),
        Attribute::all(),
    );
    response初始化.property(js_string!("headers"), JsValue::from(头对象), Attribute::all());
    let response对象 = response初始化.build();
    上下文
        .global_object()
        .set(js_string!("response"), response对象, false, 上下文)
        .map_err(|e| format!("注册 response 对象失败：{e}"))?;

    // ---- test ----
    let mut test初始化 = ObjectInitializer::new(上下文);
    test初始化.function(NativeFunction::from_fn_ptr(test_expect), js_string!("expect"), 2);
    let test对象 = test初始化.build();
    上下文
        .global_object()
        .set(js_string!("test"), test对象, false, 上下文)
        .map_err(|e| format!("注册 test 对象失败：{e}"))?;

    Ok(())
}

#[cfg(test)]
mod 测试 {
    use super::*;

    #[test]
    fn 前置脚本修改变量与请求头() {
        let mut 环境 = 脚本环境::新建(&[("主机".to_string(), "http://x".to_string())]);
        let 结果 = 执行(
            "env.setVariable('令牌', 'abc123');\nrequest.setHeader('X-Extra', '1');",
            &mut 环境,
            2000,
        )
        .unwrap();
        assert!(结果.is_empty());
        assert_eq!(环境.变量.get("令牌").map(String::as_str), Some("abc123"));
        assert_eq!(环境.请求头.len(), 1);
    }

    #[test]
    fn 测试脚本断言收集与说明() {
        let mut 环境 = 脚本环境::新建(&[]);
        环境.响应状态码 = Some(200);
        环境.响应正文 = "{\"ok\":true}".to_string();
        环境.响应头 = vec![("Content-Type".to_string(), "application/json".to_string())];
        let 结果 = 执行(
            "test.expect(response.status === 200, '状态码应为 200');\ntest.expect(response.bodyText.includes('ok'), '正文应包含 ok');\ntest.expect(response.headers['content-type'].includes('json'), '响应头应为 json');",
            &mut 环境,
            2000,
        )
        .unwrap();
        assert_eq!(结果.len(), 3);
        assert!(结果.iter().all(|项| 项.通过));
        assert_eq!(结果[0].表达式, "状态码应为 200");
    }

    #[test]
    fn 断言失败被记录() {
        let mut 环境 = 脚本环境::新建(&[]);
        环境.响应状态码 = Some(404);
        let 结果 = 执行(
            "test.expect(response.status === 200, '状态码应为 200');",
            &mut 环境,
            2000,
        )
        .unwrap();
        assert_eq!(结果.len(), 1);
        assert!(!结果[0].通过);
        assert!(结果[0].说明.contains("状态码应为 200"));
    }

    #[test]
    fn 脚本语法错误返回中文错误() {
        let mut 环境 = 脚本环境::新建(&[]);
        let 错误 = 执行("let = ;", &mut 环境, 2000).unwrap_err();
        assert!(错误.to_string().contains("脚本执行出错"));
    }

    #[test]
    fn 死循环被循环上限或超时终止() {
        let mut 环境 = 脚本环境::新建(&[]);
        let 开始 = std::time::Instant::now();
        let 结果 = 执行("while (true) {}", &mut 环境, 500);
        assert!(结果.is_err());
        // 应在超时附近返回，而不是永久卡死
        assert!(开始.elapsed().as_secs() < 5);
    }
}
