//! ApiDebug 库入口：Tauri 应用构建与命令注册。
//!
//! 启动流程：配置检测（config_store）→ 单实例插件 → Tauri Builder → 主窗口。
//! 配置检测失败时弹出中文错误并退出，不静默降级。

pub mod commands;
pub mod config_store;
pub mod protocol;
pub mod services;

use tauri::Manager;

/// Windows 原生 MessageBox（启动配置检测失败时弹窗提示）
#[cfg(windows)]
fn 弹窗提示(标题: &str, 文本: &str) {
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(
            hwnd: *const core::ffi::c_void,
            text: *const u16,
            title: *const u16,
            ty: u32,
        ) -> i32;
    }
    fn 转宽(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }
    unsafe {
        MessageBoxW(
            core::ptr::null(),
            转宽(文本).as_ptr(),
            转宽(标题).as_ptr(),
            0x40, // MB_ICONERROR
        );
    }
}

#[cfg(windows)]
fn 启动失败(错误: &str) -> ! {
    弹窗提示("ApiDebug 启动失败", 错误);
    eprintln!("[启动失败] {错误}");
    std::process::exit(1);
}

/// 应用入口：初始化配置并运行 Tauri
pub fn run() {
    // 启动配置检测：目录创建、可写性、文件缺失/损坏/schema 迁移
    let 检测报告 = match config_store::ConfigStore::启动初始化() {
        Ok(报告) => 报告,
        Err(错误) => {
            #[cfg(windows)]
            启动失败(&错误.to_string());
            #[cfg(not(windows))]
            {
                eprintln!("[启动失败] {错误}");
                std::process::exit(1);
            }
        }
    };
    eprintln!("[配置检测] {}", 检测报告.中文摘要());

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(
            move |应用, _参数, _当前目录| {
                // 第二个实例启动时聚焦已有窗口，避免两个进程同时写 apidebug_config/
                if let Some(窗口) = 应用.get_webview_window("main") {
                    let _ = 窗口.set_focus();
                }
            },
        ))
        .invoke_handler(tauri::generate_handler![
            commands::send_http_request,
            commands::读取设置,
            commands::保存设置,
            commands::读取集合,
            commands::保存集合,
            commands::读取环境,
            commands::保存环境,
            commands::读取历史,
            commands::清空历史,
            commands::删除历史,
            commands::集合新建文件夹,
            commands::集合保存请求,
            commands::集合重命名,
            commands::集合删除,
            commands::集合导出,
            commands::集合导入,
            commands::ws_connect,
            commands::ws_send,
            commands::ws_close,
            commands::sse_connect,
            commands::sse_close,
            commands::graphql_request,
            commands::生成代码片段,
            commands::导入curl,
            commands::导入openapi,
            commands::设置窗口标题,
        ])
        .run(tauri::generate_context!())
        .expect("运行 Tauri 应用时出错");
}
