# 有问题别问！AI全自动。

# hoppscotch它总升级，单用户也用不到那么多功能于是AI精简了下最终生成项目
# HopperDesk

参考 [Hoppscotch](https://github.com/hoppscotch/hoppscotch) UI 样式与交互重制的 **Windows x64 单用户桌面 API 调试工具**。基于 Tauri 2 + Rust 后端 + Vue 3 前端。

详细功能用法（脚本、环境变量、各协议、导入导出等）见 [使用说明.md](./使用说明.md)。

## 功能

- **HTTP/REST**：方法、URL、Query 参数、Headers、认证（None/Basic/Bearer/API Key）、Body（JSON/Raw/FormData/UrlEncoded，切换类型保留各类型已填内容并随请求保存）、Bulk Edit、cURL 导入、备注
- **响应处理**：状态码、耗时、大小、正文（原始/JSON 美化）、响应头表格、图片预览、复制、下载、测试断言结果
- **GraphQL**：Endpoint、Query、Variables、Headers、operationName、基础 Schema 内省、脚本与响应查看
- **WebSocket**：连接、自定义请求头、发送文本、独立消息时间线、断开
- **SSE**：连接、自定义请求头、事件流解析（event/data/id/retry）、事件列表、断线自动重连（携带 Last-Event-ID）、断开
- **集合**：集合/文件夹/请求树 CRUD、嵌套、页面内保存对话框（预填节点路径与名称、可选保存节点；同路径同名称覆盖，任一不同则新建且旧配置不动）、打开配置时窗口标题追加当前配置路径（`当前配置 /文件夹/节点名`）、Hoppscotch 兼容 JSON 导入导出、OpenAPI/Swagger（JSON/YAML）基础导入
- **历史**：请求历史、过滤、恢复请求、数量上限配置
- **环境变量**：环境增删改查、`{{变量名}}` 占位符替换、激活环境
- **脚本**：Pre-Request Script、Post-Request Tests（boa 受限 JS 环境：env/request/response/test）
- **代码片段**：cURL、fetch、axios、Python requests、Go net/http、Rust reqwest
- **设置**：代理（HTTP/HTTPS）、历史上限、快捷键（Ctrl+Enter 发送）；界面固定浅色主题，不支持切换

## 非目标（明确剔除）

- 团队协作、云同步、登录注册、多语言（固定中文）、升级检测
- Socket.IO、MQTT、OAuth2 授权码流程

## 配置

配置持久化到**可执行文件同级 `apidebug_config/` 目录**（不使用 %APPDATA%）：

```
HopperDesk.exe
apidebug_config/
├── settings.json       # 代理、历史上限、快捷键
├── workspaces.json     # 个人工作区
├── collections.json    # 集合树
├── environments.json   # 环境与变量
└── history.json       # 请求历史
```

- 首次启动自动创建；损坏文件自动备份为 `*.corrupt.<时间戳>.bak` 后恢复默认
- 有效配置保持原样，不重置、不覆盖用户数据
- 低版本 `schema_version` 自动迁移并写回；高版本配置保持原样
- 写入采用临时文件 + rename 原子替换
- 旧版 `config/` 目录不会自动迁移，如需沿用历史配置请手动重命名为 `apidebug_config/`

## 开发

```bash
# 前端依赖
pnpm install

# 开发模式（启动 Vite + Tauri 窗口）
pnpm tauri dev

# 测试（Rust 单元 + 集成）
cd src-tauri && cargo test

# Windows x64 发布版可执行文件（不生成 NSIS 安装包）
pnpm tauri build
```

要求：Rust 1.97+、Node.js 20+、pnpm 10+、WebView2（Windows 10/11 自带）。

## 技术栈

| 层 | 技术 |
|---|---|
| 桌面容器 | Tauri 2（WebView2） |
| 前端 | Vue 3 + TypeScript + Vite + Tailwind CSS |
| 后端 | Rust（reqwest / tokio-tungstenite / boa_engine / serde_yaml） |
| 状态 | Pinia |
| 单实例 | tauri-plugin-single-instance |

## 许可

参考项目 Hoppscotch 采用 MIT 许可；本工具为独立重制实现。
