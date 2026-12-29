<script setup lang="ts">
// HTTP/REST 请求面板：方法选择 + URL + 发送按钮 + 参数/请求头/请求体/认证/脚本/备注标签页
// 交互参考 Hoppscotch Request.vue：单行方法+URL，下方标签页编辑
import { ref, computed, onMounted, onUnmounted } from "vue";
import KeyValueEditor from "./KeyValueEditor.vue";
import { 使用请求仓库, 新建认证 } from "../stores/请求";
import { 导入curl, 生成代码片段 } from "../lib/tauri";
import type { 方法类型, 请求体配置, 认证配置 } from "../lib/types";

const 仓库 = 使用请求仓库();

/// 激活标签页
const 激活标签 = ref<"参数" | "请求头" | "请求体" | "认证" | "脚本" | "备注">("参数");

/// HTTP 方法列表
const 方法列表: readonly 方法类型[] = ["GET", "POST", "PUT", "DELETE", "PATCH", "HEAD", "OPTIONS"];

/// 请求体类型选项
const 请求体选项: { 标签: string; 值: 请求体配置["类型"] }[] = [
  { 标签: "none", 值: "无" },
  { 标签: "JSON", 值: "Json" },
  { 标签: "原始", 值: "原始" },
  { 标签: "Form Data", 值: "表单" },
  { 标签: "UrlEncoded", 值: "Url编码" },
];

/// 原始体文本类型选项
const 文本类型选项 = [
  "text/plain",
  "application/json",
  "application/xml",
  "text/html",
  "application/javascript",
];

/// 认证类型选项
const 认证选项: { 标签: string; 值: 认证配置["类型"] }[] = [
  { 标签: "无", 值: "无" },
  { 标签: "Basic", 值: "基础" },
  { 标签: "Bearer Token", 值: "Bearer" },
  { 标签: "API Key", 值: "ApiKey" },
];

/// 切换请求体类型（保留各类型已填内容）
function 切换请求体(类型: 请求体配置["类型"]) {
  仓库.切换请求体类型(类型);
}

/// 切换认证类型
function 切换认证(类型: 认证配置["类型"]) {
  仓库.当前请求.认证 = 新建认证(类型);
}

/// 当前请求体类型（模板便捷访问）
const 当前请求体 = computed(() => 仓库.当前请求.请求体);

/// 发送快捷键（Ctrl+Enter）
function 快捷发送() {
  void 仓库.发送();
}

/// 全局键盘监听：Ctrl+Enter 发送当前请求
function 响应快捷键(事件: KeyboardEvent) {
  if ((事件.ctrlKey || 事件.metaKey) && 事件.key === "Enter") {
    事件.preventDefault();
    快捷发送();
  }
}
onMounted(() => window.addEventListener("keydown", 响应快捷键));
onUnmounted(() => window.removeEventListener("keydown", 响应快捷键));

/// 导入 cURL 命令：解析后填充请求面板
async function 导入cURL命令() {
  const 命令 = prompt("粘贴 cURL 命令：");
  if (!命令) return;
  try {
    const 规格 = await 导入curl(命令);
    仓库.恢复请求(规格);
  } catch (错误) {
    alert(`cURL 导入失败：${错误}`);
  }
}

/// 代码片段语言列表
const 片段语言 = ["curl", "fetch", "axios", "python", "go", "rust"] as const;

