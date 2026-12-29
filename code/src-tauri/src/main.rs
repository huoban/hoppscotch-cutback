// HopperDesk 主入口
// 功能：Windows x64 桌面 API 调试工具（参考 Hoppscotch，单用户、中文固定）
// 作者：AI 助手
// 创建日期：2026-12-29
// 最后修改：2026-12-29

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    apidebug_lib::run()
}
