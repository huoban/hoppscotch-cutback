<script setup lang="ts">
// ApiDebug 主布局：参考 Hoppscotch 的三栏结构
// 左侧栏（集合/环境/历史）+ 中间请求面板 + 右侧响应面板
import { ref, onMounted } from "vue";
import HttpPanel from "./components/HttpPanel.vue";
import ResponsePanel from "./components/ResponsePanel.vue";
import RealtimePanel from "./components/RealtimePanel.vue";
import GraphqlPanel from "./components/GraphqlPanel.vue";
import CollectionTree from "./components/CollectionTree.vue";
import EnvironmentManager from "./components/EnvironmentManager.vue";
import HistoryList from "./components/HistoryList.vue";
import SettingsPanel from "./components/SettingsPanel.vue";
import { 读取设置 } from "./lib/tauri";
import { 应用主题 } from "./lib/theme";

// 当前激活的左侧栏标签
const 激活标签 = ref<"集合" | "环境" | "历史" | "设置">("集合");

// 主区域协议：REST / GraphQL / WebSocket / SSE
const 协议 = ref<"REST" | "GraphQL" | "WebSocket" | "SSE">("REST");

// 启动时读取设置并应用主题
onMounted(async () => {
  try {
    const 设置 = await 读取设置();
    应用主题(设置.主题);
  } catch (错误) {
    console.error("读取主题设置失败", 错误);
  }
});
</script>

<template>
  <div class="flex h-full w-full flex-col bg-primary text-text">
    <div class="flex min-h-0 flex-1">
      <!-- 左侧栏：集合 / 环境 / 历史 -->
      <aside
        class="flex w-64 flex-none flex-col border-r border-divider bg-primaryDark"
      >
        <nav class="flex gap-1 p-2">
          <button
            v-for="标签 in (['集合', '环境', '历史', '设置'] as const)"
            :key="标签"
            class="rounded px-3 py-1.5 text-xs font-medium transition"
            :class="
              激活标签 === 标签
                ? 'bg-accent text-white'
                : 'bg-transparent text-text/70 hover:bg-secondaryLight'
            "
            @click="激活标签 = 标签"
          >
            {{ 标签 }}
          </button>
        </nav>
        <div class="min-h-0 flex-1 overflow-auto p-2">
          <CollectionTree v-if="激活标签 === '集合'" />
          <EnvironmentManager v-else-if="激活标签 === '环境'" />
          <HistoryList v-else-if="激活标签 === '历史'" />
          <SettingsPanel v-else />
        </div>
      </aside>

      <!-- 主区域：协议切换 + 请求面板 / 实时面板 + 响应面板 -->
      <main class="flex min-w-0 flex-1 flex-col">
        <!-- 协议切换 -->
        <nav class="flex gap-1 border-b border-divider bg-primaryDark px-3 py-1.5">
          <button
            v-for="项 in (['REST', 'GraphQL', 'WebSocket', 'SSE'] as const)"
            :key="项"
            class="rounded px-3 py-1 text-xs font-medium transition"
            :class="
              协议 === 项
                ? 'bg-accent text-white'
                : 'text-text/70 hover:bg-secondaryLight'
            "
            @click="协议 = 项"
          >
            {{ 项 }}
          </button>
        </nav>
        <div class="flex min-h-0 flex-1">
          <!-- 请求面板（REST） -->
          <section
            v-if="协议 === 'REST'"
            class="flex w-1/2 min-w-0 flex-col border-r border-divider"
          >
            <HttpPanel />
          </section>
          <!-- GraphQL 面板 -->
          <section v-else-if="协议 === 'GraphQL'" class="flex w-1/2 min-w-0 flex-col border-r border-divider">
            <GraphqlPanel />
          </section>
          <!-- 实时面板（WebSocket / SSE） -->
          <section v-else class="flex w-1/2 min-w-0 flex-col">
            <RealtimePanel />
          </section>
          <!-- 响应面板（仅 REST 与 GraphQL 显示） -->
          <section
            v-if="协议 === 'REST' || 协议 === 'GraphQL'"
            class="flex w-1/2 min-w-0 flex-col"
          >
            <ResponsePanel />
          </section>
        </div>
      </main>
    </div>
  </div>
</template>
