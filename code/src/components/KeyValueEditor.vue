<script setup lang="ts">
// 键值对编辑器：参数、请求头、表单字段通用表格（参考 Hoppscotch KeyValue 组件交互）
import { ref } from "vue";
import type { 键值对 } from "../lib/types";

const props = defineProps<{
  /// 当前键值对列表（v-model 标准 prop）
  modelValue: 键值对[];
  /// 表格键列名
  键列名?: string;
  /// 表格值列名
  值列名?: string;
}>();

const emit = defineEmits<{
  (e: "update:modelValue", 值: 键值对[]): void;
}>();

/// 批量编辑模式
const 批量模式 = ref(false);
/// 批量编辑文本（每行 键: 值）
const 批量文本 = ref("");

/// 进入批量编辑：把当前列表转为文本
function 进入批量编辑() {
  批量文本.value = props.modelValue
    .filter((项) => 项.键 !== "" || 项.值 !== "")
    .map((项) => `${项.键}: ${项.值}`)
    .join("\n");
  批量模式.value = true;
}

/// 应用批量编辑文本
function 应用批量编辑() {
  const 列表: 键值对[] = [];
  for (const 行 of 批量文本.value.split("\n")) {
    const 去空行 = 行.trim();
    if (!去空行) continue;
    const 冒号位置 = 去空行.indexOf(":");
    if (冒号位置 === -1) {
      列表.push({ 键: 去空行, 值: "", 启用: true });
    } else {
      列表.push({
        键: 去空行.slice(0, 冒号位置).trim(),
        值: 去空行.slice(冒号位置 + 1).trim(),
        启用: true,
      });
    }
  }
  if (列表.length === 0) 列表.push({ 键: "", 值: "", 启用: true });
  emit("update:modelValue", 列表);
  批量模式.value = false;
}

/// 切换某行启用状态
function 切换启用(索引: number) {
  const 副本 = props.modelValue.map((项) => ({ ...项 }));
  副本[索引].启用 = !副本[索引].启用;
  emit("update:modelValue", 副本);
}

/// 删除某行
function 删除行(索引: number) {
  const 副本 = props.modelValue.map((项) => ({ ...项 }));
  副本.splice(索引, 1);
  emit("update:modelValue", 副本);
}

/// 新增空行
function 新增行() {
  emit("update:modelValue", [
    ...props.modelValue,
    { 键: "", 值: "", 启用: true },
  ]);
}

/// 输入变化时通知父组件（v-model 已直接改项内容，这里仅触发列表更新）
function 通知变化() {
  emit("update:modelValue", props.modelValue.map((项) => ({ ...项 })));
}
</script>

<template>
  <div class="flex flex-col">
    <!-- 批量编辑模式 -->
    <div v-if="批量模式" class="flex flex-col gap-2 p-2">
      <p class="text-xs text-text/60">批量编辑：每行「键: 值」，留空行忽略</p>
      <textarea
        v-model="批量文本"
        class="h-40 w-full resize-y rounded bg-primaryLight p-2 font-mono text-xs text-text placeholder-divider focus:outline-none focus:ring-1 focus:ring-accent"
        placeholder="键: 值"
      ></textarea>
      <div class="flex gap-2">
        <button
          class="rounded bg-accent px-3 py-1 text-xs text-white"
          @click="应用批量编辑"
        >
          应用
        </button>
        <button
          class="rounded bg-secondaryLight px-3 py-1 text-xs text-text/70"
          @click="批量模式 = false"
        >
          取消
        </button>
      </div>
    </div>
    <template v-else>
      <!-- 工具行 -->
      <div class="flex justify-end px-2 pt-1">
        <button
          class="text-xs text-accent hover:underline"
          @click="进入批量编辑"
        >
          批量编辑
        </button>
      </div>
      <!-- 表头 -->
      <div
        class="grid grid-cols-[24px_1fr_1fr_32px] gap-2 border-b border-divider px-2 py-1 text-xs font-medium text-text/70"
      >
        <div></div>
        <div>{{ 键列名 ?? "键" }}</div>
        <div>{{ 值列名 ?? "值" }}</div>
        <div></div>
      </div>
      <!-- 行 -->
      <div class="flex flex-col">
        <div
          v-for="(项, 索引) in modelValue"
          :key="索引"
          class="grid grid-cols-[24px_1fr_1fr_32px] gap-2 px-2 py-1"
        >
          <input
            type="checkbox"
            class="mt-1 accent-accent"
            :checked="项.启用"
            @change="切换启用(索引)"
          />
          <input
            v-model="项.键"
            placeholder="键"
            class="bg-primaryLight text-text placeholder-divider focus:outline-none focus:ring-1 focus:ring-accent"
            @input="通知变化"
          />
          <input
            v-model="项.值"
            placeholder="值"
            class="bg-primaryLight text-text placeholder-divider focus:outline-none focus:ring-1 focus:ring-accent"
            @input="通知变化"
          />
          <button
            class="text-text/50 hover:text-error"
            title="删除此行"
            @click="删除行(索引)"
          >
            <svg
              class="h-4 w-4"
              fill="none"
              viewBox="0 0 24 24"
              stroke="currentColor"
              stroke-width="2"
            >
              <path
                stroke-linecap="round"
                stroke-linejoin="round"
                d="M6 18L18 6M6 6l12 12"
              />
            </svg>
          </button>
        </div>
        <!-- 新增行 -->
        <button
          class="border-t border-divider px-2 py-1.5 text-xs text-accent hover:bg-secondaryLight"
          @click="新增行"
        >
          + 新增一行
        </button>
      </div>
    </template>
  </div>
</template>
