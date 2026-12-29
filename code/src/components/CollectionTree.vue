<script setup lang="ts">
// 集合树容器：根级操作（新建文件夹/保存当前请求/导出/导入）+ TreeNode 递归渲染 + 对话框
import { ref, computed, onMounted } from "vue";
import TreeNode from "./TreeNode.vue";
import { 使用集合仓库 } from "../stores/集合";
import { 使用请求仓库 } from "../stores/请求";
import { 导入openapi } from "../lib/tauri";
import type { 集合节点 } from "../lib/types";

const 仓库 = 使用集合仓库();
const 请求仓库 = 使用请求仓库();

/// 新建文件夹对话框
const 新建文件夹中 = ref(false);
const 新建文件夹名 = ref("");
/// 目标父 ID（空串=根级）
const 新建文件夹父 = ref("");

/// 重命名对话框
const 重命名中 = ref(false);
const 重命名目标 = ref<集合节点 | null>(null);
const 重命名值 = ref("");

onMounted(() => {
  void 仓库.加载();
});

/// 打开新建文件夹对话框
function 打开新建文件夹(父id: string) {
  新建文件夹父.value = 父id;
  新建文件夹名.value = "";
  新建文件夹中.value = true;
}

/// 确认新建文件夹
async function 确认新建文件夹() {
  if (!新建文件夹名.value.trim()) return;
  await 仓库.新建文件夹(新建文件夹父.value, 新建文件夹名.value.trim());
  新建文件夹中.value = false;
}

/// 打开重命名对话框
function 打开重命名(节点: 集合节点) {
  重命名目标.value = 节点;
  重命名值.value = 节点.名称;
  重命名中.value = true;
}

/// 确认重命名
async function 确认重命名() {
  if (重命名目标.value) {
    await 仓库.重命名(idOf(重命名目标.value), 重命名值.value.trim());
  }
  重命名中.value = false;
}

/// 保存当前请求对话框状态
const 保存对话框中 = ref(false);
const 保存名称 = ref("");
/// 目标父文件夹 ID（空串=根）
const 保存路径 = ref("");

interface 路径选项项 {
  id: string;
  显示: string;
}

/// 递归收集集合树中的文件夹节点，生成可选节点路径
function 收集文件夹(节点列表: 集合节点[], 前缀: string, 结果: 路径选项项[]) {
  for (const 节点 of 节点列表) {
    if (!("子节点" in 节点)) continue;
    const 显示 = 前缀 ? `${前缀} / ${节点.名称}` : 节点.名称;
    结果.push({ id: 节点.id, 显示 });
    收集文件夹(节点.子节点, 显示, 结果);
  }
}

/// 可选保存位置（根 + 全部文件夹）
const 路径选项 = computed<路径选项项[]>(() => {
  const 结果: 路径选项项[] = [{ id: "", 显示: "根" }];
  收集文件夹(仓库.集合文件.树, "", 结果);
  return 结果;
});

/// 打开保存当前请求对话框；传入父id 表示从文件夹“+ 请求”新建
function 打开保存对话框(指定父id?: string) {
  if (指定父id !== undefined) {
    保存名称.value = "新请求";
    保存路径.value = 指定父id;
  } else {
    const 来源 = 请求仓库.当前来源;
    if (来源) {
      const 当前位置 = 仓库.查找节点信息(来源.节点id);
      保存名称.value = 当前位置?.名称 ?? 来源.名称;
      保存路径.value = 当前位置?.父id ?? 来源.父id;
    } else {
      保存名称.value = "新请求";
      保存路径.value = "";
    }
  }
  // 预填路径已不存在时回退到根
  if (!路径选项.value.some((项) => 项.id === 保存路径.value)) {
    保存路径.value = "";
  }
  保存对话框中.value = true;
}

/// 确认保存当前请求
async function 确认保存请求() {
  const 名称 = 保存名称.value.trim();
  if (!名称) return;
  try {
    await 仓库.保存请求条目(保存路径.value, 名称);
    保存对话框中.value = false;
  } catch (错误) {
    alert(`保存失败：${错误}`);
  }
}

/// 导出集合：复制 JSON 到剪贴板
async function 导出集合() {
  const 文本 = await 仓库.导出();
  try {
    await navigator.clipboard.writeText(文本);
    alert("集合 JSON 已复制到剪贴板");
  } catch {
    prompt("集合 JSON（可复制保存）：", 文本);
  }
}

/// 导入集合
async function 导入集合() {
  const 文本 = prompt("粘贴集合 JSON：");
  if (!文本) return;
  try {
    await 仓库.导入(文本);
  } catch (错误) {
    alert(`导入失败：${错误}`);
  }
}

/// 导入 OpenAPI/Swagger（JSON/YAML）
async function 导入OpenAPI() {
  const 文本 = prompt("粘贴 OpenAPI/Swagger JSON 或 YAML：");
  if (!文本) return;
  try {
    const 数量 = await 导入openapi(文本);
    await 仓库.加载();
    alert(`已导入 ${数量} 个请求`);
  } catch (错误) {
    alert(`OpenAPI 导入失败：${错误}`);
  }
}

