// 请求状态仓库：当前编辑中的请求规格与最近响应
import { defineStore } from "pinia";
import { ref } from "vue";
import type { 响应载荷, 请求规格, 键值对, 认证配置, 请求体配置 } from "../lib/types";
import { 发送请求 } from "../lib/tauri";

/// 当前请求关联的集合节点来源
export interface 请求来源 {
  /// 集合节点 ID
  节点id: string;
  /// 节点名称
  名称: string;
  /// 所在父文件夹 ID（空串=根）
  父id: string;
}

/// 键值对工厂：新建一行启用的键值对
function 新建键值对(键 = "", 值 = ""): 键值对 {
  return { 键, 值, 启用: true };
}

export const 使用请求仓库 = defineStore("请求", () => {
  // 当前编辑中的请求规格
  const 当前请求 = ref<请求规格>({
    方法: "GET",
    url: "",
    参数: [新建键值对()],
    请求头: [新建键值对()],
    认证: { 类型: "无" },
    请求体: { 类型: "无" },
    前置脚本: null,
    测试脚本: null,
    备注: "",
  });

  // 当前请求是否来自集合节点（用于保存对话框预填路径与名称）
  const 当前来源 = ref<请求来源 | null>(null);

  // 最近一次响应
  const 当前响应 = ref<响应载荷 | null>(null);
  // 请求进行中标记
  const 发送中 = ref(false);
  // 最近一次错误（中文）
  const 错误信息 = ref("");

  /// 发送当前请求：组装规格 → invoke Rust → 保存响应
  async function 发送() {
    发送中.value = true;
    错误信息.value = "";
    try {
      // 过滤空键行（保留至少一行结构）
      const 规格: 请求规格 = {
        ...当前请求.value,
        参数: 当前请求.value.参数.filter((项) => 项.键 !== "" || 项.值 !== ""),
        请求头: 当前请求.value.请求头.filter((项) => 项.键 !== "" || 项.值 !== ""),
      };
      当前响应.value = await 发送请求(规格);
    } catch (错误) {
      错误信息.value = String(错误);
    } finally {
      发送中.value = false;
    }
  }

  /// 从历史/集合恢复请求到编辑区；来源为空表示与集合节点无关联
  function 恢复请求(规格: 请求规格, 来源?: 请求来源) {
    当前请求.value = {
      ...规格,
      备注: 规格.备注 ?? "",
      参数: 规格.参数.length ? 规格.参数 : [新建键值对()],
      请求头: 规格.请求头.length ? 规格.请求头 : [新建键值对()],
    };
    当前来源.value = 来源 ?? null;
  }

  /// 更新当前请求的集合节点关联
  function 设置来源(来源: 请求来源 | null) {
    当前来源.value = 来源;
  }

  return {
    当前请求,
    当前来源,
    当前响应,
    发送中,
    错误信息,
    发送,
    恢复请求,
    设置来源,
  };
});

export type 请求仓库 = ReturnType<typeof 使用请求仓库>;

/// 认证配置工厂
export function 新建认证(类型: 认证配置["类型"]): 认证配置 {
  switch (类型) {
    case "无":
      return { 类型: "无" };
    case "基础":
      return { 类型: "基础", 用户名: "", 密码: "" };
    case "Bearer":
      return { 类型: "Bearer", 令牌: "" };
    case "ApiKey":
      return { 类型: "ApiKey", 键名: "X-Api-Key", 键值: "", 添加到: "请求头" };
  }
}

/// 请求体配置工厂
export function 新建请求体(类型: 请求体配置["类型"]): 请求体配置 {
  switch (类型) {
    case "无":
      return { 类型: "无" };
    case "Json":
      return { 类型: "Json", 内容: "{\n  \n}" };
    case "原始":
      return { 类型: "原始", 内容: "", 文本类型: "text/plain" };
    case "表单":
      return { 类型: "表单", 字段: [新建键值对()] };
    case "Url编码":
      return { 类型: "Url编码", 字段: [新建键值对()] };
  }
}
