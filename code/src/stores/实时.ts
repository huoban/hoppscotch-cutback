// 实时协议仓库：WebSocket 与 SSE 连接状态与消息时间线
import { defineStore } from "pinia";
import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { 键值对 } from "../lib/types";

/// 时间线条目
export interface 时间线条目 {
  /// 发送 / 接收 / 系统
  方向: "发送" | "接收" | "系统";
  /// 文本内容
  内容: string;
  /// 时间戳（毫秒）
  时间: number;
}

/// 将键值对列表转换为后端请求头格式（仅启用且键非空）
function 转换请求头(列表: 键值对[]): [string, string][] {
  return 列表
    .filter((项) => 项.启用 && 项.键.trim() !== "")
    .map((项) => [项.键.trim(), 项.值]);
}

export const 使用实时仓库 = defineStore("实时", () => {
  /// WebSocket 连接 ID
  const ws连接id = ref<string | null>(null);
  /// WebSocket 连接状态
  const ws状态 = ref<"空闲" | "连接中" | "已连接" | "错误">("空闲");
  /// WebSocket 消息输入
  const ws消息输入 = ref("");
  /// WebSocket 消息时间线
  const ws时间线 = ref<时间线条目[]>([]);

  /// SSE 流 ID
  const sse流id = ref<string | null>(null);
  /// SSE 连接状态
  const sse状态 = ref<"空闲" | "连接中" | "已连接" | "错误">("空闲");
  /// SSE 事件时间线
  const sse时间线 = ref<时间线条目[]>([]);

  /// 事件监听是否已注册
  let 已初始化 = false;

  /// 初始化事件监听（应用启动后调用一次）
  async function 初始化监听() {
    if (已初始化) return;
    已初始化 = true;
    await listen<{ connection_id?: string; data?: string }>(
      "ws://event",
      (事件) => {
        if (事件.payload.connection_id !== ws连接id.value) return;
        ws时间线.value.push({
          方向: "接收",
          内容: 事件.payload.data ?? "",
          时间: Date.now(),
        });
      },
    );
    await listen<{ stream_id?: string; event?: string; data?: string }>(
      "sse://event",
      (事件) => {
        if (事件.payload.stream_id !== sse流id.value) return;
        sse时间线.value.push({
          方向: "接收",
          内容: `[${事件.payload.event ?? "message"}] ${事件.payload.data ?? ""}`,
          时间: Date.now(),
        });
      },
    );
    await listen<{ stream_id?: string; state?: string }>(
      "sse://status",
      (事件) => {
        if (事件.payload.stream_id !== sse流id.value) return;
        const 状态 = 事件.payload.state ?? "";
        if (状态 === "已连接") sse状态.value = "已连接";
        else if (状态 === "错误") sse状态.value = "错误";
        else sse状态.value = "连接中";
        sse时间线.value.push({
          方向: "系统",
          内容: `SSE ${状态}`,
          时间: Date.now(),
        });
      },
    );
  }

  /// WebSocket 连接
  async function ws连接(url: string, 请求头: 键值对[] = []) {
    ws状态.value = "连接中";
    try {
      ws连接id.value = await invoke<string>("ws_connect", {
        url,
        headers: 转换请求头(请求头),
      });
      ws状态.value = "已连接";
      ws时间线.value.push({
        方向: "系统",
        内容: `WebSocket 已连接：${url}`,
        时间: Date.now(),
      });
    } catch (错误) {
      ws状态.value = "错误";
      ws时间线.value.push({
        方向: "系统",
        内容: `连接失败：${错误}`,
        时间: Date.now(),
      });
    }
  }

  /// WebSocket 发送消息
  async function ws发送() {
    if (!ws连接id.value || !ws消息输入.value) return;
    try {
      await invoke("ws_send", {
        connectionId: ws连接id.value,
        data: Array.from(new TextEncoder().encode(ws消息输入.value)),
        text: true,
      });
      ws时间线.value.push({
        方向: "发送",
        内容: ws消息输入.value,
        时间: Date.now(),
      });
      ws消息输入.value = "";
    } catch (错误) {
      ws时间线.value.push({
        方向: "系统",
        内容: `发送失败：${错误}`,
        时间: Date.now(),
      });
    }
  }

  /// WebSocket 关闭
  async function ws断开() {
    if (!ws连接id.value) return;
    try {
      await invoke("ws_close", { connectionId: ws连接id.value });
    } catch (错误) {
      ws时间线.value.push({
        方向: "系统",
        内容: `关闭失败：${错误}`,
        时间: Date.now(),
      });
    }
    ws连接id.value = null;
    ws状态.value = "空闲";
    ws时间线.value.push({
      方向: "系统",
      内容: "WebSocket 已断开",
      时间: Date.now(),
    });
  }

  /// SSE 连接（连接状态由后端 sse://status 事件更新）
  async function sse连接(url: string, 请求头: 键值对[] = []) {
    sse状态.value = "连接中";
    try {
      sse流id.value = await invoke<string>("sse_connect", {
        url,
        headers: 转换请求头(请求头),
      });
      sse时间线.value.push({
        方向: "系统",
        内容: `SSE 发起连接：${url}`,
        时间: Date.now(),
      });
    } catch (错误) {
      sse状态.value = "错误";
      sse时间线.value.push({
        方向: "系统",
        内容: `连接失败：${错误}`,
        时间: Date.now(),
      });
    }
  }

  /// SSE 断开
  async function sse断开() {
    if (!sse流id.value) return;
    try {
      await invoke("sse_close", { streamId: sse流id.value });
    } catch (错误) {
      sse时间线.value.push({
        方向: "系统",
        内容: `关闭失败：${错误}`,
        时间: Date.now(),
      });
    }
    sse流id.value = null;
    sse状态.value = "空闲";
    sse时间线.value.push({
      方向: "系统",
      内容: "SSE 已断开",
      时间: Date.now(),
    });
  }

  /// 清空 WebSocket 时间线
  function 清空ws时间线() {
    ws时间线.value = [];
  }

  /// 清空 SSE 时间线
  function 清空sse时间线() {
    sse时间线.value = [];
  }

  return {
    ws连接id,
    ws状态,
    ws消息输入,
    ws时间线,
    sse流id,
    sse状态,
    sse时间线,
    初始化监听,
    ws连接,
    ws发送,
    ws断开,
    sse连接,
    sse断开,
    清空ws时间线,
    清空sse时间线,
  };
});

export type 实时仓库 = ReturnType<typeof 使用实时仓库>;
