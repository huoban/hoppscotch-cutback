<script setup lang="ts">
// 实时协议面板：WebSocket 与 SSE（参考 Hoppscotch realtime 面板交互）
// 顶部协议切换：WebSocket / SSE；连接行 + 请求头 + 消息时间线
import { ref, onMounted } from "vue";
import KeyValueEditor from "./KeyValueEditor.vue";
import { 使用实时仓库 } from "../stores/实时";
import type { 键值对 } from "../lib/types";

const 仓库 = 使用实时仓库();

/// 当前协议
const 协议 = ref<"WebSocket" | "SSE">("WebSocket");

/// WebSocket URL
const wsUrl = ref("ws://echo.websocket.org");
/// WebSocket 自定义请求头
const ws请求头 = ref<键值对[]>([{ 键: "", 值: "", 启用: true }]);
/// SSE URL
const sseUrl = ref("https://example.com/events");
/// SSE 自定义请求头
const sse请求头 = ref<键值对[]>([{ 键: "", 值: "", 启用: true }]);

onMounted(() => {
  void 仓库.初始化监听();
});
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col bg-primary">
    <!-- 协议切换 -->
    <div class="flex gap-1 border-b border-divider p-2">
      <button
        class="rounded px-3 py-1 text-xs font-medium transition"
        :class="协议 === 'WebSocket' ? 'bg-accent text-white' : 'text-text/70 hover:bg-secondaryLight'"
        @click="协议 = 'WebSocket'"
      >
        WebSocket
      </button>
      <button
        class="rounded px-3 py-1 text-xs font-medium transition"
        :class="协议 === 'SSE' ? 'bg-accent text-white' : 'text-text/70 hover:bg-secondaryLight'"
        @click="协议 = 'SSE'"
      >
        SSE
      </button>
    </div>

    <!-- WebSocket 面板 -->
    <div v-if="协议 === 'WebSocket'" class="flex min-h-0 flex-1 flex-col">
      <!-- 连接行 -->
      <div class="flex gap-2 border-b border-divider p-3">
        <input
          v-model="wsUrl"
          placeholder="ws://host/path"
          class="flex-1 rounded bg-primaryLight px-3 py-2 text-sm text-text placeholder-divider focus:outline-none focus:ring-1 focus:ring-accent"
        />
        <button
          v-if="仓库.ws状态 === '空闲' || 仓库.ws状态 === '错误'"
          class="rounded bg-accent px-4 py-2 text-sm text-white"
          @click="仓库.ws连接(wsUrl, ws请求头)"
        >
          连接
        </button>
        <button
          v-else
          class="rounded bg-error/20 px-4 py-2 text-sm text-error"
          @click="仓库.ws断开()"
        >
          断开
        </button>
        <span
          class="w-16 self-center text-xs"
          :class="
            仓库.ws状态 === '已连接'
              ? 'text-status-ok'
              : 仓库.ws状态 === '错误'
                ? 'text-status-error'
                : 'text-text/50'
          "
        >
          {{ 仓库.ws状态 }}
        </span>
      </div>
      <!-- 请求头 -->
      <div class="max-h-44 overflow-auto border-b border-divider px-2 py-1">
        <KeyValueEditor
          v-model="ws请求头"
          键列名="Header 名"
          值列名="值"
        />
      </div>
      <!-- 发送行 -->
      <div
        v-if="仓库.ws状态 === '已连接'"
        class="flex gap-2 border-b border-divider p-3"
      >
        <input
          v-model="仓库.ws消息输入"
          placeholder="输入要发送的消息"
          class="flex-1 rounded bg-primaryLight px-3 py-2 text-sm text-text placeholder-divider focus:outline-none focus:ring-1 focus:ring-accent"
          @keydown.enter="仓库.ws发送()"
        />
        <button
          class="rounded bg-accent px-4 py-2 text-sm text-white"
          @click="仓库.ws发送()"
        >
          发送
        </button>
      </div>
      <!-- 消息时间线 -->
      <div class="flex items-center justify-between border-b border-divider px-3 py-1.5">
        <span class="text-xs font-medium text-text/70">消息时间线</span>
        <button
          class="rounded px-2 py-0.5 text-xs text-text/70 hover:bg-secondaryLight"
          @click="仓库.清空ws时间线()"
        >
          清空
        </button>
      </div>
      <div class="min-h-0 flex-1 overflow-auto p-3 font-mono text-xs">
        <div
          v-for="(条目, 索引) in 仓库.ws时间线"
          :key="索引"
          class="mb-1"
        >
          <span class="text-text/50">
            [{{ new Date(条目.时间).toLocaleTimeString() }}]
          </span>
          <span
            :class="
              条目.方向 === '发送'
                ? 'text-method-post'
                : 条目.方向 === '接收'
                  ? 'text-method-get'
                  : 'text-text/50'
            "
          >
            {{ 条目.方向 }}
          </span>
          <span class="ml-2 text-text">{{ 条目.内容 }}</span>
        </div>
        <p v-if="仓库.ws时间线.length === 0" class="text-text/50">
          尚无消息。连接后在此查看收发时间线。
        </p>
      </div>
    </div>

    <!-- SSE 面板 -->
    <div v-else class="flex min-h-0 flex-1 flex-col">
      <!-- 连接行 -->
      <div class="flex gap-2 border-b border-divider p-3">
        <input
          v-model="sseUrl"
          placeholder="https://host/events（text/event-stream）"
          class="flex-1 rounded bg-primaryLight px-3 py-2 text-sm text-text placeholder-divider focus:outline-none focus:ring-1 focus:ring-accent"
        />
        <button
          v-if="仓库.sse状态 === '空闲' || 仓库.sse状态 === '错误'"
          class="rounded bg-accent px-4 py-2 text-sm text-white"
          @click="仓库.sse连接(sseUrl, sse请求头)"
        >
          连接
        </button>
        <button
          v-else
          class="rounded bg-error/20 px-4 py-2 text-sm text-error"
          @click="仓库.sse断开()"
        >
          断开
        </button>
        <span
          class="self-center text-xs"
          :class="
            仓库.sse状态 === '已连接'
              ? 'text-status-ok'
              : 仓库.sse状态 === '错误'
                ? 'text-status-error'
                : 'text-text/50'
          "
        >
          {{ 仓库.sse状态 }}
        </span>
      </div>
      <!-- 请求头 -->
      <div class="max-h-44 overflow-auto border-b border-divider px-2 py-1">
        <KeyValueEditor
          v-model="sse请求头"
          键列名="Header 名"
          值列名="值"
        />
      </div>
      <!-- 事件时间线 -->
      <div class="flex items-center justify-between border-b border-divider px-3 py-1.5">
        <span class="text-xs font-medium text-text/70">事件列表</span>
        <button
          class="rounded px-2 py-0.5 text-xs text-text/70 hover:bg-secondaryLight"
          @click="仓库.清空sse时间线()"
        >
          清空
        </button>
      </div>
      <div class="min-h-0 flex-1 overflow-auto p-3 font-mono text-xs">
        <div v-for="(条目, 索引) in 仓库.sse时间线" :key="索引" class="mb-1">
          <span class="text-text/50">
            [{{ new Date(条目.时间).toLocaleTimeString() }}]
          </span>
          <span class="text-method-get">{{ 条目.方向 }}</span>
          <span class="ml-2 text-text">{{ 条目.内容 }}</span>
        </div>
        <p v-if="仓库.sse时间线.length === 0" class="text-text/50">
          尚无事件。连接后自动接收事件流（断线自动重连）。
        </p>
      </div>
    </div>
  </div>
</template>
