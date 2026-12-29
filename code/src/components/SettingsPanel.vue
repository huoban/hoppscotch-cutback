<script setup lang="ts">
// 设置面板：HTTP/HTTPS 代理配置与历史记录上限（持久化到 settings.json）
import { ref, onMounted } from "vue";
import { 读取设置, 保存设置 } from "../lib/tauri";
import type { 设置 } from "../lib/types";

/// 设置数据（完整结构，避免覆盖缺省字段）
const 设置数据 = ref<设置>({
  schema_version: 1,
  代理: null,
  历史上限: 500,
  快捷键: {},
});

/// 代理地址
const 代理地址 = ref("");
/// 代理启用
const 代理启用 = ref(false);
/// 保存结果提示
const 提示 = ref("");

onMounted(async () => {
  try {
    const 值 = await 读取设置();
    设置数据.value = 值;
    代理地址.value = 值.代理?.地址 ?? "";
    代理启用.value = 值.代理?.启用 ?? false;
  } catch (错误) {
    提示.value = `读取设置失败：${错误}`;
  }
});

/// 保存代理与历史上限
async function 保存() {
  try {
    await 保存设置({
      ...设置数据.value,
      代理: {
        地址: 代理地址.value.trim(),
        启用: 代理启用.value,
      },
      历史上限: Math.max(1, Number(设置数据.value.历史上限) || 500),
    });
    提示.value = "已保存";
  } catch (错误) {
    提示.value = `保存失败：${错误}`;
  }
}
</script>

<template>
  <div class="flex flex-col gap-3 text-xs">
    <!-- 代理配置 -->
    <div class="flex flex-col gap-2">
      <p class="font-medium text-text">HTTP/HTTPS 代理</p>
      <label class="flex items-center gap-2 text-text/70">
        <input type="checkbox" v-model="代理启用" class="accent-accent" />
        启用代理
      </label>
      <input
        v-model="代理地址"
        placeholder="http://127.0.0.1:7890"
        class="rounded bg-primaryLight px-2 py-1.5 text-text placeholder-divider focus:outline-none focus:ring-1 focus:ring-accent"
      />
      <p class="text-text/50">用于隐藏 IP 或访问受限网络；Rust 后端发请求时生效。</p>
    </div>
    <!-- 历史上限 -->
    <div class="flex flex-col gap-2 border-t border-divider pt-2">
      <p class="font-medium text-text">历史记录上限</p>
      <input
        v-model.number="设置数据.历史上限"
        type="number"
        min="1"
        max="10000"
        class="rounded bg-primaryLight px-2 py-1.5 text-text focus:outline-none focus:ring-1 focus:ring-accent"
      />
      <p class="text-text/50">超出上限时自动丢弃最旧记录（默认 500）。</p>
    </div>
    <!-- 保存 -->
    <div class="flex items-center gap-2">
      <button
        class="rounded bg-accent px-3 py-1.5 text-white hover:bg-accentLight"
        @click="保存"
      >
        保存设置
      </button>
      <span class="text-text/50">{{ 提示 }}</span>
    </div>
  </div>
</template>
