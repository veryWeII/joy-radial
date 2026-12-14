export interface ShortcutKeyEntry {
  vk: number;
  label: string;
  keywords: string[];
}

export interface ShortcutKeyGroup {
  id: string;
  label: string;
  collapsedByDefault?: boolean;
  keys: ShortcutKeyEntry[];
}

export const MODIFIER_VKS = [17, 16, 18, 91] as const;

export const VK_LABELS: Record<number, string> = {
  // 修饰键
  17: 'Ctrl',
  16: 'Shift',
  18: 'Alt',
  91: 'Win',
  92: 'RWin',
  160: 'LShift',
  161: 'RShift',
  162: 'LCtrl',
  163: 'RCtrl',
  164: 'LAlt',
  165: 'RAlt',

  // 导航与编辑 / 系统键
  8: 'Backspace',
  9: 'Tab',
  12: 'Clear',
  13: 'Enter',
  19: 'Pause',
  20: 'CapsLock',
  27: 'Esc',
  32: 'Space',
  33: 'PageUp',
  34: 'PageDown',
  35: 'End',
  36: 'Home',
  37: 'Left',
  38: 'Up',
  39: 'Right',
  40: 'Down',
  44: 'PrintScreen',
  45: 'Insert',
  46: 'Delete',
  93: 'Menu',
  144: 'NumLock',
  145: 'ScrollLock',

  // 主键盘数字 0-9
  48: '0',
  49: '1',
  50: '2',
  51: '3',
  52: '4',
  53: '5',
  54: '6',
  55: '7',
  56: '8',
  57: '9',

  // 字母 A-Z
  65: 'A',
  66: 'B',
  67: 'C',
  68: 'D',
  69: 'E',
  70: 'F',
  71: 'G',
  72: 'H',
  73: 'I',
  74: 'J',
  75: 'K',
  76: 'L',
  77: 'M',
  78: 'N',
  79: 'O',
  80: 'P',
  81: 'Q',
  82: 'R',
  83: 'S',
  84: 'T',
  85: 'U',
  86: 'V',
  87: 'W',
  88: 'X',
  89: 'Y',
  90: 'Z',

  // 小键盘 0-9 及运算符
  96: 'Num0',
  97: 'Num1',
  98: 'Num2',
  99: 'Num3',
  100: 'Num4',
  101: 'Num5',
  102: 'Num6',
  103: 'Num7',
  104: 'Num8',
  105: 'Num9',
  106: 'Num*',
  107: 'Num+',
  108: 'NumEnter',
  109: 'Num-',
  110: 'Num.',
  111: 'Num/',

  // 功能键 F1-F24
  112: 'F1',
  113: 'F2',
  114: 'F3',
  115: 'F4',
  116: 'F5',
  117: 'F6',
  118: 'F7',
  119: 'F8',
  120: 'F9',
  121: 'F10',
  122: 'F11',
  123: 'F12',
  124: 'F13',
  125: 'F14',
  126: 'F15',
  127: 'F16',
  128: 'F17',
  129: 'F18',
  130: 'F19',
  131: 'F20',
  132: 'F21',
  133: 'F22',
  134: 'F23',
  135: 'F24',

  // 媒体与音量键
  173: 'Mute',
  174: 'Vol-',
  175: 'Vol+',
  176: 'Next',
  177: 'Prev',
  178: 'Stop',
  179: 'Play/Pause',

  // OEM 符号键
  186: ';',
  187: '=',
  188: ',',
  189: '-',
  190: '.',
  191: '/',
  192: '`',
  219: '[',
  220: '\\',
  221: ']',
  222: "'",
};

/**
 * 将 Windows 虚拟键码格式化为可读键名。
 */
export function formatVkCode(code: number): string {
  return VK_LABELS[code] ?? `VK(${code})`;
}

/**
 * 对快捷键虚拟键码数组去重，并将修饰键按 Ctrl -> Shift -> Alt -> Win 顺序排前，其余键保持相对顺序。
 */
export function normalizeShortcutOrder(codes: number[]): number[] {
  const deduped: number[] = [];
  const seen = new Set<number>();
  for (const code of codes) {
    if (!Number.isFinite(code) || seen.has(code)) continue;
    seen.add(code);
    deduped.push(code);
  }

  const modifierPriority = new Map<number, number>(
    MODIFIER_VKS.map((vk, index) => [vk, index]),
  );
  const modifiers: number[] = [];
  const others: number[] = [];

  for (const code of deduped) {
    if (modifierPriority.has(code)) {
      modifiers.push(code);
    } else {
      others.push(code);
    }
  }

  modifiers.sort((a, b) => (modifierPriority.get(a) ?? 0) - (modifierPriority.get(b) ?? 0));
  return [...modifiers, ...others];
}

/**
 * 将虚拟键码数组格式化为组合快捷键文本，空数组返回“未设置快捷键”。
 */
export function formatShortcut(codes?: number[]): string {
  if (!codes || codes.length === 0) return '未设置快捷键';
  const normalized = normalizeShortcutOrder(codes);
  if (normalized.length === 0) return '未设置快捷键';
  return normalized.map(formatVkCode).join(' + ');
}

