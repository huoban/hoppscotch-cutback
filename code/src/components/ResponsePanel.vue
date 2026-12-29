<script setup lang="ts">
// 响应面板：状态码（带颜色）、耗时、大小、正文视图（原始/JSON 美化/响应头/测试断言）、复制、下载、图片预览
// 状态码颜色参考 Hoppscotch：2xx 绿、3xx 黄、4xx/5xx 红
import { ref, computed } from "vue";
import { 使用请求仓库 } from "../stores/请求";

const 仓库 = 使用请求仓库();

/// 视图模式
const 视图模式 = ref<"原始" | "美化" | "Headers" | "测试">("原始");

/// 状态码样式：2xx 绿 / 3xx 黄 / 4xx-5xx 红
function 状态样式(码: number): string {
  if (码 >= 200 && 码 < 300) return "text-status-ok";
  if (码 >= 300 && 码 < 400) return "text-status-redirect";
  return "text-status-error";
}

/// 字节数人类可读
function 人类大小(字节: number): string {
  if (字节 < 1024) return `${字节} B`;
  if (字节 < 1024 * 1024) return `${(字节 / 1024).toFixed(1)} KB`;
  return `${(字节 / 1024 / 1024).toFixed(2)} MB`;
}

/// 文本正文内容
const 文本正文 = computed(() => {
  const 载荷 = 仓库.当前响应;
  if (!载荷) return "";
  if (载荷.正文.类型 === "文本") return 载荷.正文.内容;
  return "";
});

/// 二进制正文 base64
const 二进制内容 = computed(() => {
  const 载荷 = 仓库.当前响应;
  if (!载荷) return "";
  if (载荷.正文.类型 === "二进制") return 载荷.正文.内容;
  return "";
});

/// 响应 Content-Type（小写）
const 响应内容类型 = computed(() => {
  const 载荷 = 仓库.当前响应;
  if (!载荷) return "";
  const 找到 = 载荷.响应头.find(([键]) => 键.toLowerCase() === "content-type");
  return (找到?.[1] ?? "").toLowerCase();
});

/// 是否图片响应（显示预览）
const 是图片 = computed(() => 响应内容类型.value.startsWith("image/") && 二进制内容.value !== "");

/// 美化 JSON（解析失败回退原文）
const 美化正文 = computed(() => {
  const 内容 = 文本正文.value;
  if (!内容) return "";
  try {
    return JSON.stringify(JSON.parse(内容), null, 2);
  } catch {
    return 内容;
  }
});

/// 显示的响应头（筛选空值）
const 响应头列表 = computed(() => {
  const 载荷 = 仓库.当前响应;
  if (!载荷) return [];
  return 载荷.响应头.filter(([键]) => 键 !== "");
});

/// 测试断言列表（兼容旧响应无断言字段）
const 断言列表 = computed(() => 仓库.当前响应?.断言 ?? []);
/// 通过的断言数
const 通过数 = computed(() => 断言列表.value.filter((项) => 项.通过).length);

/// 复制正文到剪贴板
async function 复制正文() {
  const 内容 =
    视图模式.value === "美化"
      ? 美化正文.value
      : 视图模式.value === "原始"
        ? 文本正文.value || 二进制内容.value
        : "";
  try {
    await navigator.clipboard.writeText(内容);
  } catch {
    // 剪贴板不可用时静默失败
  }
}

