// 集合仓库：集合树数据与树操作
import { defineStore } from "pinia";
import { ref } from "vue";
import {
  读取集合,
  集合新建文件夹,
  集合保存请求,
  集合重命名,
  集合删除,
  集合导出,
  集合导入,
} from "../lib/tauri";
import type { 集合文件, 集合节点 } from "../lib/types";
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

  /// 保存请求条目：目标路径下同名则覆盖，否则新建；返回节点 ID
  async function 保存请求条目(父id: string, 名称: string) {
    const 请求仓库 = 使用请求仓库();
    const 新id = await 集合保存请求(父id, 名称, 请求仓库.当前请求);
    await 加载();
    请求仓库.设置来源({ 节点id: 新id, 名称, 父id });
    await 请求仓库.设置当前配置路径(查找节点路径(新id));
    return 新id;
  }

  /// 查找请求节点当前名称与父文件夹 ID
  function 查找节点信息(节点id: string) {
    return 查找节点位置(集合文件.value.树, 节点id);
  }

  /// 查找请求节点在集合树中的完整路径（如 /文件夹/节点名；未找到返回 null）
  function 查找节点路径(节点id: string): string | null {
    return 查找路径(集合文件.value.树, 节点id, []);
  }

  /// 若当前请求关联配置仍存在则刷新标题路径；节点被删除时清除来源与路径
  async function 刷新当前配置标题() {
    const 请求仓库 = 使用请求仓库();
    const 来源 = 请求仓库.当前来源;
    if (!来源) return;
    const 路径 = 查找节点路径(来源.节点id);
    if (路径) {
      await 请求仓库.设置当前配置路径(路径);
    } else {
      请求仓库.设置来源(null);
      await 请求仓库.设置当前配置路径(null);
    }
  }

  /// 重命名
  async function 重命名(节点id: string, 名称: string) {
    await 集合重命名(节点id, 名称);
    await 加载();
    await 刷新当前配置标题();
  }

  /// 删除
  async function 删除(节点id: string) {
    await 集合删除(节点id);
    await 加载();
    await 刷新当前配置标题();
  }

  /// 导出 JSON 文本
  async function 导出(): Promise<string> {
    return await 集合导出();
  }

  /// 导入 JSON（替换当前树）
  async function 导入(文本: string) {
    await 集合导入(文本);
    await 加载();
    await 刷新当前配置标题();
  }

  return {
    集合文件,
    加载,
    新建文件夹,
    保存请求条目,
    查找节点信息,
    查找节点路径,
    重命名,
    删除,
    导出,
    导入,
  };
});

export type 集合仓库 = ReturnType<typeof 使用集合仓库>;

/// 在集合树中递归查找请求节点及其父文件夹 ID（未找到返回 null）
function 查找节点位置(
  树: 集合节点[],
  节点id: string,
  父id = "",
): { 名称: string; 父id: string } | null {
  for (const 节点 of 树) {
    if ("子节点" in 节点) {
      const 找到 = 查找节点位置(节点.子节点, 节点id, 节点.id);
      if (找到) return 找到;
    } else if (节点.id === 节点id) {
      return { 名称: 节点.名称, 父id };
    }
  }
  return null;
}

/// 递归查找请求节点完整路径：前缀记录沿途文件夹名称
function 查找路径(
  树: 集合节点[],
  节点id: string,
  前缀: string[],
): string | null {
  for (const 节点 of 树) {
    if ("子节点" in 节点) {
      const 找到 = 查找路径(节点.子节点, 节点id, [...前缀, 节点.名称]);
      if (找到) return 找到;
    } else if (节点.id === 节点id) {
      return "/" + [...前缀, 节点.名称].join("/");
    }
  }
  return null;
}
