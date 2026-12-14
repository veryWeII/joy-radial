import { reactive } from 'vue';

const iconCache = reactive<Record<string, string>>({});
const inFlight = new Map<string, Promise<string | null>>();
const failedSet = new Set<string>();

/**
 * 同步读取响应式图标 Data URL 缓存；若未缓存且未失败，则在后台触发一次加载。
 */
export function getIconFileDataUrl(filename: string): string | null {
  if (!filename) return null;
  const cached = iconCache[filename];
  if (cached) return cached;
  if (!failedSet.has(filename) && !inFlight.has(filename)) {
    void ensureIconFileLoaded(filename);
  }
  return null;
}

/**
 * 将已知的本地图标文件名与 Data URL 写入响应式缓存，并清除失败标记。
 */
export function primeIconFileCache(filename: string, dataUrl: string): void {
  if (!filename || !dataUrl) return;
  failedSet.delete(filename);
  iconCache[filename] = dataUrl;
}

/**
 * 异步确保指定图标文件加载到内存缓存，合并并发请求并记录失败状态避免重复 IPC 调用。
 */
export async function ensureIconFileLoaded(filename: string): Promise<string | null> {
  if (!filename) return null;

  const cached = iconCache[filename];
  if (cached) return cached;

  if (failedSet.has(filename)) return null;

  const pending = inFlight.get(filename);
  if (pending) return pending;

  const loader = typeof window !== 'undefined' ? window.electronAPI?.loadIconDataUrl : undefined;
  if (!loader) return null;

  const task = loader(filename)
    .then((dataUrl) => {
      if (typeof dataUrl === 'string' && dataUrl.length > 0) {
        iconCache[filename] = dataUrl;
        failedSet.delete(filename);
        return dataUrl;
      }
      failedSet.add(filename);
      return null;
    })
    .catch(() => {
      failedSet.add(filename);
      return null;
    })
    .finally(() => {
      inFlight.delete(filename);
    });

  inFlight.set(filename, task);
  return task;
}