export interface ShortcutActionRef {
  wheelName: string;
  segmentLabel: string;
  actionName: string;
  shortcut: number[];
}

export type ShortcutConflictLevel = 'danger' | 'warning' | 'info';

export interface ShortcutConflictItem {
  kind: 'self-hotkey' | 'os-reserved' | 'duplicate';
  level: ShortcutConflictLevel;
  message: string;
}

function arraysEqual(a: number[], b: number[]): boolean {
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i += 1) {
    if (a[i] !== b[i]) return false;
  }
  return true;
}

/**
 * 检查快捷键虚拟键码组合是否存在软件自身热键冲突、Windows 保留键冲突或跨动作重复。
 */
export function checkShortcutConflicts(
  codes?: number[],
  otherActions: ShortcutActionRef[] = [],
): ShortcutConflictItem[] {
  const normalized = normalizeShortcutOrder(codes ?? []);
  if (normalized.length === 0) return [];

  const conflicts: ShortcutConflictItem[] = [];

  // 规则 1：本软件全局唤起/开关热键冲突（单独 ` 或 Ctrl + `）
  if (arraysEqual(normalized, [192]) || arraysEqual(normalized, [17, 192])) {
    conflicts.push({
      kind: 'self-hotkey',
      level: 'danger',
      message: '与本软件全局唤起/开关热键冲突，模拟按键时可能被自身钩子拦截或触发切换',
    });
  }

  // 规则 2：Windows 内核级保留组合键（Ctrl + Alt + Delete 或 Win + L）
  if (
    arraysEqual(normalized, [17, 18, 46]) ||
    arraysEqual(normalized, [91, 76]) ||
    arraysEqual(normalized, [92, 76])
  ) {
    conflicts.push({
      kind: 'os-reserved',
      level: 'warning',
      message: '属于 Windows 内核级保留组合键，模拟按键通常无法直接触发',
    });
  }

  // 规则 3：跨动作重复检查
  const matches = otherActions.filter((item) =>
    arraysEqual(normalizeShortcutOrder(item.shortcut), normalized),
  );
  if (matches.length > 0) {
    const formatted = matches
      .slice(0, 3)
      .map(
        (x) =>
          `${x.wheelName || '未命名轮盘'} / ${x.segmentLabel || '未命名扇区'} - ${x.actionName || '未命名动作'}`,
      )
      .join('、');
    const summary = matches.length > 3 ? `${formatted} 等 ${matches.length} 处` : formatted;
    conflicts.push({
      kind: 'duplicate',
      level: 'warning',
      message: `与已有动作快捷键重复：${summary}（仍可保存）`,
    });
  }

  return conflicts;
}

function buildRangeKeys(
  start: number,
  end: number,
  extraKeywords: (vk: number, label: string) => string[],
): ShortcutKeyEntry[] {
  const result: ShortcutKeyEntry[] = [];
  for (let vk = start; vk <= end; vk += 1) {
    const label = formatVkCode(vk);
    result.push({
      vk,
      label,
      keywords: [label.toLowerCase(), String(vk), ...extraKeywords(vk, label)],
    });
  }
  return result;
}

