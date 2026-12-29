/// <reference types="vite/client" />

declare module "*.vue" {
  import type { DefineComponent } from "vue";
  const 组件: DefineComponent<{}, {}, any>;
  export default 组件;
}
