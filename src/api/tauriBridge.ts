import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { IElectronAPI } from '../electron-api';
import type {
  AppConfig,
  CachedIconItem,
  ConfigUpdatedPayload,
  ImportedIconResult,
  PathSelectionMode,
  RadialBackend,
  SaveConfigOptions,
  StartMenuApp,
} from '../types';

const joystickCallbacks = new Set<(event: unknown) => void>();
const resetCallbacks = new Set<(payload?: { targetWheelKind?: string; quickCycle?: boolean }) => void>();
const cycleWheelCallbacks = new Set<() => void>();
const configUpdatedCallbacks = new Set<(payload: ConfigUpdatedPayload) => void>();
let hasLoggedJoystickReceipt = false;

if (typeof window !== 'undefined') {
  void listen<unknown>('joystick-event', (event) => {
    const payload = event.payload;
    if (payload && typeof payload === 'object' && 'type' in payload && payload.type === 'joystickmove' && !hasLoggedJoystickReceipt) {
      hasLoggedJoystickReceipt = true;
      const dx = 'dx' in payload ? String(payload.dx) : '0';
      const dy = 'dy' in payload ? String(payload.dy) : '0';
      void invoke('log_message', { level: 'INFO', message: `TauriBridge received first joystickmove: dx=${dx}, dy=${dy}` });
    }
    for (const cb of joystickCallbacks) {
      cb(payload);
    }
  }).then(() => {
    void invoke('log_message', { level: 'INFO', message: 'TauriBridge subscribed to joystick-event' });
  }).catch((error: unknown) => {
    const message = error instanceof Error ? error.message : String(error);
    void invoke('log_message', { level: 'ERROR', message: `TauriBridge joystick-event subscription failed: ${message}` });
  });

  void listen<{ targetWheelKind?: string; quickCycle?: boolean }>('joystick-reset', (event) => {
    hasLoggedJoystickReceipt = false;
    for (const cb of resetCallbacks) {
      cb(event.payload);
    }
  });

  void listen('cycle-wheel', () => {
    for (const cb of cycleWheelCallbacks) {
      cb();
    }
  });

  void listen<ConfigUpdatedPayload>('config-updated', (event) => {
    for (const cb of configUpdatedCallbacks) {
      cb(event.payload);
    }
  });
}

export const tauriAPI: IElectronAPI = {
  onJoystickEvent: (callback: (event: unknown) => void) => {
    joystickCallbacks.add(callback);
    return () => {
      joystickCallbacks.delete(callback);
    };
  },
  onReset: (callback: (payload?: { targetWheelKind?: string; quickCycle?: boolean }) => void) => {
    resetCallbacks.add(callback);
    return () => {
      resetCallbacks.delete(callback);
    };
  },
  onCycleWheel: (callback: () => void) => {
    cycleWheelCallbacks.add(callback);
    return () => {
      cycleWheelCallbacks.delete(callback);
    };
  },
  onConfigUpdated: (callback: (payload: ConfigUpdatedPayload) => void) => {
    configUpdatedCallbacks.add(callback);
    return () => {
      configUpdatedCallbacks.delete(callback);
    };
  },
  getConfig: async () => {
    return await invoke<AppConfig | null>('get_config');
  },
  getRuntimeStatus: async () => {
    return await invoke('get_runtime_status');
  },
  getNativeStatus: async () => {
    return { available: false, running: false, processIds: [], configDirectory: '', executablePath: null };
  },
  checkNativeMode: async () => {
    return { success: false, error: 'Native mode has been removed' };
  },
  getDebugLogPath: async () => {
    return await invoke('get_debug_log_path');
  },
  selectionChanged: (action: unknown | null) => {
    void invoke('selection_changed', { action });
  },
  writeDebugLog: (entry: unknown) => {
    void invoke('write_debug_log', { entry });
  },
  saveConfig: async (config: AppConfig, options?: SaveConfigOptions) => {
    return await invoke('save_config', { config, options });
  },
  previewConfig: (config: AppConfig) => {
    void invoke('preview_config', { config });
  },
  openConfigDirectory: async () => {
    return await invoke('open_config_directory');
  },
  restartAsAdmin: async () => {
    return await invoke('restart_as_admin');
  },
  setRadialBackend: async (_backend: RadialBackend) => {
    return { success: true };
  },
  startNativeMode: async () => {
    return { success: false, error: 'Native mode has been removed' };
  },
  stopNativeMode: async () => {
    return { success: true };
  },
  selectPath: async (mode?: PathSelectionMode) => {
    return await invoke('select_path', { mode });
  },
  importIconFile: async () => {
    return await invoke<ImportedIconResult | null>('import_icon_file');
  },
  extractAppIcon: async (path: string) => {
    return await invoke<ImportedIconResult>('extract_app_icon', { path });
  },
  previewAppIcon: async (path: string) => {
    return await invoke<string>('preview_app_icon', { path });
  },
  loadIconDataUrl: async (filename: string) => {
    return await invoke<string>('load_icon_data_url', { filename });
  },
  listCachedIcons: async () => {
    return await invoke<CachedIconItem[]>('list_cached_icons');
  },
  scanStartMenuApps: async () => {
    return await invoke<StartMenuApp[]>('scan_start_menu_apps');
  },
  logMessage: async (level: string, message: string) => {
    return await invoke('log_message', { level, message });
  },
  getLogs: async () => {
    return await invoke<string>('get_logs');
  },
  clearLogs: async () => {
    return await invoke('clear_logs');
  },
};

// Initialize window.electronAPI alias for full Vue compatibility
if (typeof window !== 'undefined') {
  Object.defineProperty(window, 'electronAPI', {
    value: tauriAPI,
    writable: false,
    configurable: true,
  });
}
