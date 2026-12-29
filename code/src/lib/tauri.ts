// Tauri invoke 封装：前端所有网络与文件操作统一走 Rust 命令
import { invoke } from "@tauri-apps/api/core";
import type { 设置, 集合文件, 环境文件, 历史文件, 响应载荷, 请求规格, 键值对 } from "./types";

/// 发送 HTTP 请求
export const 发送请求 = (spec: 请求规格) =>
  invoke<响应载荷>("send_http_request", { spec });

/// 读取设置
export const 读取设置 = () => invoke<设置>("读取设置");

/// 保存设置
export const 保存设置 = (设置: 设置) => invoke<void>("保存设置", { 设置 });

/// 读取集合树
export const 读取集合 = () => invoke<集合文件>("读取集合");

/// 读取环境
export const 读取环境 = () => invoke<环境文件>("读取环境");

/// 保存环境
export const 保存环境 = (环境: 环境文件) => invoke<void>("保存环境", { 环境 });

/// 读取历史
export const 读取历史 = () => invoke<历史文件>("读取历史");

/// 清空历史
export const 清空历史 = () => invoke<void>("清空历史");

/// 删除单条历史
export const 删除历史 = (标识: string) => invoke<void>("删除历史", { 标识 });

/// GraphQL：发送查询
export const graphqlRequest = (
  endpoint: string,
  query: string,
  variables: unknown,
  operationName: string | undefined,
  headers: 键值对[],
  前置脚本?: string | null,
  测试脚本?: string | null,
) =>
  invoke<响应载荷>("graphql_request", {
    endpoint,
    query,
    variables,
    operationName,
    headers,
    前置脚本,
    测试脚本,
  });

/// 代码片段：生成指定语言片段
export const 生成代码片段 = (语言: string, spec: 请求规格) =>
  invoke<string>("生成代码片段", { 语言, spec });

/// 导入：解析 cURL 命令
export const 导入curl = (命令: string) =>
  invoke<请求规格>("导入curl", { 命令 });

/// 集合：新建文件夹（父节点 ID；空串表示根级）
export const 集合新建文件夹 = (父id: string, 名称: string) =>
  invoke<string>("集合新建文件夹", { 父id, 名称 });

/// 集合：保存请求条目（父路径+名称已存在则覆盖，否则新建；返回节点 ID）
export const 集合保存请求 = (父id: string, 名称: string, 请求: 请求规格) =>
  invoke<string>("集合保存请求", { 父id, 名称, 请求 });

/// 集合：重命名节点
export const 集合重命名 = (节点id: string, 名称: string) =>
  invoke<void>("集合重命名", { 节点id, 名称 });

/// 集合：删除节点
export const 集合删除 = (节点id: string) => invoke<void>("集合删除", { 节点id });

/// 集合：导出为 JSON 文本
export const 集合导出 = () => invoke<string>("集合导出");

/// 集合：导入 JSON（替换当前树）
export const 集合导入 = (文本: string) =>
  invoke<number>("集合导入", { 文本 });

/// 导入：解析 OpenAPI/Swagger（JSON/YAML）并追加到集合树
export const 导入openapi = (文本: string) =>
  invoke<number>("导入openapi", { 文本 });

/// 设置主窗口标题：固定基础标题 + 当前配置路径（空值仅显示基础标题）
export const 设置窗口标题 = (配置路径: string | null) =>
  invoke<void>("设置窗口标题", { 配置路径 });