export const SHORTCUT_KEY_GROUPS: ShortcutKeyGroup[] = [
  {
    id: 'modifiers',
    label: '修饰键',
    collapsedByDefault: false,
    keys: [
      { vk: 17, label: 'Ctrl', keywords: ['ctrl', 'control', '控制', '17'] },
      { vk: 16, label: 'Shift', keywords: ['shift', '上档', '16'] },
      { vk: 18, label: 'Alt', keywords: ['alt', 'menu', '切换', '18'] },
      { vk: 91, label: 'Win', keywords: ['win', 'windows', 'super', 'meta', '徽标', '91'] },
    ],
  },
  {
    id: 'navigation-editing',
    label: '常用与导航编辑键',
    collapsedByDefault: false,
    keys: [
      { vk: 13, label: 'Enter', keywords: ['enter', 'return', '回车', '确认', '13'] },
      { vk: 32, label: 'Space', keywords: ['space', '空格', '32'] },
      { vk: 9, label: 'Tab', keywords: ['tab', '制表', '缩进', '9'] },
      { vk: 27, label: 'Esc', keywords: ['esc', 'escape', '退出', '取消', '27'] },
      { vk: 8, label: 'Backspace', keywords: ['backspace', 'back', '退格', '删除', '8'] },
      { vk: 46, label: 'Delete', keywords: ['delete', 'del', '删除', '46'] },
      { vk: 45, label: 'Insert', keywords: ['insert', 'ins', '插入', '45'] },
      { vk: 36, label: 'Home', keywords: ['home', '行首', '36'] },
      { vk: 35, label: 'End', keywords: ['end', '行尾', '35'] },
      { vk: 33, label: 'PageUp', keywords: ['pageup', 'pgup', '上一页', '33'] },
      { vk: 34, label: 'PageDown', keywords: ['pagedown', 'pgdn', '下一页', '34'] },
      { vk: 38, label: 'Up', keywords: ['up', 'arrow', '上', '方向键', '38'] },
      { vk: 40, label: 'Down', keywords: ['down', 'arrow', '下', '方向键', '40'] },
      { vk: 37, label: 'Left', keywords: ['left', 'arrow', '左', '方向键', '37'] },
      { vk: 39, label: 'Right', keywords: ['right', 'arrow', '右', '方向键', '39'] },
      { vk: 44, label: 'PrintScreen', keywords: ['printscreen', 'prtsc', '截图', '截屏', '44'] },
      { vk: 19, label: 'Pause', keywords: ['pause', 'break', '暂停', '19'] },
      { vk: 20, label: 'CapsLock', keywords: ['capslock', 'caps', '大写锁定', '20'] },
      { vk: 93, label: 'Menu', keywords: ['menu', 'apps', '右键菜单', '上下文', '93'] },
    ],
  },
  {
    id: 'letters',
    label: '字母键 A-Z',
    collapsedByDefault: false,
    keys: buildRangeKeys(65, 90, (_vk, label) => ['letter', '字母', label]),
  },
  {
    id: 'digits',
    label: '数字键 0-9',
    collapsedByDefault: false,
    keys: buildRangeKeys(48, 57, (_vk, label) => ['digit', 'number', '数字', label]),
  },
  {
    id: 'function-primary',
    label: '功能键 F1-F12',
    collapsedByDefault: false,
    keys: buildRangeKeys(112, 123, () => ['function', 'fn', '功能键']),
  },
  {
    id: 'function-extended',
    label: '扩展功能键 F13-F24',
    collapsedByDefault: true,
    keys: buildRangeKeys(124, 135, () => ['function', 'fn', '扩展功能键']),
  },
  {
    id: 'oem',
    label: '标点与符号键',
    collapsedByDefault: true,
    keys: [
      { vk: 186, label: ';', keywords: [';', 'semicolon', '分号', '186'] },
      { vk: 187, label: '=', keywords: ['=', 'plus', 'equal', '等号', '加号', '187'] },
      { vk: 188, label: ',', keywords: [',', 'comma', '逗号', '188'] },
      { vk: 189, label: '-', keywords: ['-', 'minus', 'dash', '减号', '横杠', '189'] },
      { vk: 190, label: '.', keywords: ['.', 'period', 'dot', '句号', '点', '190'] },
      { vk: 191, label: '/', keywords: ['/', 'slash', '斜杠', '191'] },
      { vk: 192, label: '`', keywords: ['`', 'tilde', 'backtick', '波浪号', '反引号', '192'] },
      { vk: 219, label: '[', keywords: ['[', 'bracket', '左方括号', '219'] },
      { vk: 220, label: '\\', keywords: ['\\', 'backslash', '反斜杠', '220'] },
      { vk: 221, label: ']', keywords: [']', 'bracket', '右方括号', '221'] },
      { vk: 222, label: "'", keywords: ["'", 'quote', '单引号', '222'] },
    ],
  },
  {
    id: 'numpad',
    label: '小键盘',
    collapsedByDefault: true,
    keys: [
      ...buildRangeKeys(96, 105, (vk) => ['numpad', '小键盘', String(vk - 96)]),
      { vk: 106, label: 'Num*', keywords: ['numpad', 'multiply', '乘', '*', '小键盘', '106'] },
      { vk: 107, label: 'Num+', keywords: ['numpad', 'add', 'plus', '加', '+', '小键盘', '107'] },
      { vk: 109, label: 'Num-', keywords: ['numpad', 'subtract', 'minus', '减', '-', '小键盘', '109'] },
      { vk: 110, label: 'Num.', keywords: ['numpad', 'decimal', 'dot', '小数点', '.', '小键盘', '110'] },
      { vk: 111, label: 'Num/', keywords: ['numpad', 'divide', '除', '/', '小键盘', '111'] },
      { vk: 144, label: 'NumLock', keywords: ['numlock', '数字锁定', '小键盘', '144'] },
    ],
  },
  {
    id: 'media',
    label: '媒体与音量键',
    collapsedByDefault: true,
    keys: [
      { vk: 173, label: 'Mute', keywords: ['mute', 'volume', '静音', '媒体', '173'] },
      { vk: 174, label: 'Vol-', keywords: ['volume', 'down', '音量减', '减小音量', '媒体', '174'] },
      { vk: 175, label: 'Vol+', keywords: ['volume', 'up', '音量加', '增大音量', '媒体', '175'] },
      { vk: 176, label: 'Next', keywords: ['next', 'track', '下一曲', '下一首', '媒体', '176'] },
      { vk: 177, label: 'Prev', keywords: ['prev', 'previous', 'track', '上一曲', '上一首', '媒体', '177'] },
      { vk: 178, label: 'Stop', keywords: ['stop', 'media', '停止播放', '媒体', '178'] },
      { vk: 179, label: 'Play/Pause', keywords: ['play', 'pause', '播放', '暂停', '媒体', '179'] },
    ],
  },
];
