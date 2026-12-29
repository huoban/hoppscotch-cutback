// 主题应用：跟随系统 / 浅色 / 深色；通过在 <html> 上切换 .dark 类生效
import type { 主题Mode } from "./types";

const 系统深色 = window.matchMedia("(prefers-color-scheme: dark)");
let 当前主题: 主题Mode = "系统";

/// 根据当前主题与系统偏好刷新根元素类名
function 刷新() {
  const 深色 = 当前主题 === "深色" || (当前主题 === "系统" && 系统深色.matches);
  document.documentElement.classList.toggle("dark", 深色);
}

/// 应用主题（系统主题变化时自动重新计算）
export function 应用主题(主题: 主题Mode) {
  当前主题 = 主题;
  刷新();
}

// 系统深浅色切换时，仅"跟随系统"模式下生效
系统深色.addEventListener("change", 刷新);
