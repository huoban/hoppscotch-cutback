<script setup lang="ts">
// GraphQL 面板：endpoint、Query、Variables、Headers、operationName、前置/测试脚本，响应复用共享响应面板展示
import { ref } from "vue";
import KeyValueEditor from "./KeyValueEditor.vue";
import { graphqlRequest } from "../lib/tauri";
import { 使用请求仓库 } from "../stores/请求";
import type { 键值对 } from "../lib/types";

const 仓库 = 使用请求仓库();

/// GraphQL 端点（支持 {{环境变量}}）
const 端点 = ref("https://api.example.com/graphql");
/// GraphQL 查询
const 查询 = ref("");
/// Variables JSON
const 变量json = ref("{\n  \n}");
/// 操作名（可选）
const 操作名 = ref("");
/// 自定义请求头
const 请求头 = ref<键值对[]>([{ 键: "", 值: "", 启用: true }]);
/// 前置脚本
const 前置脚本 = ref("");
/// 测试脚本
const 测试脚本 = ref("");
const 错误信息 = ref("");
const 发送中 = ref(false);

/// 基础内省查询（读取 schema 类型与字段）
const 内省查询 = `query IntrospectionQuery {
  __schema {
    queryType { name }
    mutationType { name }
    subscriptionType { name }
    types {
      kind
      name
      description
      fields {
        name
        description
        type { kind name ofType { kind name } }
      }
    }
  }
}`;

/// 发送 GraphQL 查询（可选覆盖查询文本，用于内省）
async function 发送(覆盖查询?: string) {
  发送中.value = true;
  错误信息.value = "";
  try {
    let 变量: unknown = {};
    if (覆盖查询 === undefined) {
      try {
        变量 = JSON.parse(变量json.value || "{}");
      } catch {
        错误信息.value = "Variables 不是有效 JSON";
        return;
      }
    }
    仓库.当前响应 = await graphqlRequest(
      端点.value,
      覆盖查询 ?? 查询.value,
      变量,
      操作名.value.trim() || undefined,
      请求头.value,
      前置脚本.value || null,
      测试脚本.value || null,
    );
  } catch (错误) {
    错误信息.value = String(错误);
  } finally {
    发送中.value = false;
  }
}

/// 执行内省查询并展示 schema 结果
function 内省() {
  void 发送(内省查询);
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col bg-primary">
    <!-- 端点行 -->
    <div class="flex gap-2 border-b border-divider p-3">
      <input
        v-model="端点"
        placeholder="https://host/graphql（支持 {{环境变量}}）"
        class="flex-1 rounded bg-primaryLight px-3 py-2 text-sm text-text placeholder-divider focus:outline-none focus:ring-1 focus:ring-accent"
      />
      <button
        class="rounded bg-primaryLight px-4 py-2 text-sm text-text/80 hover:text-accent disabled:opacity-50"
        :disabled="发送中"
        @click="内省"
      >
        内省
      </button>
      <button
        class="rounded bg-accent px-6 py-2 text-sm font-semibold text-white disabled:opacity-50"
        :disabled="发送中"
        @click="发送()"
      >
        {{ 发送中 ? "查询中…" : "执行查询" }}
      </button>
    </div>

    <!-- 错误提示 -->
    <div
      v-if="错误信息"
      class="mx-3 mt-2 rounded bg-error/10 px-3 py-2 text-xs text-error"
    >
      {{ 错误信息 }}
    </div>

    <!-- 查询编辑 -->
    <section class="flex min-h-0 flex-1 flex-col">
      <div class="border-b border-divider px-3 py-1 text-xs font-medium text-text/70">
        Query
      </div>
      <textarea
        v-model="查询"
        placeholder="query { ... }"
        class="min-h-0 flex-1 resize-none bg-primary p-3 font-mono text-xs text-text placeholder-divider focus:outline-none"
      ></textarea>
      <div class="border-t border-divider px-3 py-1 text-xs font-medium text-text/70" v-pre>
        Variables（JSON，支持 {{环境变量}}）
      </div>
      <textarea
        v-model="变量json"
        class="h-28 resize-none bg-primary p-3 font-mono text-xs text-text placeholder-divider focus:outline-none"
      ></textarea>
      <!-- 操作名与请求头 -->
      <div class="border-t border-divider p-2">
        <div class="mb-2 flex items-center gap-2">
          <span class="text-xs font-medium text-text/70">操作名</span>
          <input
            v-model="操作名"
            placeholder="可选，多操作查询时指定 operationName"
            class="flex-1 rounded bg-primaryLight px-2 py-1 text-xs text-text placeholder-divider focus:outline-none focus:ring-1 focus:ring-accent"
          />
        </div>
        <p class="mb-1 text-xs font-medium text-text/70">请求头（Headers）</p>
        <KeyValueEditor v-model="请求头" 键列名="Header 名" 值列名="值" />
      </div>
      <!-- 脚本 -->
      <div class="grid grid-cols-2 gap-2 border-t border-divider p-2">
        <div>
          <p class="mb-1 text-xs font-medium text-text/70">前置脚本</p>
          <textarea
            v-model="前置脚本"
            placeholder="// env.setVariable / request.setHeader"
            class="h-20 w-full resize-y rounded bg-primaryLight p-2 font-mono text-xs text-text placeholder-divider focus:outline-none"
          ></textarea>
        </div>
        <div>
          <p class="mb-1 text-xs font-medium text-text/70">测试脚本</p>
          <textarea
            v-model="测试脚本"
            placeholder="// test.expect(response.status === 200, '状态码应为 200')"
            class="h-20 w-full resize-y rounded bg-primaryLight p-2 font-mono text-xs text-text placeholder-divider focus:outline-none"
          ></textarea>
        </div>
      </div>
    </section>
  </div>
</template>
