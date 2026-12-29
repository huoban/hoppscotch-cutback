<script setup lang="ts">
// 环境管理：环境增删改查、变量编辑、激活环境切换
// 变量替换在 Rust 侧请求发出前完成（{{变量名}} 占位符）
import { ref, onMounted, onUnmounted, watch } from "vue";
import { 读取环境, 保存环境 } from "../lib/tauri";
import type { 环境, 键值对 } from "../lib/types";

/// 环境文件数据
const 环境列表 = ref<环境[]>([]);
/// 当前激活环境 ID
const 激活id = ref<string | null>(null);

/// 加载完成标记（避免加载过程触发自动保存）
let 已加载 = false;
/// 待保存标记与防抖定时器
let 待保存 = false;
let 保存定时器: ReturnType<typeof setTimeout> | null = null;

onMounted(加载);
onUnmounted(() => {
  // 离开面板时立即落盘未保存编辑
  void 立即保存();
});

async function 加载() {
  const 文件 = await 读取环境();
  环境列表.value = 文件.环境列表;
  激活id.value = 文件.当前激活环境;
  已加载 = true;
}

/// 调度自动保存（500ms 防抖）
function 调度保存() {
  if (!已加载) return;
  待保存 = true;
  if (保存定时器) clearTimeout(保存定时器);
  保存定时器 = setTimeout(() => {
    void 立即保存();
  }, 500);
}

/// 立即保存摘要：有待保存内容时写盘
async function 立即保存() {
  if (保存定时器) {
    clearTimeout(保存定时器);
    保存定时器 = null;
  }
  if (!待保存) return;
  待保存 = false;
  try {
    await 保存();
  } catch (错误) {
    console.error("保存环境失败", 错误);
  }
}

/// 持久化
async function 保存() {
  if (保存定时器) {
    clearTimeout(保存定时器);
    保存定时器 = null;
  }
  待保存 = false;
  await 保存环境({
    schema_version: 1,
    工作区标识: "个人",
    环境列表: 环境列表.value,
    当前激活环境: 激活id.value,
  });
}

// 变量/环境名/激活状态任何变化自动保存（同步 flush 跳过加载过程）
watch([环境列表, 激活id], 调度保存, { deep: true, flush: "sync" });

/// 新建环境
function 新建环境() {
  const 名称 = prompt("环境名称：", "新环境");
  if (!名称) return;
  环境列表.value.push({
    id: crypto.randomUUID(),
    名称,
    变量: [{ 键: "", 值: "", 启用: true }],
  });
  void 保存();
}

/// 删除环境
async function 删除环境(环境项: 环境) {
  if (!confirm(`确定删除环境「${环境项.名称}」？`)) return;
  环境列表.value = 环境列表.value.filter((项) => 项.id !== 环境项.id);
  if (激活id.value === 环境项.id) 激活id.value = null;
  await 保存();
}

/// 切换激活环境
async function 切换激活(id: string | null) {
  激活id.value = id;
  await 保存();
}

/// 新建变量行
function 新增变量(环境项: 环境) {
  环境项.变量.push({ 键: "", 值: "", 启用: true });
  void 保存();
}

/// 删除变量行
function 删除变量(环境项: 环境, 索引: number) {
  环境项.变量.splice(索引, 1);
  void 保存();
}

/// 变量编辑后显式保存（操作按钮触发）
async function 保存变更() {
  await 保存();
}

/// 重命名环境
function 重命名环境(环境项: 环境) {
  const 新名 = prompt("环境名称：", 环境项.名称);
  if (!新名 || !新名.trim()) return;
  环境项.名称 = 新名.trim();
}
</script>

<template>
  <div class="flex flex-col gap-2">
    <!-- 激活环境选择 -->
    <div class="flex items-center gap-2">
      <select
        v-model="激活id"
        class="flex-1 rounded bg-primaryLight px-2 py-1.5 text-xs text-text focus:outline-none focus:ring-1 focus:ring-accent"
        @change="切换激活(激活id)"
      >
        <option :value="null">无激活环境</option>
        <option v-for="项 in 环境列表" :key="项.id" :value="项.id">
          {{ 项.名称 }}
        </option>
      </select>
      <button
        class="rounded bg-accent px-3 py-1.5 text-xs text-white"
        @click="新建环境"
      >
        + 新建
      </button>
    </div>

    <!-- 环境列表 -->
    <div class="flex flex-col gap-2">
      <div
        v-for="项 in 环境列表"
        :key="项.id"
        class="rounded border border-divider bg-primaryLight p-2"
      >
        <div class="flex items-center gap-2">
          <button
            class="flex-1 text-left text-xs font-medium text-text"
            @click="切换激活(激活id === 项.id ? null : 项.id)"
          >
            {{ 激活id === 项.id ? "● " : "" }}{{ 项.名称 }}
          </button>
          <button
            class="text-xs text-text/70 hover:text-accent"
            @click="重命名环境(项)"
          >
            重命名
          </button>
          <button
            class="text-xs text-error"
            @click="删除环境(项)"
          >
            删除
          </button>
        </div>
        <!-- 变量表 -->
        <div class="mt-2 flex flex-col gap-1">
          <div
            v-for="(变量, 索引) in 项.变量"
            :key="索引"
            class="grid grid-cols-[1fr_1fr_24px] gap-1"
          >
            <input
              v-model="变量.键"
              placeholder="变量名"
              class="bg-primary px-2 py-1 text-xs text-text placeholder-divider focus:outline-none focus:ring-1 focus:ring-accent"
              
            />
            <input
              v-model="变量.值"
              placeholder="值"
              class="bg-primary px-2 py-1 text-xs text-text placeholder-divider focus:outline-none focus:ring-1 focus:ring-accent"
              
            />
            <input
              type="checkbox"
              class="mt-1 accent-accent"
              v-model="变量.启用"
            />
          </div>
          <div class="mt-1 flex gap-2">
            <button
              class="rounded bg-accent px-2 py-0.5 text-xs text-white"
              @click="新增变量(项)"
            >
              + 变量
            </button>
            <button
              class="rounded bg-secondaryLight px-2 py-0.5 text-xs text-text/70"
              @click="保存变更"
            >
              保存
            </button>
          </div>
        </div>
      </div>
      <p v-if="环境列表.length === 0" v-pre class="text-xs text-text/50">
        尚无环境。新建环境后，在请求中使用 {{变量名}} 占位符。
      </p>
    </div>
  </div>
</template>
