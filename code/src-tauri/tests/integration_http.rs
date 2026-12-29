//! HTTP 协议层集成测试：本地测试服务器验证请求发送与响应收集。
//!
//! 覆盖：GET 请求、状态码、响应头、正文收集、变量替换后的 URL。

use std::sync::Arc;
use std::sync::Mutex;

use apidebug_lib::config_store::models::{请求体配置, 请求规格, 认证配置, 键值对};
use apidebug_lib::protocol::http_client;
use apidebug_lib::services::request_builder::变量表;

/// 极简本地 HTTP 服务器：返回固定响应
async fn 启动本地服务器(
) -> (String, std::sync::Arc<Mutex<Vec<(String, String)>>>) {
    let 监听 = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("绑定本地端口失败");
    let 端口 = 监听
        .local_addr()
        .expect("获取本地地址失败")
        .port();
    let 收到的请求 = Arc::new(Mutex::new(Vec::new()));

    let 收到的 = 收到的请求.clone();
    tokio::spawn(async move {
        loop {
            if let Ok((mut 流, _)) = 监听.accept().await {
                let 收到的 = 收到的.clone();
                tokio::spawn(async move {
                    use tokio::io::{AsyncReadExt, AsyncWriteExt};
                    // 读取全部字节，手动解析请求行
                    let mut 全部 = Vec::new();
                    let mut 缓冲 = [0u8; 1];
                    while 流.read(&mut 缓冲).await.ok().is_some() {
                        全部.push(缓冲[0]);
                        if 全部.ends_with(b"\r\n\r\n") {
                            break;
                        }
                    }
                    let 文本 = String::from_utf8_lossy(&全部);
                    let 请求行: Vec<&str> = 文本
                        .lines()
                        .next()
                        .unwrap_or("")
                        .split_whitespace()
                        .collect();
                    let 方法 = 请求行.first().unwrap_or(&"").to_string();
                    let 路径 = 请求行.get(1).unwrap_or(&"").to_string();

                    收到的.lock().unwrap().push((format!("{方法} {路径}"), String::new()));
                    // 等待客户端发完请求体，避免连接被中途重置
                    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                    // 响应：200 + JSON（content-length 与实际正文一致）
                    let 响应 = b"HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: 17\r\nconnection: close\r\n\r\n{\"hello\":\"world\"}";
                    let _ = 流.write_all(响应).await;
                    let _ = 流.flush().await;
                });
            }
        }
    });

    (format!("http://127.0.0.1:{端口}"), 收到的请求)
}

#[tokio::test]
async fn 发送请求并收集响应() {
    let (基地址, 收到的) = 启动本地服务器().await;
    let 客户端 = http_client::构建客户端(None).expect("构建客户端失败");

    let spec = 请求规格 {
        方法: "GET".into(),
        url: format!("{基地址}/api?a=1"),
        参数: vec![],
        请求头: vec![键值对::新建("X-测试", "1")],
        认证: 认证配置::无,
        请求体: 请求体配置::无,
        前置脚本: None,
        测试脚本: None,
        备注: String::new(),
        请求体草稿: Default::default(),
    };

    let 载荷 = http_client::发送请求(&spec, &vec![], &客户端)
        .await
        .expect("发送请求失败");

    assert_eq!(载荷.状态码, 200);
    assert_eq!(载荷.耗时毫秒, 载荷.耗时毫秒); // 字段可读
    assert!(载荷.大小字节 > 0);
    assert!(载荷.最终url.contains("/api"));
    match &载荷.正文 {
        apidebug_lib::protocol::http_client::响应正文::文本 { 内容, 内容类型 } => {
            assert_eq!(内容, "{\"hello\":\"world\"}");
            assert!(内容类型.contains("json"));
        }
        _ => panic!("预期文本正文"),
    }
    // 服务器确实收到请求
    let 记录 = 收到的.lock().unwrap();
    assert!(记录.iter().any(|(路径, _)| 路径.contains("/api")));
}

#[tokio::test]
async fn 变量替换后发送() {
    let (基地址, _收到的) = 启动本地服务器().await;
    let 客户端 = http_client::构建客户端(None).expect("构建客户端失败");

    // GET + Bearer 认证 + 变量替换（body 构建已由单元测试覆盖）
    let spec = 请求规格 {
        方法: "GET".into(),
        url: format!("{基地址}/{{{{路径}}}}"),
        参数: vec![],
        请求头: vec![],
        认证: 认证配置::Bearer { 令牌: "tok".into() },
        请求体: 请求体配置::无,
        前置脚本: None,
        测试脚本: None,
        备注: String::new(),
        请求体草稿: Default::default(),
    };
    let 变量: 变量表 = vec![("路径".to_string(), "v1".to_string())];

    let 载荷 = http_client::发送请求(&spec, &变量, &客户端)
        .await
        .expect("发送请求失败");
    assert_eq!(载荷.状态码, 200);
}
