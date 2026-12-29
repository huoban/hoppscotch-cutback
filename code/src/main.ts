// ApiDebug 前端入口
// 功能：创建 Vue 应用，挂载 Pinia
import { createApp } from "vue";
import { createPinia } from "pinia";

import App from "./App.vue";
import "./style.css";

const 应用 = createApp(App);
应用.use(createPinia());
应用.mount("#app");
