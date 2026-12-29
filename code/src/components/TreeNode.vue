<script setup lang="ts">
// 集合树节点：递归渲染文件夹/请求（参考 Hoppscotch Collections 树交互）
import { reactive } from "vue";
import { 使用集合仓库 } from "../stores/集合";
import { 使用请求仓库 } from "../stores/请求";
import type { 集合节点 } from "../lib/types";

/// 展开状态：模块级 Set，跨所有树节点共享
const 展开id集合 = reactive(new Set<string>());

const props = defineProps<{
  /// 当前节点
  节点: 集合节点;
  /// 缩进层级（根为 0）
  层级: number;
}>();

const emit = defineEmits<{
  (e: "新建子请求", 父id: string): void;
  (e: "重命名", 节点: 集合节点): void;
}>();

const 仓库 = 使用集合仓库();
const 请求仓库 = 使用请求仓库();

/// 取节点 ID
function idOf(节点: 集合节点): string {
  return "类型" in 节点 ? (节点 as any).id : "";
}

/// 是否文件夹
function 是文件夹(节点: 集合节点): boolean {
  return "子节点" in 节点;
}

/// 切换展开
function 切换展开(id: string) {
  if (展开id集合.has(id)) 展开id集合.delete(id);
  else 展开id集合.add(id);
}

/// 恢复请求到编辑区，并记录其集合节点来源
function 恢复请求() {
  if (是文件夹(props.节点)) return;
  const 节点id = idOf(props.节点);
  const 位置 = 仓库.查找节点信息(节点id);
  请求仓库.恢复请求(
    (props.节点 as any).请求,
    {
      节点id,
      名称: 位置?.名称 ?? props.节点.名称,
      父id: 位置?.父id ?? "",
    },
    仓库.查找节点路径(节点id) ?? undefined,
  );
}

/// 删除节点
async function 删除节点() {
  if (!confirm(`确定删除「${props.节点.名称}」？子内容将一并删除。`)) return;
  await 仓库.删除(idOf(props.节点));
}
</script>

<template>
  <div>
    <!-- 节点行 -->
    <div
      class="group flex items-center gap-1 rounded px-1 py-1 hover:bg-secondaryLight"
      :style="{ paddingLeft: `${层级 * 12 + 4}px` }"
    >
      <button
        v-if="是文件夹(节点)"
        class="w-4 text-xs text-text/70"
        @click="切换展开(idOf(节点))"
      >
        {{ 展开id集合.has(idOf(节点)) ? "▼" : "▶" }}
      </button>
      <span v-else class="w-4"></span>
      <button
        class="flex-1 truncate text-left text-xs text-text hover:text-accent"
        :title="节点.名称"
        @click="是文件夹(节点) ? 切换展开(idOf(节点)) : 恢复请求()"
      >
        {{ 节点.名称 }}
      </button>
      <button
        v-if="是文件夹(节点)"
        class="hidden px-1 text-xs text-accent group-hover:block"
        @click="emit('新建子请求', idOf(节点))"
      >
        + 请求
      </button>
      <button
        class="hidden px-1 text-xs text-text/70 group-hover:block"
        @click="emit('重命名', 节点)"
      >
        重命名
      </button>
      <button
        class="hidden px-1 text-xs text-error group-hover:block"
        @click="删除节点()"
      >
        删除
      </button>
    </div>
    <!-- 文件夹子节点（递归） -->
    <template v-if="是文件夹(节点) && 展开id集合.has(idOf(节点))">
      <div v-for="(子, 索引) in (节点 as any).子节点" :key="索引">
        <TreeNode
          :节点="子"
          :层级="层级 + 1"
          @新建子请求="(父id: string) => emit('新建子请求', 父id)"
          @重命名="(目标: 集合节点) => emit('重命名', 目标)"
        />
      </div>
    </template>
  </div>
</template>
