// 集合仓库：集合树数据与树操作
import { defineStore } from "pinia";
import { ref } from "vue";
import {
  读取集合,
  集合新建文件夹,
  集合新建请求,
  集合重命名,
  集合删除,
  集合导出,
  集合导入,
} from "../lib/tauri";
import type { 集合文件 } from "../lib/types";
import { 使用请求仓库 } from "./请求";

export const 使用集合仓库 = defineStore("集合", () => {
  /// 集合树文件
  const 集合文件 = ref<集合文件>({
    schema_version: 1,
    工作区标识: "个人",
    树: [],
  });

  /// 加载集合树
  async function 加载() {
    集合文件.value = await 读取集合();
  }

  /// 新建文件夹
  async function 新建文件夹(父id: string, 名称: string) {
    await 集合新建文件夹(父id, 名称);
    await 加载();
  }

  /// 新建请求条目：保存当前编辑中的请求
  async function 新建请求条目(父id: string, 名称: string) {
    const 请求仓库 = 使用请求仓库();
    await 集合新建请求(父id, 名称, 请求仓库.当前请求);
    await 加载();
  }

  /// 重命名
  async function 重命名(节点id: string, 名称: string) {
    await 集合重命名(节点id, 名称);
    await 加载();
  }

  /// 删除
  async function 删除(节点id: string) {
    await 集合删除(节点id);
    await 加载();
  }

  /// 导出 JSON 文本
  async function 导出(): Promise<string> {
    return await 集合导出();
  }

  /// 导入 JSON（替换当前树）
  async function 导入(文本: string) {
    await 集合导入(文本);
    await 加载();
  }

  return {
    集合文件,
    加载,
    新建文件夹,
    新建请求条目,
    重命名,
    删除,
    导出,
    导入,
  };
});

export type 集合仓库 = ReturnType<typeof 使用集合仓库>;
