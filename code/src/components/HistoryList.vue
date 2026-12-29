<script setup lang="ts">
// 历史列表：请求历史记录、过滤、恢复请求、清空
import { ref, computed, onMounted } from "vue";
import { 读取历史, 清空历史, 删除历史 } from "../lib/tauri";
import { 使用请求仓库 } from "../stores/请求";
import type { 历史条目 } from "../lib/types";

const 条目列表 = ref<历史条目[]>([]);
/// 过滤关键字（URL 子串）
const 过滤 = ref("");

onMounted(加载);

async function 加载() {
  const 文件 = await 读取历史();
  条目列表.value = 文件.条目;
}

/// 过滤后的条目（按时间倒序）
const 过滤后 = computed(() => {
  const 关键字 = 过滤.value.trim().toLowerCase();
  const 列表 = [...条目列表.value].reverse();
  if (!关键字) return 列表;
  return 列表.filter((项) => 项.url.toLowerCase().includes(关键字));
});

/// 恢复请求到编辑区
const 请求仓库 = 使用请求仓库();
function 恢复(条目: 历史条目) {
  请求仓库.恢复请求(条目.请求);
}

/// 删除单条历史
async function 删除单条(标识: string) {
  await 删除历史(标识);
  条目列表.value = 条目列表.value.filter((项) => 项.id !== 标识);
}

/// 清空全部历史
async function 清空() {
  if (!confirm("确定清空全部历史记录？")) return;
  await 清空历史();
  条目列表.value = [];
}
</script>

<template>
  <div class="flex flex-col gap-2">
    <!-- 过滤与操作 -->
    <div class="flex gap-1">
      <input
        v-model="过滤"
        placeholder="过滤 URL"
        class="flex-1 rounded bg-primaryLight px-2 py-1.5 text-xs text-text placeholder-divider focus:outline-none focus:ring-1 focus:ring-accent"
      />
      <button
        class="rounded bg-error/20 px-2 py-1.5 text-xs text-error"
        @click="清空"
      >
        清空
      </button>
    </div>

    <!-- 历史条目 -->
    <div class="flex flex-col gap-1">
      <div
        v-for="项 in 过滤后"
        :key="项.id"
        class="group flex items-center gap-2 rounded px-2 py-1.5 hover:bg-secondaryLight"
      >
        <span
          class="w-12 shrink-0 text-xs font-semibold"
          :class="
            项.状态码 === null
              ? 'text-text/50'
              : (项.状态码 >= 200 && 项.状态码 < 300
                ? 'text-status-ok'
                : 项.状态码 >= 400
                  ? 'text-status-error'
                  : 'text-status-redirect')
          "
        >
          {{ 项.方法 }}
        </span>
        <button
          class="flex-1 truncate text-left text-xs text-text hover:text-accent"
          :title="项.url"
          @click="恢复(项)"
        >
          {{ 项.url }}
        </button>
        <span class="shrink-0 text-xs text-text/50">
          {{ 项.状态码 ?? "—" }}
        </span>
        <span class="shrink-0 text-xs text-text/50">
          {{ 项.耗时毫秒 ?? "—" }}ms
        </span>
        <button
          class="hidden text-xs text-error group-hover:block"
          @click="删除单条(项.id)"
        >
          删除
        </button>
      </div>
      <p v-if="过滤后.length === 0" class="text-xs text-text/50">
        暂无历史记录。发送请求后会自动记录。
      </p>
    </div>
  </div>
</template>