/// 取节点 ID
function idOf(节点: 集合节点): string {
  return "类型" in 节点 ? (节点 as any).id : "";
}
</script>

<template>
  <div class="flex flex-col gap-1">
    <!-- 根级操作 -->
    <div class="flex gap-1 border-b border-divider pb-2">
      <button
        class="rounded px-2 py-1 text-xs text-accent hover:bg-secondaryLight"
        @click="打开新建文件夹('')"
      >
        + 文件夹
      </button>
      <button
        class="rounded px-2 py-1 text-xs text-accent hover:bg-secondaryLight"
        @click="打开保存对话框()"
      >
        保存当前请求
      </button>
      <button
        class="ml-auto rounded px-2 py-1 text-xs text-text/70 hover:bg-secondaryLight"
        @click="导出集合"
      >
        导出
      </button>
      <button
        class="rounded px-2 py-1 text-xs text-text/70 hover:bg-secondaryLight"
        @click="导入集合"
      >
        导入
      </button>
      <button
        class="rounded px-2 py-1 text-xs text-text/70 hover:bg-secondaryLight"
        @click="导入OpenAPI"
      >
        导入 OpenAPI
      </button>
    </div>

    <!-- 树（递归渲染） -->
    <div class="flex flex-col">
      <template v-for="(节点, 索引) in 仓库.集合文件.树" :key="索引">
        <TreeNode
          :节点="节点"
          :层级="0"
          @新建子请求="打开保存对话框"
          @重命名="打开重命名"
        />
      </template>
      <p v-if="仓库.集合文件.树.length === 0" class="text-xs text-text/50">
        集合为空。保存当前请求或导入集合 JSON。
      </p>
    </div>

    <!-- 保存当前请求对话框 -->
    <div
      v-if="保存对话框中"
      class="fixed inset-0 z-50 flex items-center justify-center bg-black/50"
      @click.self="保存对话框中 = false"
    >
      <div class="w-96 rounded bg-primaryLight p-4">
        <p class="mb-2 text-sm text-text">保存当前请求</p>
        <p class="mb-1 text-xs text-text/70">请求名称</p>
        <input
          v-model="保存名称"
          placeholder="请求名称"
          class="w-full rounded bg-primary px-2 py-1.5 text-sm text-text placeholder-divider focus:outline-none focus:ring-1 focus:ring-accent"
          @keydown.enter="确认保存请求"
        />
        <p class="mb-1 mt-3 text-xs text-text/70">配置节点路径</p>
        <select
          v-model="保存路径"
          class="w-full rounded bg-primary px-2 py-1.5 text-sm text-text focus:outline-none focus:ring-1 focus:ring-accent"
        >
          <option v-for="项 in 路径选项" :key="项.id" :value="项.id">
            {{ 项.显示 }}
          </option>
        </select>
        <div class="mt-3 flex justify-end gap-2">
          <button
            class="rounded px-3 py-1 text-xs text-text/70"
            @click="保存对话框中 = false"
          >
            取消
          </button>
          <button
            class="rounded bg-accent px-3 py-1 text-xs text-white disabled:opacity-50"
            :disabled="!保存名称.trim()"
            @click="确认保存请求"
          >
            确定
          </button>
        </div>
      </div>
    </div>

    <!-- 新建文件夹对话框 -->
    <div
      v-if="新建文件夹中"
      class="fixed inset-0 z-50 flex items-center justify-center bg-black/50"
      @click.self="新建文件夹中 = false"
    >
      <div class="w-80 rounded bg-primaryLight p-4">
        <p class="mb-2 text-sm text-text">新建文件夹</p>
        <input
          v-model="新建文件夹名"
          class="w-full rounded bg-primary px-2 py-1.5 text-sm text-text"
          @keydown.enter="确认新建文件夹"
        />
        <div class="mt-3 flex justify-end gap-2">
          <button
            class="rounded px-3 py-1 text-xs text-text/70"
            @click="新建文件夹中 = false"
          >
            取消
          </button>
          <button
            class="rounded bg-accent px-3 py-1 text-xs text-white"
            @click="确认新建文件夹"
          >
            确定
          </button>
        </div>
      </div>
    </div>

    <!-- 重命名对话框 -->
    <div
      v-if="重命名中"
      class="fixed inset-0 z-50 flex items-center justify-center bg-black/50"
      @click.self="重命名中 = false"
    >
      <div class="w-80 rounded bg-primaryLight p-4">
        <p class="mb-2 text-sm text-text">重命名</p>
        <input
          v-model="重命名值"
          class="w-full rounded bg-primary px-2 py-1.5 text-sm text-text"
          @keydown.enter="确认重命名"
        />
        <div class="mt-3 flex justify-end gap-2">
          <button
            class="rounded px-3 py-1 text-xs text-text/70"
            @click="重命名中 = false"
          >
            取消
          </button>
          <button
            class="rounded bg-accent px-3 py-1 text-xs text-white"
            @click="确认重命名"
          >
            确定
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
