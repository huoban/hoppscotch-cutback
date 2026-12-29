//! WebSocket 协议层集成测试：本地回声服务验证连接、发送与接收。

use futures_util::{SinkExt, StreamExt};
use tokio::net::TcpListener;
use tokio_tungstenite::{accept_async, connect_async, tungstenite::Message};

/// 启动本地 WebSocket 回声服务器：收到消息原样返回
async fn 启动回显服务器() -> String {
    let 监听 = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let 端口 = 监听.local_addr().unwrap().port();
    tokio::spawn(async move {
        loop {
            if let Ok((流, _)) = 监听.accept().await {
                tokio::spawn(async move {
                    let mut ws = accept_async(流).await.unwrap();
                    while let Some(Ok(消息)) = ws.next().await {
                        if 消息.is_text() || 消息.is_binary() {
                            let _ = ws.send(消息).await;
                        } else {
                            break;
                        }
                    }
                });
            }
        }
    });
    format!("ws://127.0.0.1:{端口}")
}

#[tokio::test]
async fn 连接发送接收回显() {
    let 地址 = 启动回显服务器().await;
    let (mut 客户端, _) = connect_async(&地址).await.unwrap();

    // 发送文本
    客户端
        .send(Message::Text("你好 ApiDebug".into()))
        .await
        .unwrap();
    // 接收回显
    let 回显 = 客户端.next().await;
    match 回显 {
        Some(Ok(Message::Text(text))) => {
            assert_eq!(text, "你好 ApiDebug");
        }
        _ => panic!("预期收到文本回显"),
    }
}