/// 下载响应正文为文件
function 下载正文() {
  const 载荷 = 仓库.当前响应;
  if (!载荷) return;
  let 数据: BlobPart;
  let 文件名 = "response";
  if (载荷.正文.类型 === "文本") {
    数据 = 载荷.正文.内容;
    const 类型 = 载荷.正文.内容类型;
    文件名 += 类型.includes("json") ? ".json" : 类型.includes("xml") ? ".xml" : 类型.includes("html") ? ".html" : ".txt";
  } else if (载荷.正文.类型 === "二进制") {
    // base64 解码为字节
    const 二进制 = atob(载荷.正文.内容);
    const 字节数组 = new Uint8Array(二进制.length);
    for (let 序 = 0; 序 < 二进制.length; 序++) 字节数组[序] = 二进制.charCodeAt(序);
    数据 = 字节数组;
    const 扩展 = 响应内容类型.value.split("/")[1]?.split(";")[0] ?? "bin";
    文件名 += `.${扩展}`;
  } else {
    文件名 += ".bin";
    数据 = "";
  }
  const 链接 = document.createElement("a");
  链接.href = URL.createObjectURL(new Blob([数据]));
  链接.download = 文件名;
  链接.click();
  URL.revokeObjectURL(链接.href);
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col bg-secondary">
    <!-- 空状态 -->
    <div
      v-if="!仓库.当前响应"
      class="flex flex-1 items-center justify-center text-xs text-text/50"
    >
      尚未发送请求。填写方法、URL 后点击「发送」。
    </div>
    <!-- 响应内容 -->
    <template v-else>
      <!-- 状态行 -->
      <div
        class="flex items-center gap-4 border-b border-divider px-3 py-2 text-xs"
      >
        <span :class="状态样式(仓库.当前响应.状态码)" class="font-semibold">
          {{ 仓库.当前响应.状态码 }}
        </span>
        <span class="text-text/70">
          耗时 {{ 仓库.当前响应.耗时毫秒 }} ms
        </span>
        <span class="text-text/70">
          大小 {{ 人类大小(仓库.当前响应.大小字节) }}
        </span>
        <span
          v-if="断言列表.length > 0"
          class="font-medium"
          :class="通过数 === 断言列表.length ? 'text-status-ok' : 'text-status-error'"
        >
          测试 {{ 通过数 }}/{{ 断言列表.length }}
        </span>
        <span class="ml-auto max-w-[50%] truncate text-text/50" :title="仓库.当前响应.最终url">
          {{ 仓库.当前响应.最终url }}
        </span>
      </div>
      <!-- 正文视图标签 -->
      <div class="flex gap-1 border-b border-divider px-3 py-1.5">
        <button
          v-for="模式 in (['原始', '美化', 'Headers', '测试'] as const)"
          :key="模式"
          class="rounded px-3 py-1 text-xs transition"
          :class="
            视图模式 === 模式
              ? 'bg-accent text-white'
              : 'text-text/70 hover:bg-secondaryLight'
          "
          @click="视图模式 = 模式"
        >
          {{ 模式 }}
        </button>
        <!-- 复制与下载按钮 -->
        <button
          class="ml-auto rounded px-3 py-1 text-xs text-accent hover:bg-secondaryLight"
          @click="复制正文"
        >
          复制正文
        </button>
        <button
          class="rounded px-3 py-1 text-xs text-accent hover:bg-secondaryLight"
          @click="下载正文"
        >
          下载
        </button>
      </div>
      <!-- 正文视图 -->
      <div class="min-h-0 flex-1 overflow-auto">
        <!-- 图片预览 -->
        <div v-if="视图模式 === '原始' && 是图片" class="p-3">
          <img
            :src="`data:${响应内容类型};base64,${二进制内容}`"
            alt="响应图片"
            class="max-h-96"
          />
        </div>
        <pre
          v-else-if="视图模式 === '原始'"
          class="p-3 font-mono text-xs text-text"
          >{{ 文本正文 || 二进制内容 }}</pre
        >
        <pre
          v-else-if="视图模式 === '美化'"
          class="p-3 font-mono text-xs text-text"
          >{{ 美化正文 }}</pre
        >
        <!-- 响应头 -->
        <table v-else-if="视图模式 === 'Headers'" class="w-full text-xs">
          <thead>
            <tr class="border-b border-divider text-left text-text/70">
              <th class="p-3 font-medium">响应头</th>
              <th class="p-3 font-medium">值</th>
            </tr>
          </thead>
          <tbody>
            <tr
              v-for="([键, 值], 索引) in 响应头列表"
              :key="索引"
              class="border-b border-divider/50"
            >
              <td class="p-3 font-mono text-accent">{{ 键 }}</td>
              <td class="p-3 font-mono text-text">{{ 值 }}</td>
            </tr>
          </tbody>
        </table>
        <!-- 测试断言 -->
        <div v-else class="flex flex-col gap-2 p-3 text-xs">
          <div
            v-if="仓库.当前响应.脚本错误"
            class="rounded border border-status-error/40 bg-status-error/10 px-3 py-2 text-status-error"
          >
            {{ 仓库.当前响应.脚本错误 }}
          </div>
          <p v-if="断言列表.length === 0 && !仓库.当前响应.脚本错误" class="text-text/50">
            未配置测试脚本或未收集到断言。在请求「脚本」标签的测试脚本中使用 test.expect(条件, 说明)。
          </p>
          <div
            v-for="(断言, 索引) in 断言列表"
            :key="索引"
            class="rounded border px-3 py-2"
            :class="断言.通过 ? 'border-status-ok/40 bg-status-ok/10' : 'border-status-error/40 bg-status-error/10'"
          >
            <div class="flex items-center gap-2">
              <span class="font-semibold" :class="断言.通过 ? 'text-status-ok' : 'text-status-error'">
                {{ 断言.通过 ? "通过" : "失败" }}
              </span>
              <span class="font-mono text-text">{{ 断言.表达式 }}</span>
            </div>
            <p v-if="!断言.通过" class="mt-1 text-status-error">{{ 断言.说明 }}</p>
          </div>
        </div>
      </div>
    </template>
  </div>
</template>