/// 生成并复制代码片段
async function 生成片段(语言: string) {
  try {
    const 文本 = await 生成代码片段(语言, 仓库.当前请求);
    await navigator.clipboard.writeText(文本);
    alert(`${语言} 代码片段已复制到剪贴板`);
  } catch (错误) {
    alert(`生成失败：${错误}`);
  }
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col bg-primary">
    <!-- 方法 + URL + 发送按钮 -->
    <div class="flex gap-2 border-b border-divider p-3">
      <select
        v-model="仓库.当前请求.方法"
        class="w-28 rounded bg-primaryLight py-2 text-sm font-semibold text-text focus:outline-none focus:ring-1 focus:ring-accent"
      >
        <option v-for="法 in 方法列表" :key="法" :value="法">{{ 法 }}</option>
      </select>
      <input
        v-model="仓库.当前请求.url"
        placeholder="https://example.com/api（支持 {{环境变量}} 占位符）"
        class="flex-1 rounded bg-primaryLight px-3 py-2 text-sm text-text placeholder-divider focus:outline-none focus:ring-1 focus:ring-accent"
      />
      <button
        class="rounded bg-accent px-6 py-2 text-sm font-semibold text-white transition hover:bg-accentLight disabled:opacity-50"
        :disabled="仓库.发送中"
        @click="仓库.发送()"
      >
        {{ 仓库.发送中 ? "发送中…" : "发送" }}
      </button>
      <button
        class="rounded bg-primaryLight px-3 py-2 text-xs text-text/70 hover:text-accent"
        @click="导入cURL命令"
      >
        导入 cURL
      </button>
    </div>

    <!-- 代码片段行 -->
    <div class="flex flex-wrap gap-1 border-b border-divider px-3 py-1.5">
      <span class="text-xs text-text/50">代码片段：</span>
      <button
        v-for="语言 in 片段语言"
        :key="语言"
        class="rounded px-2 py-0.5 text-xs text-accent hover:bg-secondaryLight"
        @click="生成片段(语言)"
      >
        {{ 语言 }}
      </button>
    </div>

    <!-- 标签页 -->
    <div class="flex gap-1 border-b border-divider px-3">
      <button
        v-for="标签 in (['参数', '请求头', '请求体', '认证', '脚本', '备注'] as const)"
        :key="标签"
        class="border-b-2 px-3 py-2 text-xs font-medium transition"
        :class="
          激活标签 === 标签
            ? 'border-accent text-accent'
            : 'border-transparent text-text/70 hover:text-text'
        "
        @click="激活标签 = 标签"
      >
        {{ 标签 }}
      </button>
    </div>

    <!-- 错误提示 -->
    <div
      v-if="仓库.错误信息"
      class="mx-3 mt-2 rounded bg-error/10 px-3 py-2 text-xs text-error"
    >
      {{ 仓库.错误信息 }}
    </div>

    <!-- 标签内容 -->
    <div class="min-h-0 flex-1 overflow-auto p-3">
      <!-- 参数 -->
      <KeyValueEditor
        v-if="激活标签 === '参数'"
        v-model="仓库.当前请求.参数"
        键列名="参数名"
        值列名="值"
      />
      <!-- 请求头 -->
      <KeyValueEditor
        v-else-if="激活标签 === '请求头'"
        v-model="仓库.当前请求.请求头"
        键列名="Header 名"
        值列名="值"
      />
      <!-- 请求体 -->
      <div v-else-if="激活标签 === '请求体'" class="flex flex-col gap-2">
        <div class="flex gap-1">
          <button
            v-for="选项 in 请求体选项"
            :key="选项.值"
            class="rounded px-3 py-1 text-xs transition"
            :class="
              当前请求体.类型 === 选项.值
                ? 'bg-accent text-white'
                : 'bg-primaryLight text-text/70 hover:text-text'
            "
            @click="切换请求体(选项.值)"
          >
            {{ 选项.标签 }}
          </button>
        </div>
        <!-- JSON / 原始文本 -->
        <textarea
          v-if="当前请求体.类型 === 'Json' || 当前请求体.类型 === '原始'"
          v-model="(当前请求体 as any).内容"
          :placeholder="
            当前请求体.类型 === 'Json' ? 'JSON 请求体' : '原始请求体'
          "
          class="h-64 w-full resize-y rounded bg-primaryLight p-3 font-mono text-xs text-text placeholder-divider focus:outline-none focus:ring-1 focus:ring-accent"
        ></textarea>
        <select
          v-if="当前请求体.类型 === '原始'"
          v-model="(当前请求体 as any).文本类型"
          class="w-56 rounded bg-primaryLight px-2 py-1 text-xs text-text focus:outline-none"
        >
          <option v-for="类型 in 文本类型选项" :key="类型" :value="类型">{{
            类型
          }}</option>
        </select>
        <!-- 表单 / Url编码 -->
        <KeyValueEditor
          v-if="当前请求体.类型 === '表单' || 当前请求体.类型 === 'Url编码'"
          v-model="(当前请求体 as any).字段"
          键列名="字段名"
          值列名="值"
        />
        <p v-else class="text-xs text-text/50">此请求无请求体</p>
      </div>
      <!-- 认证 -->
      <div v-else-if="激活标签 === '认证'" class="flex flex-col gap-3">
        <div class="flex gap-1">
          <button
            v-for="选项 in 认证选项"
            :key="选项.值"
            class="rounded px-3 py-1 text-xs transition"
            :class="
              仓库.当前请求.认证.类型 === 选项.值
                ? 'bg-accent text-white'
                : 'bg-primaryLight text-text/70 hover:text-text'
            "
            @click="切换认证(选项.值)"
          >
            {{ 选项.标签 }}
          </button>
        </div>
        <!-- Basic -->
        <div
          v-if="仓库.当前请求.认证.类型 === '基础'"
          class="grid grid-cols-2 gap-2"
        >
          <input
            v-model="(仓库.当前请求.认证 as any).用户名"
            placeholder="用户名"
            class="rounded bg-primaryLight px-3 py-2 text-sm text-text placeholder-divider focus:outline-none focus:ring-1 focus:ring-accent"
          />
          <input
            v-model="(仓库.当前请求.认证 as any).密码"
            type="password"
            placeholder="密码"
            class="rounded bg-primaryLight px-3 py-2 text-sm text-text placeholder-divider focus:outline-none focus:ring-1 focus:ring-accent"
          />
        </div>
        <!-- Bearer -->
        <input
          v-else-if="仓库.当前请求.认证.类型 === 'Bearer'"
          v-model="(仓库.当前请求.认证 as any).令牌"
          placeholder="Bearer Token"
          class="rounded bg-primaryLight px-3 py-2 text-sm text-text placeholder-divider focus:outline-none focus:ring-1 focus:ring-accent"
        />
        <!-- ApiKey -->
        <div
          v-else-if="仓库.当前请求.认证.类型 === 'ApiKey'"
          class="flex flex-col gap-2"
        >
          <div class="grid grid-cols-[1fr_1fr_auto] gap-2">
            <input
              v-model="(仓库.当前请求.认证 as any).键名"
              placeholder="Header 名"
              class="rounded bg-primaryLight px-3 py-2 text-sm text-text placeholder-divider focus:outline-none focus:ring-1 focus:ring-accent"
            />
            <input
              v-model="(仓库.当前请求.认证 as any).键值"
              placeholder="键值"
              class="rounded bg-primaryLight px-3 py-2 text-sm text-text placeholder-divider focus:outline-none focus:ring-1 focus:ring-accent"
            />
            <select
              v-model="(仓库.当前请求.认证 as any).添加到"
              class="rounded bg-primaryLight px-2 py-2 text-xs text-text focus:outline-none"
            >
              <option value="请求头">请求头</option>
              <option value="查询参数">查询参数</option>
            </select>
          </div>
        </div>
        <p v-else class="text-xs text-text/50">此请求不使用认证</p>
      </div>
      <!-- 脚本（Pre-Request / Post-Request Tests，受限 JS 环境） -->
      <div v-else-if="激活标签 === '脚本'" class="flex flex-col gap-3">
        <div>
          <p class="mb-1 text-xs font-medium text-text/70">前置脚本（Pre-Request）</p>
          <p class="mb-2 text-xs text-text/50">
            受限环境：env.getVariable / env.setVariable / request.setHeader
          </p>
          <textarea
            v-model="仓库.当前请求.前置脚本"
            placeholder="// 例：env.setVariable('令牌', 'abc'); request.setHeader('X-Time', new Date().toISOString());"
            class="h-32 w-full resize-y rounded bg-primaryLight p-3 font-mono text-xs text-text placeholder-divider focus:outline-none focus:ring-1 focus:ring-accent"
          ></textarea>
        </div>
        <div>
          <p class="mb-1 text-xs font-medium text-text/70">测试脚本（Post-Request Tests）</p>
          <p class="mb-2 text-xs text-text/50">
            受限环境：test.expect(条件, 说明) / response.status / response.bodyText
          </p>
          <textarea
            v-model="仓库.当前请求.测试脚本"
            placeholder="// 例：test.expect(response.status === 200, '状态码应为 200');"
            class="h-32 w-full resize-y rounded bg-primaryLight p-3 font-mono text-xs text-text placeholder-divider focus:outline-none focus:ring-1 focus:ring-accent"
          ></textarea>
        </div>
      </div>
      <!-- 备注 -->
      <div v-else-if="激活标签 === '备注'" class="flex flex-col gap-2">
        <p class="text-xs text-text/50">备注内容随请求配置一同保存</p>
        <textarea
          v-model="仓库.当前请求.备注"
          placeholder="输入备注..."
          class="h-[1100px] w-full resize-y rounded bg-primaryLight p-3 text-xs text-text placeholder-divider focus:outline-none focus:ring-1 focus:ring-accent"
        ></textarea>
      </div>
    </div>
  </div>
</template>
