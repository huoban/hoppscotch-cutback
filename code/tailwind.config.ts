import type { Config } from "tailwindcss";

// 颜色通过 CSS 变量提供，支持浅色/深色主题切换（变量定义见 src/style.css）
const 颜色 = (变量名: string) => `rgb(var(${变量名}) / <alpha-value>)`;

// ApiDebug 主题 token：参考 Hoppscotch 面板布局
export default {
  darkMode: "class",
  content: ["./index.html", "./src/**/*.{vue,ts}"],
  theme: {
    extend: {
      colors: {
        primary: {
          DEFAULT: 颜色("--color-primary"),
          Light: 颜色("--color-primary-light"),
          Dark: 颜色("--color-primary-dark"),
        },
        secondary: {
          DEFAULT: 颜色("--color-secondary"),
          Light: 颜色("--color-secondary-light"),
          Dark: 颜色("--color-secondary-dark"),
        },
        divider: 颜色("--color-divider"),
        accent: {
          DEFAULT: 颜色("--color-accent"),
          Light: 颜色("--color-accent-light"),
          Dark: 颜色("--color-accent-dark"),
        },
        text: {
          DEFAULT: 颜色("--color-text"),
          Light: 颜色("--color-text-light"),
          Dark: 颜色("--color-text-dark"),
        },
        error: 颜色("--color-error"),
        // HTTP 方法标签颜色（参考 Hoppscotch getMethodLabelColor）
        method: {
          get: 颜色("--color-method-get"),
          post: 颜色("--color-method-post"),
          put: 颜色("--color-method-put"),
          delete: 颜色("--color-method-delete"),
          patch: 颜色("--color-method-patch"),
          head: 颜色("--color-method-head"),
          options: 颜色("--color-method-options"),
        },
        status: {
          ok: 颜色("--color-status-ok"),
          redirect: 颜色("--color-status-redirect"),
          error: 颜色("--color-status-error"),
          info: 颜色("--color-status-info"),
        },
      },
      fontFamily: {
        sans: [
          "Inter",
          "system-ui",
          "-apple-system",
          "Segoe UI",
          "Roboto",
          "Helvetica Neue",
          "Arial",
          "Noto Sans SC",
          "PingFang SC",
          "Microsoft YaHei",
          "sans-serif",
        ],
        mono: [
          "JetBrains Mono",
          "Fira Code",
          "SFMono-Regular",
          "Menlo",
          "Consolas",
          "Liberation Mono",
          "monospace",
        ],
      },
    },
  },
  plugins: [],
} satisfies Config;
