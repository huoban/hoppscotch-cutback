// 前端共享类型：与 Rust config_store::models 一一对应
// 由 serde 生成 JSON，camelCase 转换在前端统一处理（当前保持 snake_case 原样传输）

/// 键值对（Query 参数、Headers、环境变量通用结构）
export interface 键值对 {
  键: string;
  值: string;
  启用: boolean;
}

/// HTTP 方法
export type 方法类型 = "GET" | "POST" | "PUT" | "DELETE" | "PATCH" | "HEAD" | "OPTIONS";

/// 认证配置
export type 认证配置 =
  | { 类型: "无" }
  | { 类型: "基础"; 用户名: string; 密码: string }
  | { 类型: "Bearer"; 令牌: string }
  | { 类型: "ApiKey"; 键名: string; 键值: string; 添加到: string };

/// 请求体配置
export type 请求体配置 =
  | { 类型: "Json"; 内容: string }
  | { 类型: "原始"; 内容: string; 文本类型: string }
  | { 类型: "表单"; 字段: 键值对[] }
  | { 类型: "Url编码"; 字段: 键值对[] }
  | { 类型: "无" };

/// 请求体各类型草稿（切换类型时保留，随请求规格保存）
export interface 请求体草稿 {
  /// JSON 文本内容
  json内容?: string | null;
  /// 原始文本内容
  原始内容?: string | null;
  /// 原始文本类型
  原始文本类型?: string | null;
  /// 表单字段
  表单字段?: 键值对[] | null;
  /// URL 编码表单字段
  url编码字段?: 键值对[] | null;
}

/// 请求规格
export interface 请求规格 {
  方法: string;
  url: string;
  参数: 键值对[];
  请求头: 键值对[];
  认证: 认证配置;
  请求体: 请求体配置;
  前置脚本: string | null;
  测试脚本: string | null;
  备注: string;
  请求体草稿: 请求体草稿;
}

/// 应用设置
export interface 设置 {
  schema_version: number;
  代理: { 地址: string; 启用: boolean } | null;
  历史上限: number;
  快捷键: Record<string, string>;
}

/// 集合/请求树节点
export type 集合节点 =
  | { 类型: "文件夹"; id: string; 名称: string; 子节点: 集合节点[] }
  | { 类型: "请求"; id: string; 名称: string; 请求: 请求规格 };

/// 集合文件
export interface 集合文件 {
  schema_version: number;
  工作区标识: string;
  树: 集合节点[];
}

/// 环境
export interface 环境 {
  id: string;
  名称: string;
  变量: 键值对[];
}

/// 环境文件
export interface 环境文件 {
  schema_version: number;
  工作区标识: string;
  环境列表: 环境[];
  当前激活环境: string | null;
}

/// 历史条目
export interface 历史条目 {
  id: string;
  方法: string;
  url: string;
  时间: string;
  环境名: string;
  状态码: number | null;
  耗时毫秒: number | null;
  请求: 请求规格;
}

/// 历史文件
export interface 历史文件 {
  schema_version: number;
  条目: 历史条目[];
}

/// 响应正文
export type 响应正文 =
  | { 类型: "文本"; 内容: string; 内容类型: string }
  | { 类型: "二进制"; 内容: string; 字节数: number }
  | { 类型: "过大摘要"; 字节数: number; 内容类型: string };

/// 测试脚本断言结果
export interface 断言结果 {
  表达式: string;
  通过: boolean;
  说明: string;
}

/// HTTP 响应载荷
export interface 响应载荷 {
  状态码: number;
  响应头: [string, string][];
  耗时毫秒: number;
  大小字节: number;
  正文: 响应正文;
  最终url: string;
  断言: 断言结果[];
  脚本错误?: string | null;
}
