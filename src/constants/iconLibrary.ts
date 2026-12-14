import type { Component } from 'vue';
import {
  AlarmClock,
  AppWindow,
  Archive,
  ArrowDown,
  ArrowLeft,
  ArrowRight,
  ArrowUp,
  AtSign,
  BatteryCharging,
  Bell,
  Binary,
  Bluetooth,
  Bold,
  Bookmark,
  Bot,
  Braces,
  Brackets,
  Bug,
  Calendar,
  Camera,
  Check,
  CircleCheck,
  CircleQuestionMark,
  CircleX,
  Clipboard,
  ClipboardCopy,
  ClipboardList,
  ClipboardPaste,
  Clock,
  Cloud,
  Code,
  CodeXml,
  Columns2,
  Command,
  Compass,
  Copy,
  Cpu,
  Crop,
  Database,
  Download,
  Eraser,
  Expand,
  ExternalLink,
  Eye,
  EyeOff,
  FastForward,
  File,
  FileArchive,
  FileBraces,
  FileCode,
  FileImage,
  FileMusic,
  FilePlus,
  FileSearch,
  FileText,
  FileVideoCamera,
  Film,
  Flag,
  Flame,
  Folder,
  FolderOpen,
  FolderPlus,
  FolderSearch,
  FolderSync,
  Gauge,
  GitBranch,
  GitCommitHorizontal,
  GitMerge,
  GitPullRequest,
  Globe,
  HardDrive,
  Hash,
  Headphones,
  Heart,
  Highlighter,
  House,
  Image,
  Inbox,
  Info,
  Italic,
  Key,
  Keyboard,
  Laptop,
  Layers,
  LayoutDashboard,
  LayoutGrid,
  Lightbulb,
  Link,
  List,
  ListChecks,
  Lock,
  LockOpen,
  Mail,
  MapPin,
  Maximize2,
  MessageSquare,
  Mic,
  MicOff,
  Minimize2,
  Monitor,
  Moon,
  Mouse,
  Move,
  Music,
  Package,
  Palette,
  PanelLeft,
  PanelRight,
  Paperclip,
  Pause,
  Pencil,
  Phone,
  PictureInPicture2,
  Pin,
  Play,
  Plus,
  Power,
  Printer,
  Redo2,
  RefreshCw,
  Regex,
  Repeat,
  Rewind,
  Rocket,
  RotateCw,
  Save,
  Scissors,
  Search,
  Send,
  Server,
  Settings,
  Share2,
  Shield,
  ShieldCheck,
  Shrink,
  Shuffle,
  SkipBack,
  SkipForward,
  SlidersHorizontal,
  Sparkles,
  Split,
  Square,
  SquarePen,
  SquareStack,
  SquareTerminal,
  Star,
  Sun,
  Tag,
  Target,
  Terminal,
  TextCursorInput,
  Timer,
  Trash2,
  TriangleAlert,
  Type,
  Underline,
  Undo2,
  Upload,
  Usb,
  User,
  Users,
  Video,
  Volume1,
  Volume2,
  VolumeX,
  WandSparkles,
  Webhook,
  Wifi,
  Workflow,
  Wrench,
  X,
  Zap,
} from '@lucide/vue';

export interface IconCategory {
  id: string;
  label: string;
}

export interface LucideIconEntry {
  id: string;
  label: string;
  category: string;
  keywords: string[];
  component: Component;
}

export interface BrandColoredPath {
  d: string;
  fill: string;
}

export interface BrandIconEntry {
  id: string;
  label: string;
  keywords: string[];
  paths: string[];
  brandColor: string;
  coloredPaths?: BrandColoredPath[];
}

export interface EmojiIconEntry {
  char: string;
  label: string;
  category: string;
  keywords: string[];
}

export type ParsedIcon =
  | { kind: 'lucide'; id: string; component: Component; colorMode: 'theme' | 'custom'; customColor?: string }
  | { kind: 'brand'; id: string; brand: BrandIconEntry; colorMode: 'theme' | 'brand' | 'custom'; customColor?: string }
  | { kind: 'iconfile'; filename: string }
  | { kind: 'text'; text: string };

export const LUCIDE_CATEGORY_COLORS: Record<string, string> = {
  general: '#2563eb',
  edit: '#4f46e5',
  window: '#0891b2',
  file: '#d97706',
  media: '#e11d48',
  dev: '#16a34a',
  system: '#7c3aed',
  symbol: '#ea580c',
};

export const ICON_COLOR_PRESETS: Array<{ label: string; hex: string }> = [
  { label: '主题蓝', hex: '#2563eb' },
  { label: '青色', hex: '#0891b2' },
  { label: '翠绿', hex: '#16a34a' },
  { label: '琥珀', hex: '#d97706' },
  { label: '橙红', hex: '#ea580c' },
  { label: '玫红', hex: '#e11d48' },
  { label: '紫色', hex: '#7c3aed' },
  { label: '粉色', hex: '#ec4899' },
  { label: '石板灰', hex: '#334155' },
  { label: '纯白', hex: '#ffffff' },
];

export const LUCIDE_CATEGORIES: IconCategory[] = [
  { id: 'all', label: '全部' },
  { id: 'general', label: '通用' },
  { id: 'edit', label: '编辑' },
  { id: 'window', label: '窗口' },
  { id: 'file', label: '文件' },
  { id: 'media', label: '媒体' },
  { id: 'dev', label: '开发' },
  { id: 'system', label: '系统' },
  { id: 'symbol', label: '符号' },
];

export const LUCIDE_ICONS: LucideIconEntry[] = [
  // 通用 general (24)
  { id: 'house', label: '主页', category: 'general', keywords: ['home', 'house', '主页', '首页'], component: House },
  { id: 'search', label: '搜索', category: 'general', keywords: ['search', 'find', '搜索', '查找'], component: Search },
  { id: 'star', label: '星标', category: 'general', keywords: ['star', 'favorite', '收藏', '星标'], component: Star },
  { id: 'heart', label: '喜欢', category: 'general', keywords: ['heart', 'like', '喜欢', '爱心'], component: Heart },
  { id: 'bookmark', label: '书签', category: 'general', keywords: ['bookmark', '书签', '收藏夹'], component: Bookmark },
  { id: 'bell', label: '通知', category: 'general', keywords: ['bell', 'notify', '通知', '提醒'], component: Bell },
  { id: 'calendar', label: '日历', category: 'general', keywords: ['calendar', 'date', '日历', '日程'], component: Calendar },
  { id: 'clock', label: '时钟', category: 'general', keywords: ['clock', 'time', '时钟', '时间'], component: Clock },
  { id: 'alarm-clock', label: '闹钟', category: 'general', keywords: ['alarm', '闹钟', '定时'], component: AlarmClock },
  { id: 'timer', label: '计时器', category: 'general', keywords: ['timer', 'stopwatch', '计时', '倒计时'], component: Timer },
  { id: 'compass', label: '指南针', category: 'general', keywords: ['compass', 'explore', '指南针', '发现'], component: Compass },
  { id: 'map-pin', label: '位置', category: 'general', keywords: ['map', 'location', '位置', '定位'], component: MapPin },
  { id: 'globe', label: '网页', category: 'general', keywords: ['globe', 'web', 'browser', '网页', '网络'], component: Globe },
  { id: 'mail', label: '邮件', category: 'general', keywords: ['mail', 'email', '邮件', '邮箱'], component: Mail },
  { id: 'send', label: '发送', category: 'general', keywords: ['send', 'paperplane', '发送', '提交'], component: Send },
  { id: 'message-square', label: '消息', category: 'general', keywords: ['message', 'chat', '消息', '聊天'], component: MessageSquare },
  { id: 'phone', label: '电话', category: 'general', keywords: ['phone', 'call', '电话', '通话'], component: Phone },
  { id: 'user', label: '用户', category: 'general', keywords: ['user', 'account', '用户', '个人'], component: User },
  { id: 'users', label: '团队', category: 'general', keywords: ['users', 'group', '团队', '群组'], component: Users },
  { id: 'tag', label: '标签', category: 'general', keywords: ['tag', 'label', '标签'], component: Tag },
  { id: 'pin', label: '置顶', category: 'general', keywords: ['pin', 'top', '置顶', '固定'], component: Pin },
  { id: 'flag', label: '标记', category: 'general', keywords: ['flag', 'mark', '标记', '旗帜'], component: Flag },
  { id: 'inbox', label: '收件箱', category: 'general', keywords: ['inbox', '收件箱', '收纳'], component: Inbox },
  { id: 'sparkles', label: '智能魔法', category: 'general', keywords: ['sparkles', 'ai', 'magic', '智能', '魔法'], component: Sparkles },

  // 编辑 edit (22)
  { id: 'copy', label: '复制', category: 'edit', keywords: ['copy', 'duplicate', '复制', '拷贝'], component: Copy },
  { id: 'clipboard', label: '剪贴板', category: 'edit', keywords: ['clipboard', '剪贴板'], component: Clipboard },
  { id: 'clipboard-copy', label: '复制到剪贴板', category: 'edit', keywords: ['clipboard', 'copy', '复制', '剪贴板'], component: ClipboardCopy },
  { id: 'clipboard-paste', label: '粘贴', category: 'edit', keywords: ['clipboard', 'paste', '粘贴', '剪贴板'], component: ClipboardPaste },
  { id: 'clipboard-list', label: '剪贴板列表', category: 'edit', keywords: ['clipboard', 'list', '历史', '列表'], component: ClipboardList },
  { id: 'scissors', label: '剪切', category: 'edit', keywords: ['scissors', 'cut', '剪切', '裁剪'], component: Scissors },
  { id: 'pencil', label: '编辑', category: 'edit', keywords: ['pencil', 'edit', '编辑', '修改'], component: Pencil },
  { id: 'square-pen', label: '新建笔记', category: 'edit', keywords: ['pen', 'compose', '新建', '写作'], component: SquarePen },
  { id: 'eraser', label: '橡皮擦', category: 'edit', keywords: ['eraser', 'clear', '橡皮', '清除'], component: Eraser },
  { id: 'highlighter', label: '高亮批注', category: 'edit', keywords: ['highlighter', 'mark', '高亮', '批注'], component: Highlighter },
  { id: 'undo-2', label: '撤销', category: 'edit', keywords: ['undo', '撤销', '回退'], component: Undo2 },
  { id: 'redo-2', label: '重做', category: 'edit', keywords: ['redo', '重做', '恢复'], component: Redo2 },
  { id: 'trash-2', label: '删除', category: 'edit', keywords: ['trash', 'delete', '删除', '回收站'], component: Trash2 },
  { id: 'save', label: '保存', category: 'edit', keywords: ['save', 'floppy', '保存', '存储'], component: Save },
  { id: 'bold', label: '加粗', category: 'edit', keywords: ['bold', '加粗', '粗体'], component: Bold },
  { id: 'italic', label: '斜体', category: 'edit', keywords: ['italic', '斜体'], component: Italic },
  { id: 'underline', label: '下划线', category: 'edit', keywords: ['underline', '下划线'], component: Underline },
  { id: 'list', label: '列表', category: 'edit', keywords: ['list', 'bullet', '列表', '清单'], component: List },
  { id: 'list-checks', label: '待办清单', category: 'edit', keywords: ['todo', 'checks', '待办', '任务'], component: ListChecks },
  { id: 'type', label: '文本输入', category: 'edit', keywords: ['type', 'text', 'font', '文本', '字体'], component: Type },
  { id: 'text-cursor-input', label: '重命名', category: 'edit', keywords: ['rename', 'input', '重命名', '输入框'], component: TextCursorInput },
  { id: 'wand-sparkles', label: '一键美化', category: 'edit', keywords: ['wand', 'magic', '格式化', '美化'], component: WandSparkles },

  // 窗口 window (20)
  { id: 'app-window', label: '应用窗口', category: 'window', keywords: ['window', 'app', '窗口', '应用'], component: AppWindow },
  { id: 'layout-grid', label: '网格视图', category: 'window', keywords: ['grid', 'layout', '网格', '九宫格'], component: LayoutGrid },
  { id: 'layout-dashboard', label: '仪表盘', category: 'window', keywords: ['dashboard', 'layout', '面板', '工作台'], component: LayoutDashboard },
  { id: 'columns-2', label: '双栏分屏', category: 'window', keywords: ['columns', 'split', '分屏', '双栏'], component: Columns2 },
  { id: 'panel-left', label: '左侧栏', category: 'window', keywords: ['panel', 'sidebar', '侧边栏', '左侧'], component: PanelLeft },
  { id: 'panel-right', label: '右侧栏', category: 'window', keywords: ['panel', 'sidebar', '侧边栏', '右侧'], component: PanelRight },
  { id: 'maximize-2', label: '最大化', category: 'window', keywords: ['maximize', 'fullscreen', '最大化', '全屏'], component: Maximize2 },
  { id: 'minimize-2', label: '最小化', category: 'window', keywords: ['minimize', 'restore', '最小化', '收起'], component: Minimize2 },
  { id: 'expand', label: '展开', category: 'window', keywords: ['expand', 'fullscreen', '展开', '放大'], component: Expand },
  { id: 'shrink', label: '收缩', category: 'window', keywords: ['shrink', 'collapse', '收缩', '缩小'], component: Shrink },
  { id: 'move', label: '移动窗口', category: 'window', keywords: ['move', 'drag', '移动', '拖拽'], component: Move },
  { id: 'layers', label: '图层叠放', category: 'window', keywords: ['layers', 'stack', '图层', '叠放'], component: Layers },
  { id: 'picture-in-picture-2', label: '画中画', category: 'window', keywords: ['pip', 'floating', '画中画', '悬浮窗'], component: PictureInPicture2 },
  { id: 'split', label: '拆分视图', category: 'window', keywords: ['split', 'branch', '拆分', '分流'], component: Split },
  { id: 'square-stack', label: '多窗口切换', category: 'window', keywords: ['stack', 'windows', '切换', '多窗口'], component: SquareStack },
  { id: 'external-link', label: '外部打开', category: 'window', keywords: ['external', 'open', '外部打开', '新窗口'], component: ExternalLink },
  { id: 'eye', label: '显示', category: 'window', keywords: ['eye', 'show', 'visible', '显示', '预览'], component: Eye },
  { id: 'eye-off', label: '隐藏', category: 'window', keywords: ['eye', 'hide', 'hidden', '隐藏', '隐私'], component: EyeOff },
  { id: 'x', label: '关闭', category: 'window', keywords: ['close', 'exit', '关闭', '退出'], component: X },
  { id: 'plus', label: '新建', category: 'window', keywords: ['plus', 'add', 'new', '新建', '添加'], component: Plus },

  // 文件 file (22)
  { id: 'file', label: '文件', category: 'file', keywords: ['file', 'document', '文件', '文档'], component: File },
  { id: 'file-text', label: '文本文档', category: 'file', keywords: ['file', 'txt', 'markdown', '文本', '笔记'], component: FileText },
  { id: 'file-code', label: '代码文件', category: 'file', keywords: ['file', 'code', '脚本', '源码'], component: FileCode },
  { id: 'file-braces', label: 'JSON 配置', category: 'file', keywords: ['json', 'config', '配置', '数据结构'], component: FileBraces },
  { id: 'file-image', label: '图片文件', category: 'file', keywords: ['image', 'photo', '图片', '相片'], component: FileImage },
  { id: 'file-video-camera', label: '视频文件', category: 'file', keywords: ['video', 'movie', '视频', '影片'], component: FileVideoCamera },
  { id: 'file-music', label: '音频文件', category: 'file', keywords: ['audio', 'music', '音频', '音乐'], component: FileMusic },
  { id: 'file-archive', label: '压缩包', category: 'file', keywords: ['zip', 'archive', '压缩包', '归档'], component: FileArchive },
  { id: 'file-plus', label: '新建文件', category: 'file', keywords: ['new', 'file', '新建文件'], component: FilePlus },
  { id: 'file-search', label: '查找文件', category: 'file', keywords: ['search', 'file', '查找文件', '检索'], component: FileSearch },
  { id: 'folder', label: '文件夹', category: 'file', keywords: ['folder', 'directory', '文件夹', '目录'], component: Folder },
  { id: 'folder-open', label: '打开目录', category: 'file', keywords: ['folder', 'open', '打开文件夹'], component: FolderOpen },
  { id: 'folder-plus', label: '新建文件夹', category: 'file', keywords: ['folder', 'new', '新建文件夹'], component: FolderPlus },
  { id: 'folder-search', label: '搜索目录', category: 'file', keywords: ['folder', 'search', '搜索目录'], component: FolderSearch },
  { id: 'folder-sync', label: '同步目录', category: 'file', keywords: ['folder', 'sync', '同步', '云盘'], component: FolderSync },
  { id: 'download', label: '下载', category: 'file', keywords: ['download', 'save', '下载', '导出'], component: Download },
  { id: 'upload', label: '上传', category: 'file', keywords: ['upload', 'import', '上传', '导入'], component: Upload },
  { id: 'share-2', label: '分享', category: 'file', keywords: ['share', '分享', '转发'], component: Share2 },
  { id: 'link', label: '链接', category: 'file', keywords: ['link', 'url', '链接', '网址'], component: Link },
  { id: 'paperclip', label: '附件', category: 'file', keywords: ['attachment', 'paperclip', '附件', '别针'], component: Paperclip },
  { id: 'archive', label: '归档', category: 'file', keywords: ['archive', 'box', '归档', '存档'], component: Archive },
  { id: 'hard-drive', label: '磁盘存储', category: 'file', keywords: ['disk', 'drive', '磁盘', '硬盘'], component: HardDrive },

  // 媒体 media (22)
  { id: 'play', label: '播放', category: 'media', keywords: ['play', 'start', '播放', '开始'], component: Play },
  { id: 'pause', label: '暂停', category: 'media', keywords: ['pause', '暂停'], component: Pause },
  { id: 'square', label: '停止', category: 'media', keywords: ['stop', 'square', '停止'], component: Square },
  { id: 'skip-back', label: '上一曲', category: 'media', keywords: ['prev', 'previous', '上一曲', '后退'], component: SkipBack },
  { id: 'skip-forward', label: '下一曲', category: 'media', keywords: ['next', 'forward', '下一曲', '跳过'], component: SkipForward },
  { id: 'rewind', label: '快退', category: 'media', keywords: ['rewind', '快退', '倒带'], component: Rewind },
  { id: 'fast-forward', label: '快进', category: 'media', keywords: ['fast', 'forward', '快进'], component: FastForward },
  { id: 'repeat', label: '循环播放', category: 'media', keywords: ['repeat', 'loop', '循环'], component: Repeat },
  { id: 'shuffle', label: '随机播放', category: 'media', keywords: ['shuffle', 'random', '随机'], component: Shuffle },
  { id: 'volume-2', label: '音量加', category: 'media', keywords: ['volume', 'sound', '音量', '声音'], component: Volume2 },
  { id: 'volume-1', label: '低音量', category: 'media', keywords: ['volume', 'quiet', '小声', '音量'], component: Volume1 },
  { id: 'volume-x', label: '静音', category: 'media', keywords: ['mute', 'silent', '静音', '闭麦'], component: VolumeX },
  { id: 'mic', label: '麦克风', category: 'media', keywords: ['mic', 'microphone', '麦克风', '语音'], component: Mic },
  { id: 'mic-off', label: '关闭麦克风', category: 'media', keywords: ['mic', 'mute', '闭麦', '禁用麦克风'], component: MicOff },
  { id: 'headphones', label: '耳机', category: 'media', keywords: ['headphones', 'audio', '耳机', '听歌'], component: Headphones },
  { id: 'music', label: '音乐', category: 'media', keywords: ['music', 'song', '音乐', '歌曲'], component: Music },
  { id: 'image', label: '图片', category: 'media', keywords: ['image', 'picture', '图片', '相册'], component: Image },
  { id: 'camera', label: '截图拍照', category: 'media', keywords: ['camera', 'screenshot', '拍照', '截图'], component: Camera },
  { id: 'video', label: '录屏摄像', category: 'media', keywords: ['video', 'record', '录屏', '摄像'], component: Video },
  { id: 'film', label: '视频剪辑', category: 'media', keywords: ['film', 'movie', '影视', '剪辑'], component: Film },
  { id: 'crop', label: '区域截图', category: 'media', keywords: ['crop', 'snip', '裁剪', '区域截图'], component: Crop },
  { id: 'palette', label: '取色调色', category: 'media', keywords: ['palette', 'color', '调色板', '取色'], component: Palette },

  // 开发 dev (22)
  { id: 'terminal', label: '终端', category: 'dev', keywords: ['terminal', 'shell', 'cmd', '终端', '命令行'], component: Terminal },
  { id: 'square-terminal', label: '控制台', category: 'dev', keywords: ['console', 'powershell', '控制台', '终端'], component: SquareTerminal },
  { id: 'code', label: '代码', category: 'dev', keywords: ['code', 'dev', '代码', '开发'], component: Code },
  { id: 'code-xml', label: '前端标签', category: 'dev', keywords: ['html', 'xml', 'vue', '前端', '标签'], component: CodeXml },
  { id: 'braces', label: '对象括号', category: 'dev', keywords: ['braces', 'json', '对象', '花括号'], component: Braces },
  { id: 'brackets', label: '数组括号', category: 'dev', keywords: ['brackets', 'array', '数组', '方括号'], component: Brackets },
  { id: 'bug', label: '调试排错', category: 'dev', keywords: ['bug', 'debug', '调试', '排错'], component: Bug },
  { id: 'git-branch', label: 'Git 分支', category: 'dev', keywords: ['git', 'branch', '分支'], component: GitBranch },
  { id: 'git-commit-horizontal', label: 'Git 提交', category: 'dev', keywords: ['git', 'commit', '提交'], component: GitCommitHorizontal },
  { id: 'git-merge', label: 'Git 合并', category: 'dev', keywords: ['git', 'merge', '合并'], component: GitMerge },
  { id: 'git-pull-request', label: 'Pull Request', category: 'dev', keywords: ['git', 'pr', '拉取请求'], component: GitPullRequest },
  { id: 'database', label: '数据库', category: 'dev', keywords: ['database', 'sql', 'db', '数据库'], component: Database },
  { id: 'server', label: '服务器', category: 'dev', keywords: ['server', 'host', '服务器', '主机'], component: Server },
  { id: 'cloud', label: '云服务', category: 'dev', keywords: ['cloud', 'sync', '云服务', '云端'], component: Cloud },
  { id: 'cpu', label: '处理器', category: 'dev', keywords: ['cpu', 'chip', '处理器', '性能'], component: Cpu },
  { id: 'webhook', label: 'Webhook', category: 'dev', keywords: ['webhook', 'api', 'hook', '接口'], component: Webhook },
  { id: 'bot', label: 'AI 助手', category: 'dev', keywords: ['bot', 'ai', 'agent', '机器人', '助手'], component: Bot },
  { id: 'workflow', label: '自动化流', category: 'dev', keywords: ['workflow', 'flow', '工作流', '自动化'], component: Workflow },
  { id: 'binary', label: '二进制', category: 'dev', keywords: ['binary', 'hex', '二进制', '编码'], component: Binary },
  { id: 'regex', label: '正则表达式', category: 'dev', keywords: ['regex', 'pattern', '正则', '匹配'], component: Regex },
  { id: 'package', label: '软件包', category: 'dev', keywords: ['package', 'npm', 'box', '依赖包'], component: Package },
  { id: 'wrench', label: '工具箱', category: 'dev', keywords: ['wrench', 'tool', '扳手', '工具'], component: Wrench },

  // 系统 system (22)
  { id: 'settings', label: '设置', category: 'system', keywords: ['settings', 'gear', '设置', '偏好'], component: Settings },
  { id: 'sliders-horizontal', label: '参数调节', category: 'system', keywords: ['sliders', 'tune', '调节', '控制面板'], component: SlidersHorizontal },
  { id: 'power', label: '电源', category: 'system', keywords: ['power', 'shutdown', '电源', '关机'], component: Power },
  { id: 'rotate-cw', label: '重启刷新', category: 'system', keywords: ['restart', 'rotate', '重启', '旋转'], component: RotateCw },
  { id: 'refresh-cw', label: '同步刷新', category: 'system', keywords: ['refresh', 'reload', '刷新', '重载'], component: RefreshCw },
  { id: 'lock', label: '锁屏锁定', category: 'system', keywords: ['lock', 'sleep', '锁定', '锁屏'], component: Lock },
  { id: 'lock-open', label: '解锁', category: 'system', keywords: ['unlock', 'open', '解锁'], component: LockOpen },
  { id: 'shield', label: '安全防护', category: 'system', keywords: ['shield', 'security', '安全', '防火墙'], component: Shield },
  { id: 'shield-check', label: '安全验证', category: 'system', keywords: ['shield', 'verified', '验证', '管理员'], component: ShieldCheck },
  { id: 'key', label: '密钥密码', category: 'system', keywords: ['key', 'password', '密钥', '密码'], component: Key },
  { id: 'wifi', label: '无线网络', category: 'system', keywords: ['wifi', 'network', '网络', '代理'], component: Wifi },
  { id: 'bluetooth', label: '蓝牙', category: 'system', keywords: ['bluetooth', 'bt', '蓝牙'], component: Bluetooth },
  { id: 'battery-charging', label: '电池电源', category: 'system', keywords: ['battery', 'power', '电池', '充电'], component: BatteryCharging },
  { id: 'sun', label: '亮色模式', category: 'system', keywords: ['sun', 'light', 'brightness', '亮度', '浅色'], component: Sun },
  { id: 'moon', label: '深色休眠', category: 'system', keywords: ['moon', 'dark', 'sleep', '深色', '休眠'], component: Moon },
  { id: 'monitor', label: '显示器', category: 'system', keywords: ['monitor', 'screen', 'display', '显示器', '桌面'], component: Monitor },
  { id: 'laptop', label: '笔记本', category: 'system', keywords: ['laptop', 'pc', '电脑', '设备'], component: Laptop },
  { id: 'keyboard', label: '键盘快捷键', category: 'system', keywords: ['keyboard', 'shortcut', '键盘', '快捷键'], component: Keyboard },
  { id: 'mouse', label: '鼠标指针', category: 'system', keywords: ['mouse', 'cursor', '鼠标', '指针'], component: Mouse },
  { id: 'printer', label: '打印', category: 'system', keywords: ['printer', 'print', '打印', '打印机'], component: Printer },
  { id: 'usb', label: 'USB 设备', category: 'system', keywords: ['usb', 'drive', '外设', 'U盘'], component: Usb },
  { id: 'gauge', label: '性能监控', category: 'system', keywords: ['gauge', 'performance', '性能', '监控'], component: Gauge },

  // 符号 symbol (18)
  { id: 'zap', label: '闪电效率', category: 'symbol', keywords: ['zap', 'fast', 'quick', '闪电', '快捷'], component: Zap },
  { id: 'flame', label: '热门焦点', category: 'symbol', keywords: ['flame', 'fire', 'hot', '火焰', '热门'], component: Flame },
  { id: 'rocket', label: '快速启动', category: 'symbol', keywords: ['rocket', 'launch', '火箭', '启动'], component: Rocket },
  { id: 'lightbulb', label: '灵感提示', category: 'symbol', keywords: ['idea', 'tip', '灵感', '提示'], component: Lightbulb },
  { id: 'target', label: '目标聚焦', category: 'symbol', keywords: ['target', 'focus', '目标', '聚焦'], component: Target },
  { id: 'check', label: '确认完成', category: 'symbol', keywords: ['check', 'ok', 'done', '确认', '勾选'], component: Check },
  { id: 'circle-check', label: '成功状态', category: 'symbol', keywords: ['success', 'check', '成功', '完成'], component: CircleCheck },
  { id: 'circle-x', label: '取消错误', category: 'symbol', keywords: ['cancel', 'error', '取消', '错误'], component: CircleX },
  { id: 'triangle-alert', label: '警告提醒', category: 'symbol', keywords: ['warning', 'alert', '警告', '注意'], component: TriangleAlert },
  { id: 'info', label: '信息详情', category: 'symbol', keywords: ['info', 'about', '信息', '关于'], component: Info },
  { id: 'circle-question-mark', label: '帮助说明', category: 'symbol', keywords: ['help', 'question', '帮助', '文档'], component: CircleQuestionMark },
  { id: 'arrow-up', label: '向上', category: 'symbol', keywords: ['arrow', 'up', '向上', '顶部'], component: ArrowUp },
  { id: 'arrow-down', label: '向下', category: 'symbol', keywords: ['arrow', 'down', '向下', '底部'], component: ArrowDown },
  { id: 'arrow-left', label: '向左返回', category: 'symbol', keywords: ['arrow', 'left', 'back', '返回', '向左'], component: ArrowLeft },
  { id: 'arrow-right', label: '向右前进', category: 'symbol', keywords: ['arrow', 'right', 'next', '前进', '向右'], component: ArrowRight },
  { id: 'command', label: '命令键', category: 'symbol', keywords: ['command', 'cmd', '命令', '快捷键'], component: Command },
  { id: 'hash', label: '井号标签', category: 'symbol', keywords: ['hash', 'tag', '井号', '话题'], component: Hash },
  { id: 'at-sign', label: '提及 @', category: 'symbol', keywords: ['at', 'mention', '艾特', '邮箱'], component: AtSign },
];

export const LUCIDE_ICON_MAP: Record<string, Component> = Object.fromEntries(
  LUCIDE_ICONS.map((entry) => [entry.id, entry.component]),
);

const LUCIDE_ENTRY_MAP: Record<string, LucideIconEntry> = Object.fromEntries(
  LUCIDE_ICONS.map((entry) => [entry.id, entry]),
);

/**
 * 常用桌面软件品牌矢量图标（统一 viewBox="0 0 24 24"，支持随主题单色、官方品牌色及部分多色 coloredPaths 渲染）
 */
export const BRAND_ICONS: BrandIconEntry[] = [
  {
    id: 'qq',
    label: 'QQ',
    keywords: ['qq', 'tencent', '腾讯', '社交', '聊天'],
    brandColor: '#12B7F5',
    paths: [
      'M12 2.2c-3.55 0-5.85 2.55-5.85 6.05 0 .7.1 1.38.28 2.02-.95.88-2.08 2.38-2.38 3.92-.16.82.32 1.24.82.9.5-.34.92-.92 1.28-1.48.08 1.56.66 2.94 1.62 3.98-.88.34-1.56.92-1.56 1.66 0 .88 1.2 1.55 2.95 1.55 1.12 0 2.04-.26 2.84-.66.8.4 1.72.66 2.84.66 1.75 0 2.95-.67 2.95-1.55 0-.74-.68-1.32-1.56-1.66.96-1.04 1.54-2.42 1.62-3.98.36.56.78 1.14 1.28 1.48.5.34.98-.08.82-.9-.3-1.54-1.43-3.04-2.38-3.92.18-.64.28-1.32.28-2.02C17.85 4.75 15.55 2.2 12 2.2zm-1.85 4.45a.75.75 0 1 1 0 1.5.75.75 0 0 1 0-1.5zm3.7 0a.75.75 0 1 1 0 1.5.75.75 0 0 1 0-1.5zM12 9.1c1.38 0 2.45.45 2.45.95 0 .48-1.07.92-2.45.92s-2.45-.44-2.45-.92c0-.5 1.07-.95 2.45-.95zm-3.65 3.15c1.12.74 2.34 1.1 3.65 1.1s2.53-.36 3.65-1.1c.24.75.35 1.54.35 2.35 0 2.45-1.68 4.15-4 4.15s-4-1.7-4-4.15c0-.81.11-1.6.35-2.35z',
    ],
    coloredPaths: [
      {
        d: 'M6.2 19.25c0-.95 1.25-1.75 3.1-1.75 1.25 0 2.3.55 2.3 1.45 0 .95-1.15 1.85-2.75 1.85-1.65 0-2.65-.67-2.65-1.55zm11.6 0c0-.95-1.25-1.75-3.1-1.75-1.25 0-2.3.55-2.3 1.45 0 .95 1.15 1.85 2.75 1.85 1.65 0 2.65-.67 2.65-1.55z',
        fill: '#F59E0B',
      },
      {
        d: 'M12 2.2c-3.55 0-5.85 2.55-5.85 6.05 0 .7.1 1.38.28 2.02-.95.88-2.08 2.38-2.38 3.92-.16.82.32 1.24.82.9.5-.34.92-.92 1.28-1.48.08 1.56.66 2.94 1.62 3.98.9.98 2.35 1.55 4.23 1.55s3.33-.57 4.23-1.55c.96-1.04 1.54-2.42 1.62-3.98.36.56.78 1.14 1.28 1.48.5.34.98-.08.82-.9-.3-1.54-1.43-3.04-2.38-3.92.18-.64.28-1.32.28-2.02C17.85 4.75 15.55 2.2 12 2.2z',
        fill: '#111827',
      },
      {
        d: 'M8.35 12.25c1.12.74 2.34 1.1 3.65 1.1s2.53-.36 3.65-1.1c.24.75.35 1.54.35 2.35 0 2.45-1.68 4.15-4 4.15s-4-1.7-4-4.15c0-.81.11-1.6.35-2.35z',
        fill: '#FFFFFF',
      },
      {
        d: 'M6.4 10.6c1.65 1.05 3.55 1.55 5.6 1.55s3.95-.5 5.6-1.55l.3 1.45c-1.65.95-3.6 1.45-5.9 1.45-1.05 0-2.05-.1-2.95-.3l-.2 2.25a.75.75 0 0 1-1.48.05l-.12-2.75a7.2 7.2 0 0 1-1.15-.65L6.4 10.6z',
        fill: '#E60012',
      },
      {
        d: 'M10.1 6.1c.66 0 1.2.62 1.2 1.38s-.54 1.38-1.2 1.38-1.2-.62-1.2-1.38.54-1.38 1.2-1.38zm3.8 0c.66 0 1.2.62 1.2 1.38s-.54 1.38-1.2 1.38-1.2-.62-1.2-1.38.54-1.38 1.2-1.38z',
        fill: '#FFFFFF',
      },
      {
        d: 'M10.25 6.85a0.55 0.65 0 1 1 0 1.3 0.55 0.65 0 0 1 0-1.3zm3.5 0a0.55 0.65 0 1 1 0 1.3 0.55 0.65 0 0 1 0-1.3z',
        fill: '#111827',
      },
      {
        d: 'M12 9.1c1.38 0 2.45.45 2.45.95 0 .48-1.07.92-2.45.92s-2.45-.44-2.45-.92c0-.5 1.07-.95 2.45-.95z',
        fill: '#F59E0B',
      },
    ],
  },
  {
    id: 'wechat',
    label: '微信',
    keywords: ['wechat', 'weixin', 'wx', '微信', '聊天', '社交'],
    brandColor: '#07C160',
    paths: [
      'M9.5 3.2C5.1 3.2 1.6 6.15 1.6 9.8c0 2.05 1.12 3.88 2.86 5.08l-.72 2.15 2.5-1.25c.98.28 2.08.44 3.26.44.32 0 .64-.02.95-.05-.22-.6-.34-1.24-.34-1.92 0-3.22 3.08-5.83 6.88-5.83.24 0 .48.01.72.03C17.02 5.45 13.62 3.2 9.5 3.2zM6.85 7.2a.9.9 0 1 1 0 1.8.9.9 0 0 1 0-1.8zm5.3 0a.9.9 0 1 1 0 1.8.9.9 0 0 1 0-1.8z',
      'M16.95 10.1c-3.25 0-5.88 2.2-5.88 4.92 0 2.71 2.63 4.92 5.88 4.92.82 0 1.6-.14 2.32-.4l2.04 1.04-.58-1.78c1.32-.96 2.15-2.3 2.15-3.78 0-2.72-2.63-4.92-5.93-4.92zm-2.05 3.1a.78.78 0 1 1 0 1.56.78.78 0 0 1 0-1.56zm4.1 0a.78.78 0 1 1 0 1.56.78.78 0 0 1 0-1.56z',
    ],
  },
  {
    id: 'dingtalk',
    label: '钉钉',
    keywords: ['dingtalk', 'dingding', '钉钉', '阿里', '办公'],
    brandColor: '#0089FF',
    paths: [
      'M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm5.15 8.15c-.86 2.46-2.42 4.63-4.48 6.48l1.64-.12-4.66 3.5 1.56-3.78-1.92.18c-.26-1.8.2-3.4 1.38-4.74l-2.66-.7c-.78-.22-1.22-.95-.96-1.66.16-.44.56-.74 1.02-.82l3.18.88c-1.58-.86-2.85-1.72-3.82-2.58-.52-.46-.4-1.28.22-1.58.38-.18.84-.12 1.18.14 2.02 1.52 5.26 2.78 7.56 3.24.78.16 1.12.92.75 1.56z',
    ],
  },
  {
    id: 'edge',
    label: 'Microsoft Edge',
    keywords: ['edge', 'microsoft', 'browser', '浏览器', '微软'],
    brandColor: '#0078D7',
    paths: [
      'M20.42 15.65c-1.15.62-2.55.9-3.95.74-2.82-.32-5.12-2.56-5.22-5.38-.06-1.78.88-3.32 2.25-4.18.3-.18.22-.64-.12-.72a7.75 7.75 0 0 0-3.28-.14C6.4 6.6 3.85 9.86 4.1 13.78c.26 4.02 3.55 7.22 7.58 7.42 3.44.18 6.48-1.78 7.82-4.66.18-.38-.22-.76-.6-.56l1.52-.33z',
      'M12.1 2.2C6.95 2.2 2.72 6.18 2.26 11.24c1.38-2.34 3.88-3.82 6.72-3.82 3.1 0 5.75 1.76 6.85 4.28.24.54.96.54 1.24.02.98-1.78.66-4.14-.72-5.8C15.16 3.54 13.7 2.2 12.1 2.2z',
    ],
    coloredPaths: [
      {
        d: 'M20.42 15.65c-1.15.62-2.55.9-3.95.74-2.82-.32-5.12-2.56-5.22-5.38-.06-1.78.88-3.32 2.25-4.18.3-.18.22-.64-.12-.72a7.75 7.75 0 0 0-3.28-.14C6.4 6.6 3.85 9.86 4.1 13.78c.26 4.02 3.55 7.22 7.58 7.42 3.44.18 6.48-1.78 7.82-4.66.18-.38-.22-.76-.6-.56l1.52-.33z',
        fill: '#0078D7',
      },
      {
        d: 'M12.1 2.2C6.95 2.2 2.72 6.18 2.26 11.24c1.38-2.34 3.88-3.82 6.72-3.82 2.4 0 4.55 1.05 5.85 2.68-.15-2.68-.95-5.75-2.73-7.9z',
        fill: '#38D39F',
      },
      {
        d: 'M12.1 2.2c2.05 0 4.15 1.1 5.65 2.85 2.05 2.4 2.45 5.55 1.12 7.6-.32.5-1.08.46-1.35-.08-.85-1.72-2.4-2.95-4.25-3.42 1.25-1.65 1.05-4.75-1.17-6.95z',
        fill: '#29C3FF',
      },
    ],
  },
  {
    id: 'chrome',
    label: 'Google Chrome',
    keywords: ['chrome', 'google', 'browser', '谷歌', '浏览器'],
    brandColor: '#4285F4',
    paths: [
      'M12 8.2a3.8 3.8 0 1 0 0 7.6 3.8 3.8 0 0 0 0-7.6z',
      'M12 2a9.98 9.98 0 0 0-8.44 4.66l3.36 5.82A5.2 5.2 0 0 1 12 6.8h8.54A10.02 10.02 0 0 0 12 2z',
      'M2.85 8.15A10 10 0 0 0 10.8 21.9l3.38-5.85a5.2 5.2 0 0 1-6.98-2.25L2.85 8.15z',
      'M13.5 8.25a5.2 5.2 0 0 1 2.15 7.4L12.3 21.98A10 10 0 0 0 21.18 8.25H13.5z',
    ],
    coloredPaths: [
      {
        d: 'M3.34 7A10 10 0 0 1 20.66 7H12v5l-4.33 2.5L3.34 7z',
        fill: '#EA4335',
      },
      {
        d: 'M20.66 7A10 10 0 0 1 12 22l4.33-7.5L12 12V7h8.66z',
        fill: '#FBBC05',
      },
      {
        d: 'M12 22A10 10 0 0 1 3.34 7l4.33 7.5L12 12l4.33 2.5L12 22z',
        fill: '#34A853',
      },
      {
        d: 'M12 7a5 5 0 1 0 0 10 5 5 0 1 0 0-10z',
        fill: '#FFFFFF',
      },
      {
        d: 'M12 8.2a3.8 3.8 0 1 0 0 7.6 3.8 3.8 0 0 0 0-7.6z',
        fill: '#4285F4',
      },
    ],
  },
  {
    id: 'firefox',
    label: '火狐 Firefox',
    keywords: ['firefox', 'mozilla', 'browser', '火狐', '浏览器'],
    brandColor: '#FF7139',
    paths: [
      'M19.8 6.4c-.6-1.45-1.85-2.78-3.05-3.45.7 1.38.98 2.86.82 4.15-.65-1.15-1.9-2.05-3.35-2.35-.35-.08-.6.25-.42.56.45.76.55 1.65.18 2.4-.52 1.05-1.66 1.56-2.75 1.32-1.26-.28-2.08-1.42-1.86-2.7.15-.9.78-1.64 1.64-1.95-.42-.14-.88-.2-1.36-.18-2.25.08-4.18 1.5-4.96 3.45-.18-1.18.02-2.42.58-3.42C3.3 5.75 2 8.7 2 12c0 5.52 4.48 10 10 10s10-4.48 10-10c0-2.05-.62-3.96-1.68-5.55-.18.02-.34.04-.52-.05zM12 18.2c-3.42 0-6.2-2.78-6.2-6.2 0-1.64.64-3.14 1.68-4.25.05 1.98 1.48 3.68 3.45 4.08 1.78.36 3.55-.46 4.46-1.95.62 1.1.82 2.44.45 3.78-.74 2.68-3.18 4.54-5.84 4.54z',
    ],
    coloredPaths: [
      {
        d: 'M12 6.2a6 6 0 1 0 0 12 6 6 0 0 0 0-12z',
        fill: '#5B5CE6',
      },
      {
        d: 'M19.8 6.4c-.6-1.45-1.85-2.78-3.05-3.45.7 1.38.98 2.86.82 4.15-.65-1.15-1.9-2.05-3.35-2.35-.35-.08-.6.25-.42.56.45.76.55 1.65.18 2.4-.52 1.05-1.66 1.56-2.75 1.32-1.26-.28-2.08-1.42-1.86-2.7.15-.9.78-1.64 1.64-1.95-.42-.14-.88-.2-1.36-.18-2.25.08-4.18 1.5-4.96 3.45-.18-1.18.02-2.42.58-3.42C3.3 5.75 2 8.7 2 12c0 5.52 4.48 10 10 10s10-4.48 10-10c0-2.05-.62-3.96-1.68-5.55-.18.02-.34.04-.52-.05zM12 18.2c-3.42 0-6.2-2.78-6.2-6.2 0-1.64.64-3.14 1.68-4.25.05 1.98 1.48 3.68 3.45 4.08 1.78.36 3.55-.46 4.46-1.95.62 1.1.82 2.44.45 3.78-.74 2.68-3.18 4.54-5.84 4.54z',
        fill: '#FF7139',
      },
      {
        d: 'M16.75 2.95c.7 1.38.98 2.86.82 4.15-.65-1.15-1.9-2.05-3.35-2.35-.35-.08-.6.25-.42.56.32.54.48 1.14.4 1.74 1.35.3 2.55 1.15 3.35 2.4.75 1.2.98 2.65.58 4.05.95-1.08 1.6-2.45 1.78-3.95.15-1.25-.08-2.45-.58-3.45-.65-1.3-1.52-2.45-2.58-3.15zM5.69 4.28C4.15 5.65 3.05 7.42 2.5 9.45c.55-1.25 1.62-2.42 2.95-3.15.22-.72.42-1.42.24-2.02z',
        fill: '#FFBD4F',
      },
    ],
  },
  {
    id: 'clash',
    label: 'Clash',
    keywords: ['clash', 'verge', 'mihomo', 'proxy', '代理', '科学上网', '猫'],
    brandColor: '#3B82F6',
    paths: [
      'M4.5 4.2 8.8 7.1a8.6 8.6 0 0 1 6.4 0l4.3-2.9c.55-.37 1.3.05 1.24.72l-.44 5.1c.45 1.05.7 2.2.7 3.4 0 4.52-4.03 8.18-9 8.18s-9-3.66-9-8.18c0-1.2.25-2.35.7-3.4l-.44-5.1c-.06-.67.69-1.09 1.24-.72zm4.25 7.4a1.35 1.35 0 1 0 0 2.7 1.35 1.35 0 0 0 0-2.7zm6.5 0a1.35 1.35 0 1 0 0 2.7 1.35 1.35 0 0 0 0-2.7zm-3.25 3.1-1.3 1.45h1.05l-.65 2.05 2.2-2.25h-1.05l.75-1.25z',
    ],
  },
  {
    id: 'feishu',
    label: '飞书',
    keywords: ['feishu', 'lark', '飞书', '字节', '办公'],
    brandColor: '#00D6B9',
    paths: [
      'M3.2 4.6 14.8 9.2c.65.26 1.02.95.85 1.63l-.6 2.37-4.8-1.95a.8.8 0 0 0-.96 1.2l3.48 3.92-5.4 4.43c-.56.46-1.42.18-1.6-.52L2.3 5.56c-.18-.72.52-1.24.9-.96z',
      'M16.4 8.2 21.5 6.4c.54-.2 1.04.34.82.87l-3.7 8.92a1.4 1.4 0 0 1-1.68.82l-3.15-.92 2.61-7.89z',
    ],
    coloredPaths: [
      {
        d: 'M3.2 4.6 14.8 9.2c.65.26 1.02.95.85 1.63l-.6 2.37-4.8-1.95a.8.8 0 0 0-.96 1.2l3.48 3.92-5.4 4.43c-.56.46-1.42.18-1.6-.52L2.3 5.56c-.18-.72.52-1.24.9-.96z',
        fill: '#3370FF',
      },
      {
        d: 'M16.4 8.2 21.5 6.4c.54-.2 1.04.34.82.87l-3.7 8.92a1.4 1.4 0 0 1-1.68.82l-3.15-.92 2.61-7.89z',
        fill: '#00D6B9',
      },
    ],
  },
  {
    id: 'wecom',
    label: '企业微信',
    keywords: ['wecom', 'wework', '企业微信', '办公'],
    brandColor: '#2B7DE9',
    paths: [
      'M10.2 3.2C5.7 3.2 2.1 6.3 2.1 10.1c0 2.08 1.08 3.95 2.8 5.2l-.75 2.25 2.55-1.25c1.08.32 2.25.5 3.5.5.45 0 .9-.03 1.34-.08-.32-.75-.5-1.56-.5-2.42 0-3.4 3.05-6.15 6.82-6.15.32 0 .64.02.95.06C18.02 5.36 14.42 3.2 10.2 3.2zM7.6 7.5a.9.9 0 1 1 0 1.8.9.9 0 0 1 0-1.8zm5.1 0a.9.9 0 1 1 0 1.8.9.9 0 0 1 0-1.8z',
      'M17.85 10.2c-3.05 0-5.52 2.1-5.52 4.7 0 2.58 2.47 4.68 5.52 4.68.78 0 1.52-.14 2.2-.38l1.95.98-.56-1.72c1.22-.92 1.98-2.2 1.98-3.56 0-2.6-2.47-4.7-5.57-4.7zm1.55 2.85-2.05 2.5-1.15-1.08a.6.6 0 1 0-.82.88l1.62 1.52c.24.22.62.2.83-.06l2.48-3.02a.6.6 0 1 0-.91-.74z',
    ],
  },
  {
    id: 'vscode',
    label: 'VS Code',
    keywords: ['vscode', 'code', 'editor', 'ide', '微软', '编辑器'],
    brandColor: '#007ACC',
    paths: [
      'M17.35 2.15 8.95 10.1 4.4 6.65 2.35 7.7v8.6l2.05 1.05 4.55-3.45 8.4 7.95 4.3-1.8V3.95l-4.3-1.8zm-.2 5.15v9.4L11.4 12l5.75-4.7z',
    ],
  },
  {
    id: 'github',
    label: 'GitHub',
    keywords: ['github', 'git', 'code', '开源', '代码'],
    brandColor: '#24292F',
    paths: [
      'M12 2C6.48 2 2 6.48 2 12c0 4.42 2.87 8.17 6.84 9.5.5.08.66-.22.66-.48v-1.7c-2.78.6-3.37-1.34-3.37-1.34-.46-1.16-1.11-1.47-1.11-1.47-.91-.62.07-.6.07-.6 1 .07 1.53 1.03 1.53 1.03.89 1.52 2.34 1.08 2.91.83.09-.65.35-1.09.63-1.34-2.22-.25-4.55-1.11-4.55-4.92 0-1.09.39-1.98 1.03-2.68-.1-.25-.45-1.27.1-2.64 0 0 .84-.27 2.75 1.02A9.58 9.58 0 0 1 12 6.84c.85 0 1.71.11 2.5.34 1.91-1.29 2.75-1.02 2.75-1.02.55 1.37.2 2.39.1 2.64.64.7 1.03 1.59 1.03 2.68 0 3.82-2.34 4.66-4.57 4.91.36.31.69.92.69 1.85V21.5c0 .27.16.58.67.48A10.01 10.01 0 0 0 22 12c0-5.52-4.48-10-10-10z',
    ],
  },
  {
    id: 'git',
    label: 'Git',
    keywords: ['git', 'vcs', '版本控制', '代码'],
    brandColor: '#F05032',
    paths: [
      'M21.62 11.11 12.89 2.38a1.29 1.29 0 0 0-1.82 0L9.25 4.2l2.3 2.3a1.53 1.53 0 0 1 1.94 1.95l2.22 2.22a1.53 1.53 0 1 1-.92.87l-2.07-2.07v5.45a1.53 1.53 0 1 1-1.26-.04V9.37a1.53 1.53 0 0 1-.83-2.01L8.36 5.09 2.38 11.07a1.29 1.29 0 0 0 0 1.82l8.73 8.73a1.29 1.29 0 0 0 1.82 0l8.69-8.69a1.29 1.29 0 0 0 0-1.82z',
    ],
  },
  {
    id: 'telegram',
    label: 'Telegram',
    keywords: ['telegram', 'tg', '纸飞机', '电报', '聊天'],
    brandColor: '#26A5E4',
    paths: [
      'M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm4.64 6.8c-.15 1.58-.8 5.42-1.13 7.19-.14.75-.42 1-.68 1.03-.58.05-1.02-.38-1.58-.75-.88-.58-1.38-.94-2.23-1.5-.99-.65-.35-1.01.22-1.59.15-.15 2.71-2.48 2.76-2.69.01-.03.01-.14-.07-.2-.08-.06-.19-.04-.27-.02-.12.03-1.99 1.27-5.62 3.72-.53.36-1.01.54-1.44.53-.47-.01-1.38-.27-2.06-.49-.83-.27-1.49-.42-1.43-.88.03-.24.36-.49.99-.75 3.88-1.69 6.46-2.8 7.75-3.34 3.69-1.54 4.46-1.81 4.96-1.82.11 0 .36.03.52.16.13.11.17.26.19.37-.01.07.01.21 0 .35z',
    ],
  },
  {
    id: 'discord',
    label: 'Discord',
    keywords: ['discord', 'voice', '社区', '开黑', '聊天'],
    brandColor: '#5865F2',
    paths: [
      'M19.27 5.33A16.55 16.55 0 0 0 15.16 4c-.18.32-.39.76-.53 1.1a15.3 15.3 0 0 0-5.26 0c-.14-.34-.35-.78-.53-1.1a16.5 16.5 0 0 0-4.12 1.33C2.1 9.28 1.4 13.13 1.75 16.92a16.75 16.75 0 0 0 5.06 2.57c.41-.56.77-1.15 1.08-1.78-.59-.22-1.16-.5-1.7-.82.14-.1.28-.21.41-.32 3.28 1.52 6.84 1.52 10.08 0 .14.11.27.22.41.32-.54.32-1.11.6-1.7.82.31.63.67 1.22 1.08 1.78a16.69 16.69 0 0 0 5.06-2.57c.42-4.4-.72-8.21-2.26-11.59zM8.68 14.58c-.99 0-1.8-.91-1.8-2.03s.8-2.03 1.8-2.03c1.01 0 1.82.91 1.8 2.03 0 1.12-.8 2.03-1.8 2.03zm6.64 0c-.99 0-1.8-.91-1.8-2.03s.8-2.03 1.8-2.03c1.01 0 1.82.91 1.8 2.03 0 1.12-.79 2.03-1.8 2.03z',
    ],
  },
  {
    id: 'notion',
    label: 'Notion',
    keywords: ['notion', 'notes', 'wiki', '笔记', '知识库'],
    brandColor: '#191919',
    paths: [
      'M4.46 4.74c.54.44.75.41 1.76.34l9.57-.58c.2 0 .03-.2-.03-.23l-1.6-1.15c-.44-.34-1.02-.72-2.14-.65L2.76 3.15c-.34.03-.41.2-.27.34l1.97 1.25zm.58 2.27v10.08c0 .54.27.75.88.72l10.52-.61c.61-.03.68-.41.68-.85V6.34c0-.44-.17-.68-.54-.64l-11 .64c-.41.03-.54.27-.54.67zm10.42.54c.07.3 0 .61-.31.64l-.5.1v7.44c-.44.24-.85.37-1.19.37-.54 0-.68-.17-1.09-.68l-3.32-5.22v5.05l1.05.24s0 .61-.85.61l-2.34.14c-.07-.14 0-.48.24-.54l.61-.17V8.68l-.85-.07c-.07-.3.1-.75.58-.78l2.51-.17 3.46 5.29V8.27l-.88-.1c-.07-.37.2-.64.54-.68l2.34-.14z',
    ],
  },
  {
    id: 'obsidian',
    label: 'Obsidian',
    keywords: ['obsidian', 'markdown', 'notes', '黑曜石', '双链笔记'],
    brandColor: '#7C3AED',
    paths: [
      'M12.4 2.15c-.5-.25-1.1-.15-1.48.26L6.15 7.46c-.28.3-.43.7-.42 1.11l.14 5.98c.02.48.24.93.62 1.23l4.66 3.74c.42.34 1.02.38 1.48.1l4.78-2.92c.4-.24.67-.66.72-1.13l.64-6.08c.05-.48-.12-.95-.46-1.29l-5.91-6.05zM12 4.18l4.55 4.72-3.42 1.85-1.13-6.57zm-1.45.28 1.08 6.32-4.25-2.06 3.17-4.26zm-3.4 5.56 4.46 2.15-1.36 5.64-3.25-2.62.15-5.17zm5.75 2.02 3.85-2.08-.5 4.8-3.82 2.34.47-5.06z',
    ],
  },
  {
    id: 'figma',
    label: 'Figma',
    keywords: ['figma', 'design', 'ui', '原型', '设计'],
    brandColor: '#F24E1E',
    paths: [
      'M8.5 2A3.5 3.5 0 0 0 5 5.5 3.5 3.5 0 0 0 8.5 9H12V2H8.5zm0 7A3.5 3.5 0 0 0 5 12.5 3.5 3.5 0 0 0 8.5 16H12V9H8.5zm0 7A3.5 3.5 0 0 0 5 19.5 3.5 3.5 0 0 0 8.5 23 3.5 3.5 0 0 0 12 19.5V16H8.5zM12 2v7h3.5a3.5 3.5 0 1 0 0-7H12zm3.5 7a3.5 3.5 0 1 0 0 7 3.5 3.5 0 0 0 0-7z',
    ],
    coloredPaths: [
      {
        d: 'M8.5 2A3.5 3.5 0 0 0 5 5.5 3.5 3.5 0 0 0 8.5 9H12V2H8.5z',
        fill: '#F24E1E',
      },
      {
        d: 'M12 2v7h3.5a3.5 3.5 0 1 0 0-7H12z',
        fill: '#FF7262',
      },
      {
        d: 'M8.5 9A3.5 3.5 0 0 0 5 12.5 3.5 3.5 0 0 0 8.5 16H12V9H8.5z',
        fill: '#A259FF',
      },
      {
        d: 'M15.5 9a3.5 3.5 0 1 0 0 7 3.5 3.5 0 0 0 0-7z',
        fill: '#1ABCFE',
      },
      {
        d: 'M8.5 16A3.5 3.5 0 0 0 5 19.5 3.5 3.5 0 0 0 8.5 23 3.5 3.5 0 0 0 12 19.5V16H8.5z',
        fill: '#0ACF83',
      },
    ],
  },
  {
    id: 'bilibili',
    label: 'Bilibili',
    keywords: ['bilibili', 'bili', 'b站', '哔哩哔哩', '视频'],
    brandColor: '#FB7299',
    paths: [
      'M7.4 3.2a.9.9 0 0 1 1.26.18L10.6 5.8h2.8l1.94-2.42a.9.9 0 1 1 1.4 1.12L15.7 5.8h2.5A3.8 3.8 0 0 1 22 9.6v7.6a3.8 3.8 0 0 1-3.8 3.8H5.8A3.8 3.8 0 0 1 2 17.2V9.6a3.8 3.8 0 0 1 3.8-3.8h2.5L7.26 4.5a.9.9 0 0 1 .14-1.3zm-1.6 4.5a1.9 1.9 0 0 0-1.9 1.9v7.6a1.9 1.9 0 0 0 1.9 1.9h12.4a1.9 1.9 0 0 0 1.9-1.9V9.6a1.9 1.9 0 0 0-1.9-1.9H5.8zm1.9 3.6a.9.9 0 0 1 1.1.65l.45 1.7a.9.9 0 1 1-1.74.46l-.46-1.7a.9.9 0 0 1 .65-1.11zm8.6 0a.9.9 0 0 1 .65 1.11l-.46 1.7a.9.9 0 1 1-1.74-.46l.45-1.7a.9.9 0 0 1 1.1-.65zm-6.1 4.15c.55.55 1.2.8 1.8.8s1.25-.25 1.8-.8a.75.75 0 1 1 1.06 1.06c-.82.82-1.82 1.24-2.86 1.24s-2.04-.42-2.86-1.24a.75.75 0 0 1 1.06-1.06z',
    ],
  },
  {
    id: 'netease-music',
    label: '网易云音乐',
    keywords: ['netease', 'cloudmusic', 'music', '网易云', '云音乐', '听歌'],
    brandColor: '#E60026',
    paths: [
      'M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm3.92 6.85a.8.8 0 0 1-.82 1.37c-.68-.4-1.35-.48-1.9-.24-.48.22-.74.66-.65 1.24l.75 4.46c.35 2.02-.82 3.74-2.75 4.02-1.9.28-3.66-.92-3.98-2.72-.32-1.8.86-3.54 2.66-3.82.66-.1 1.34.04 1.9.34l-.35-2.02c-.24-1.38.34-2.7 1.54-3.36 1.22-.68 2.62-.48 3.6.73zm-5.45 6.4c-.9.14-1.5 1.02-1.34 1.94.16.92 1.04 1.52 1.94 1.38.92-.14 1.52-1.04 1.36-1.96-.16-.92-1.04-1.5-1.96-1.36z',
    ],
  },
  {
    id: 'qq-music',
    label: 'QQ音乐',
    keywords: ['qqmusic', 'music', 'qq音乐', '腾讯音乐', '听歌'],
    brandColor: '#31C27C',
    paths: [
      'M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm4.85 5.45-.58 2.52-3.1-.72-.98 4.28c.18.02.36.05.54.11 1.55.5 2.46 2.02 2.02 3.38-.44 1.38-2.06 2.08-3.62 1.56-1.56-.5-2.46-2.02-2.02-3.38.34-1.05 1.38-1.72 2.55-1.72l1.46-6.38 3.73.35z',
    ],
  },
  {
    id: 'spotify',
    label: 'Spotify',
    keywords: ['spotify', 'music', '声田', '音乐'],
    brandColor: '#1DB954',
    paths: [
      'M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm4.58 14.42c-.18.3-.56.39-.86.21-2.36-1.44-5.32-1.76-8.82-.96-.34.08-.68-.13-.76-.47-.08-.34.13-.68.47-.76 3.82-.87 7.1-.5 9.76 1.12.3.18.39.56.21.86zm1.22-2.72c-.22.36-.7.48-1.06.26-2.7-1.66-6.82-2.14-10.01-1.17-.4.12-.83-.11-.95-.51-.12-.4.11-.83.51-.95 3.65-1.11 8.18-.57 11.25 1.31.36.22.48.7.26 1.06zm.11-2.83C14.67 8.95 9.33 8.77 6.24 9.71c-.5.15-1.02-.13-1.17-.63-.15-.5.13-1.02.63-1.17 3.54-1.07 9.44-.87 13.17 1.35.45.26.6.84.33 1.29-.26.44-.84.59-1.29.32z',
    ],
  },
  {
    id: 'steam',
    label: 'Steam',
    keywords: ['steam', 'game', '游戏', '平台'],
    brandColor: '#1B2838',
    paths: [
      'M12 2a10 10 0 0 0-9.95 8.98l5.36 2.22a2.84 2.84 0 0 1 1.6-.49l2.4-3.48v-.05a3.76 3.76 0 1 1 3.76 3.76h-.08l-3.42 2.44a2.85 2.85 0 0 1-5.64.55l-3.78-1.56A10 10 0 1 0 12 2zm-3.2 14.32a2.12 2.12 0 1 0 3.04-2.94l-1.35-.56a1.58 1.58 0 0 1 1.12 2.95l1.36.56a2.12 2.12 0 0 0-4.17-.01zm6.38-4.74a2.51 2.51 0 1 0 0-5.02 2.51 2.51 0 0 0 0 5.02zm0-3.76a1.25 1.25 0 1 1 0 2.5 1.25 1.25 0 0 1 0-2.5z',
    ],
  },
  {
    id: 'baidunetdisk',
    label: '百度网盘',
    keywords: ['baidu', 'netdisk', 'pan', '百度网盘', '云盘'],
    brandColor: '#06A7FF',
    paths: [
      'M15.8 7.4a4.1 4.1 0 0 0-7.75 1.12A3.6 3.6 0 0 0 4.8 12.1a3.6 3.6 0 0 0 3.6 3.6h1.9a2.2 2.2 0 0 0 1.7-.8 2.2 2.2 0 0 0 1.7.8h2.6a3.9 3.9 0 0 0 3.9-3.9 3.9 3.9 0 0 0-3.9-3.9c-.17 0-.34.01-.5.04zm-7.4 6.4a1.7 1.7 0 1 1 0-3.4 1.7 1.7 0 0 1 0 3.4zm7.9 0a2 2 0 1 1 0-4 2 2 0 0 1 0 4z',
      'M12 16.8a1.4 1.4 0 1 0 0 2.8 1.4 1.4 0 0 0 0-2.8z',
    ],
  },
  {
    id: 'jianying',
    label: '剪映',
    keywords: ['jianying', 'capcut', 'video', '剪映', '剪辑'],
    brandColor: '#111827',
    paths: [
      'M5.2 4.5h9.6a2.5 2.5 0 0 1 1.77.73l3.18 3.18-2.12 2.12-2.83-2.83H6.7v3.4l8.1 4.65-1.5 2.6-8.6-4.95A2.5 2.5 0 0 1 3.5 11.2V6.2a1.7 1.7 0 0 1 1.7-1.7zm13.6 15H9.2a2.5 2.5 0 0 1-1.77-.73l-3.18-3.18 2.12-2.12 2.83 2.83h8.1v-3.4l-8.1-4.65 1.5-2.6 8.6 4.95a2.5 2.5 0 0 1 1.2 2.13v5.07a1.7 1.7 0 0 1-1.7 1.7z',
    ],
  },
  {
    id: 'photoshop',
    label: 'Photoshop',
    keywords: ['photoshop', 'ps', 'adobe', '修图', '设计'],
    brandColor: '#31A8FF',
    paths: [
      'M4.5 3h15A1.5 1.5 0 0 1 21 4.5v15a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 19.5v-15A1.5 1.5 0 0 1 4.5 3zm2.3 4.6v8.8h1.85v-3.25h1.2c1.9 0 3.1-1.05 3.1-2.8 0-1.72-1.15-2.75-3.05-2.75H6.8zm1.85 1.5h1.05c.86 0 1.4.44 1.4 1.25 0 .82-.54 1.28-1.4 1.28H8.65V9.1zm7.92 1.25c-1.48 0-2.42.8-2.42 1.92 0 .98.65 1.54 1.94 1.9l.56.16c.56.16.82.34.82.68 0 .4-.4.66-1.02.66-.72 0-1.42-.28-2-.7l-.62 1.28c.66.44 1.62.74 2.58.74 1.65 0 2.66-.82 2.66-2.02 0-1.04-.62-1.58-1.95-1.96l-.56-.16c-.52-.15-.78-.32-.78-.62 0-.36.34-.6.9-.6.58 0 1.18.2 1.66.52l.58-1.22c-.58-.38-1.42-.58-2.35-.58z',
    ],
    coloredPaths: [
      {
        d: 'M4.5 3h15A1.5 1.5 0 0 1 21 4.5v15a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 19.5v-15A1.5 1.5 0 0 1 4.5 3z',
        fill: '#001E36',
      },
      {
        d: 'M6.8 7.6v8.8h1.85v-3.25h1.2c1.9 0 3.1-1.05 3.1-2.8 0-1.72-1.15-2.75-3.05-2.75H6.8zm1.85 1.5h1.05c.86 0 1.4.44 1.4 1.25 0 .82-.54 1.28-1.4 1.28H8.65V9.1zm7.92 1.25c-1.48 0-2.42.8-2.42 1.92 0 .98.65 1.54 1.94 1.9l.56.16c.56.16.82.34.82.68 0 .4-.4.66-1.02.66-.72 0-1.42-.28-2-.7l-.62 1.28c.66.44 1.62.74 2.58.74 1.65 0 2.66-.82 2.66-2.02 0-1.04-.62-1.58-1.95-1.96l-.56-.16c-.52-.15-.78-.32-.78-.62 0-.36.34-.6.9-.6.58 0 1.18.2 1.66.52l.58-1.22c-.58-.38-1.42-.58-2.35-.58z',
        fill: '#31A8FF',
      },
    ],
  },
  {
    id: 'word',
    label: 'Word',
    keywords: ['word', 'doc', 'docx', 'office', '文档'],
    brandColor: '#2B579A',
    paths: [
      'M7.5 3h12A1.5 1.5 0 0 1 21 4.5v15a1.5 1.5 0 0 1-1.5 1.5h-12A1.5 1.5 0 0 1 6 19.5V17H3.5A1.5 1.5 0 0 1 2 15.5v-7A1.5 1.5 0 0 1 3.5 7H6V4.5A1.5 1.5 0 0 1 7.5 3zm5.5 4.2v1.6h6V7.2h-6zm0 3.2v1.6h6v-1.6h-6zm0 3.2v1.6h6v-1.6h-6zM3.8 9.2l1.15 5.6h1.35l.85-3.45.85 3.45h1.35l1.15-5.6H9.2l-.68 3.6-.88-3.6H6.66l-.88 3.6-.68-3.6H3.8z',
    ],
  },
  {
    id: 'excel',
    label: 'Excel',
    keywords: ['excel', 'xls', 'xlsx', 'office', '表格'],
    brandColor: '#217346',
    paths: [
      'M7.5 3h12A1.5 1.5 0 0 1 21 4.5v15a1.5 1.5 0 0 1-1.5 1.5h-12A1.5 1.5 0 0 1 6 19.5V17H3.5A1.5 1.5 0 0 1 2 15.5v-7A1.5 1.5 0 0 1 3.5 7H6V4.5A1.5 1.5 0 0 1 7.5 3zm5.5 3.6v2.2h6V6.6h-6zm0 4v2.2h6v-2.2h-6zm0 4v2.2h6v-2.2h-6zM4.2 9.1 6.15 12l-1.95 2.9h1.6l1.15-1.85 1.15 1.85h1.6L7.75 12 9.7 9.1H8.1L6.95 10.9 5.8 9.1H4.2z',
    ],
  },
  {
    id: 'powerpoint',
    label: 'PowerPoint',
    keywords: ['powerpoint', 'ppt', 'pptx', 'slides', '演示', '幻灯片'],
    brandColor: '#D24726',
    paths: [
      'M13 3.1A8.9 8.9 0 1 1 5.2 17H3.5A1.5 1.5 0 0 1 2 15.5v-7A1.5 1.5 0 0 1 3.5 7h1.7A8.9 8.9 0 0 1 13 3.1zm1 1.9v6h6a6 6 0 0 0-6-6zM5 9.1v5.8h1.5v-1.8h1.1c1.38 0 2.3-.78 2.3-2s-.92-2-2.3-2H5zm1.5 1.3h.92c.58 0 .96.28.96.7s-.38.7-.96.7H6.5v-1.4z',
    ],
  },
  {
    id: 'outlook',
    label: 'Outlook',
    keywords: ['outlook', 'mail', 'office', '邮箱', '邮件'],
    brandColor: '#0078D4',
    paths: [
      'M9.5 3h9A1.5 1.5 0 0 1 20 4.5v5.1l2 1.35V19.5a1.5 1.5 0 0 1-1.5 1.5H8.5A1.5 1.5 0 0 1 7 19.5V17H3.5A1.5 1.5 0 0 1 2 15.5v-7A1.5 1.5 0 0 1 3.5 7H8V4.5A1.5 1.5 0 0 1 9.5 3zm1.5 2.2v3.6h7V5.2h-7zm3.5 6.4L9 15.1V19h11v-3.9l-5.5-3.5zM6.5 9.1a2.7 2.7 0 1 0 0 5.4 2.7 2.7 0 0 0 0-5.4zm0 1.4a1.3 1.3 0 1 1 0 2.6 1.3 1.3 0 0 1 0-2.6z',
    ],
  },
  {
    id: 'wps',
    label: 'WPS Office',
    keywords: ['wps', 'kingsoft', 'office', '金山', '文档'],
    brandColor: '#E23A2E',
    paths: [
      'M3.2 5.4c.58-.48 1.46-.32 1.82.34l4.15 7.45 2.02-3.75a.92.92 0 0 1 1.62 0l2.02 3.75 4.15-7.45a1.22 1.22 0 0 1 2.15 1.18l-5.22 9.48c-.44.8-1.6.8-2.04 0L12 12.92l-1.87 3.48c-.44.8-1.6.8-2.04 0L2.87 6.92c-.28-.5-.14-1.15.33-1.52z',
    ],
  },
  {
    id: 'chatgpt',
    label: 'ChatGPT',
    keywords: ['chatgpt', 'openai', 'gpt', 'ai', '大模型'],
    brandColor: '#10A37F',
    paths: [
      'M20.32 10.1a5.42 5.42 0 0 0-.47-4.46 5.5 5.5 0 0 0-5.92-2.63A5.44 5.44 0 0 0 9.84 1.2a5.5 5.5 0 0 0-5.25 3.8 5.44 5.44 0 0 0-3.63 2.63 5.5 5.5 0 0 0 .68 6.45 5.42 5.42 0 0 0 .47 4.46 5.5 5.5 0 0 0 5.92 2.63A5.44 5.44 0 0 0 12.16 23a5.5 5.5 0 0 0 5.25-3.8 5.44 5.44 0 0 0 3.63-2.63 5.5 5.5 0 0 0-.72-6.47zm-8.16 11.42a4.06 4.06 0 0 1-2.61-.95l.13-.07 4.33-2.5a.7.7 0 0 0 .35-.61v-6.1l1.83 1.06a.06.06 0 0 1 .03.05v5.05a4.08 4.08 0 0 1-4.06 4.07zm-8.74-3.73a4.06 4.06 0 0 1-.48-2.73l.13.08 4.33 2.5a.71.71 0 0 0 .7 0l5.29-3.05v2.11a.06.06 0 0 1-.03.05l-4.38 2.53a4.08 4.08 0 0 1-5.56-1.49zM2.29 8.36A4.06 4.06 0 0 1 4.42 6.57v5.15a.7.7 0 0 0 .35.61l5.28 3.05-1.83 1.06a.06.06 0 0 1-.06 0L3.79 13.9a4.08 4.08 0 0 1-1.5-5.54zm15.05 3.5-5.29-3.05 1.83-1.05a.06.06 0 0 1 .06 0l4.37 2.53a4.07 4.07 0 0 1-.63 7.34v-5.15a.7.7 0 0 0-.34-.62zm1.82-2.74-.13-.08-4.33-2.5a.71.71 0 0 0-.71 0L8.7 9.59V7.48a.06.06 0 0 1 .03-.05l4.38-2.53a4.07 4.07 0 0 1 6.05 4.22zm-11.46 3.77-1.83-1.05a.06.06 0 0 1-.03-.06V6.73a4.07 4.07 0 0 1 6.68-3.12l-.13.07-4.33 2.5a.7.7 0 0 0-.36.61v6.1zm1-2.14 2.35-1.36 2.35 1.36v2.72L11.05 14.8 8.7 13.45v-2.7z',
    ],
  },
  {
    id: 'claude',
    label: 'Claude',
    keywords: ['claude', 'anthropic', 'ai', '大模型'],
    brandColor: '#D97757',
    paths: [
      'M12.9 2.2h-1.8l.42 6.75L7.1 3.7 5.56 4.62l3.78 5.63L2.76 8.3l-.56 1.72 6.45 1.98-6.45 1.98.56 1.72 6.58-1.95-3.78 5.63 1.54.92 4.42-5.25-.42 6.75h1.8l-.42-6.75 4.42 5.25 1.54-.92-3.78-5.63 6.58 1.95.56-1.72L15.35 12l6.45-1.98-.56-1.72-6.58 1.95 3.78-5.63L16.9 3.7l-4.42 5.25.42-6.75z',
    ],
  },
  {
    id: 'deepseek',
    label: 'DeepSeek',
    keywords: ['deepseek', 'ai', '鲸鱼', '大模型', '深度求索'],
    brandColor: '#4D6BFE',
    paths: [
      'M18.6 7.4c-.55-1.55-1.78-2.9-3.18-3.4-.34-.12-.64.26-.42.55.56.72.88 1.62.78 2.48-1.26-.42-2.74-.46-4.18-.1-2.55.64-4.72 2.45-5.82 4.86-.56-.68-1.55-1.08-2.56-.88-.42.08-.54.62-.18.86.9.6 1.48 1.48 1.66 2.46-.85.36-1.55.98-1.96 1.78-.22.42.18.9.62.72 1.05-.42 2.2-.42 3.22-.02 1.25 2.02 3.55 3.25 6.18 3.25 4.18 0 7.62-3.18 7.82-7.18.12-2.08-.68-3.98-1.98-5.38zm-2.38 5.18a.95.95 0 1 1 0-1.9.95.95 0 0 1 0 1.9z',
    ],
  },
  {
    id: 'zhihu',
    label: '知乎',
    keywords: ['zhihu', 'qa', '知乎', '问答'],
    brandColor: '#0066FF',
    paths: [
      'M4.5 3h15A1.5 1.5 0 0 1 21 4.5v15a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 19.5v-15A1.5 1.5 0 0 1 4.5 3zm2.95 3.55L5.7 10.6h1.26l.52-1.15h1.5v1.65H5.8v1.3h3.1c-.2 1.58-.98 2.95-2.65 4.12l.98 1.05c1.38-.92 2.3-2.1 2.75-3.45l1.62 2.18.96-.98-2.04-2.66c.08-.4.12-.82.14-1.26h1.85v-1.3h-1.8V9.45h1.7V8.15h-3.82l.42-1.18-1.42-.42zm6.05 1.3v9.2h1.45v-.95h2.25v.95h1.45v-9.2H13.5zm1.45 1.35h2.25v5.55h-2.25V9.2z',
    ],
  },
  {
    id: 'xiaohongshu',
    label: '小红书',
    keywords: ['xiaohongshu', 'red', 'xhs', '小红书', '笔记'],
    brandColor: '#FF2442',
    paths: [
      'M4.5 3h15A1.5 1.5 0 0 1 21 4.5v15a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 19.5v-15A1.5 1.5 0 0 1 4.5 3zm1.35 6.45v4.95h1.4v-2.15h.8c1.12 0 1.85-.55 1.85-1.4 0-.86-.73-1.4-1.85-1.4h-2.2zm1.4 1.1h.65c.38 0 .6.18.6.42 0 .25-.22.42-.6.42h-.65v-.84zm3.2-1.1v4.95h3.1v-1.15h-1.7v-.8h1.45v-1.1h-1.45v-.75h1.65V9.45h-3.05zm4.05 0v4.95h1.65c1.62 0 2.65-.92 2.65-2.48 0-1.55-1.03-2.47-2.65-2.47H14.5zm1.4 1.15h.3c.72 0 1.18.48 1.18 1.32 0 .85-.46 1.33-1.18 1.33h-.3V10.6z',
    ],
  },
  {
    id: 'douyin',
    label: '抖音',
    keywords: ['douyin', 'tiktok', 'video', '抖音', '短视频'],
    brandColor: '#FE2C55',
    paths: [
      'M16.58 5.95A4.65 4.65 0 0 1 14.3 2.5h-3.15v12.3a2.72 2.72 0 1 1-2.72-2.72c.3 0 .58.05.84.14V8.96a5.88 5.88 0 1 0 5.02 5.82V8.65a7.8 7.8 0 0 0 4.56 1.47V6.98a4.68 4.68 0 0 1-2.27-1.03z',
    ],
    coloredPaths: [
      {
        d: 'M15.68 5.25A4.65 4.65 0 0 1 13.4 1.8h-3.15v12.3a2.72 2.72 0 1 1-2.72-2.72c.3 0 .58.05.84.14V8.26a5.88 5.88 0 1 0 5.02 5.82V7.95a7.8 7.8 0 0 0 4.56 1.47V6.28a4.68 4.68 0 0 1-2.27-1.03z',
        fill: '#25F4EE',
      },
      {
        d: 'M17.48 6.65A4.65 4.65 0 0 1 15.2 3.2h-3.15v12.3a2.72 2.72 0 1 1-2.72-2.72c.3 0 .58.05.84.14V9.66a5.88 5.88 0 1 0 5.02 5.82V9.35a7.8 7.8 0 0 0 4.56 1.47V7.68a4.68 4.68 0 0 1-2.27-1.03z',
        fill: '#FE2C55',
      },
      {
        d: 'M16.58 5.95A4.65 4.65 0 0 1 14.3 2.5h-3.15v12.3a2.72 2.72 0 1 1-2.72-2.72c.3 0 .58.05.84.14V8.96a5.88 5.88 0 1 0 5.02 5.82V8.65a7.8 7.8 0 0 0 4.56 1.47V6.98a4.68 4.68 0 0 1-2.27-1.03z',
        fill: '#111827',
      },
    ],
  },
  {
    id: 'everything',
    label: 'Everything',
    keywords: ['everything', 'search', 'voidtools', '搜索', '文件检索'],
    brandColor: '#F59E0B',
    paths: [
      'M10.4 3.2a7.2 7.2 0 1 0 4.62 12.72l4.42 4.42a1.25 1.25 0 0 0 1.77-1.77l-4.42-4.42A7.2 7.2 0 0 0 10.4 3.2zm0 2.3a4.9 4.9 0 1 1 0 9.8 4.9 4.9 0 0 1 0-9.8zm-.15 2.05v2.1H8.15v1.5h2.1v2.1h1.5v-2.1h2.1v-1.5h-2.1v-2.1h-1.5z',
    ],
  },
  {
    id: 'youtube',
    label: 'YouTube',
    keywords: ['youtube', 'yt', 'video', '油管', '视频'],
    brandColor: '#FF0000',
    paths: [
      'M21.58 7.19a2.75 2.75 0 0 0-1.94-1.95C17.93 4.78 12 4.78 12 4.78s-5.93 0-7.64.46A2.75 2.75 0 0 0 2.42 7.2 28.8 28.8 0 0 0 2 12a28.8 28.8 0 0 0 .42 4.81 2.75 2.75 0 0 0 1.94 1.95c1.71.46 7.64.46 7.64.46s5.93 0 7.64-.46a2.75 2.75 0 0 0 1.94-1.95A28.8 28.8 0 0 0 22 12a28.8 28.8 0 0 0-.42-4.81zM10 15V9l5.2 3L10 15z',
    ],
  },
];

export const BRAND_ICON_MAP: Record<string, BrandIconEntry> = Object.fromEntries(
  BRAND_ICONS.map((entry) => [entry.id, entry]),
);

export const EMOJI_CATEGORIES: IconCategory[] = [
  { id: 'all', label: '全部' },
  { id: 'action', label: '效率动作' },
  { id: 'app', label: '应用办公' },
  { id: 'media', label: '影音娱乐' },
  { id: 'dev', label: '开发极客' },
  { id: 'symbol', label: '符号状态' },
  { id: 'life', label: '日常心情' },
];

export const EMOJI_ICONS: EmojiIconEntry[] = [
  // 效率动作 action (34)
  { char: '⚡', label: '闪电快捷', category: 'action', keywords: ['zap', 'fast', '闪电', '快捷', '效率'] },
  { char: '🚀', label: '快速启动', category: 'action', keywords: ['rocket', 'launch', '火箭', '启动'] },
  { char: '📋', label: '剪贴板', category: 'action', keywords: ['clipboard', 'paste', '剪贴板', '粘贴'] },
  { char: '📄', label: '文档页面', category: 'action', keywords: ['page', 'doc', '文档', '复制'] },
  { char: '✂️', label: '剪切截图', category: 'action', keywords: ['scissors', 'cut', '剪切', '截图'] },
  { char: '🔍', label: '全局搜索', category: 'action', keywords: ['search', 'find', '搜索', '查找'] },
  { char: '📌', label: '置顶固定', category: 'action', keywords: ['pin', 'top', '置顶', '固定'] },
  { char: '✏️', label: '编辑输入', category: 'action', keywords: ['edit', 'write', '编辑', '输入'] },
  { char: '📝', label: '便签笔记', category: 'action', keywords: ['note', 'memo', '笔记', '便签'] },
  { char: '🗑️', label: '删除清理', category: 'action', keywords: ['trash', 'delete', '删除', '清理'] },
  { char: '💾', label: '保存归档', category: 'action', keywords: ['save', 'disk', '保存', '存储'] },
  { char: '📥', label: '导入下载', category: 'action', keywords: ['inbox', 'import', '下载', '导入'] },
  { char: '📤', label: '导出分享', category: 'action', keywords: ['outbox', 'export', '导出', '分享'] },
  { char: '🔗', label: '打开链接', category: 'action', keywords: ['link', 'url', '链接', '网址'] },
  { char: '🔒', label: '锁定屏幕', category: 'action', keywords: ['lock', 'security', '锁屏', '锁定'] },
  { char: '🔓', label: '解锁权限', category: 'action', keywords: ['unlock', '解锁'] },
  { char: '🔑', label: '密码密钥', category: 'action', keywords: ['key', 'password', '密码', '密钥'] },
  { char: '🔄', label: '刷新重载', category: 'action', keywords: ['refresh', 'reload', '刷新', '同步'] },
  { char: '⏪', label: '后退撤销', category: 'action', keywords: ['back', 'rewind', '撤销', '后退'] },
  { char: '⏩', label: '前进重做', category: 'action', keywords: ['forward', 'redo', '前进', '重做'] },
  { char: '🪟', label: '窗口切换', category: 'action', keywords: ['window', 'switch', '窗口', '分屏'] },
  { char: '📐', label: '对齐布局', category: 'action', keywords: ['layout', 'align', '布局', '对齐'] },
  { char: '🧹', label: '一键清理', category: 'action', keywords: ['clean', 'sweep', '清理', '整理'] },
  { char: '🎯', label: '精准聚焦', category: 'action', keywords: ['target', 'focus', '聚焦', '目标'] },
  { char: '⏱️', label: '番茄计时', category: 'action', keywords: ['timer', 'focus', '计时', '番茄钟'] },
  { char: '⏰', label: '日程提醒', category: 'action', keywords: ['alarm', 'remind', '闹钟', '提醒'] },
  { char: '🔖', label: '书签收藏', category: 'action', keywords: ['bookmark', '书签', '收藏'] },
  { char: '🏷️', label: '添加标签', category: 'action', keywords: ['tag', 'label', '标签'] },
  { char: '🪄', label: 'AI 魔法', category: 'action', keywords: ['wand', 'magic', 'ai', '魔法', '一键'] },
  { char: '✨', label: '智能增强', category: 'action', keywords: ['sparkles', 'ai', '智能', '增强'] },
  { char: '🖱️', label: '鼠标宏', category: 'action', keywords: ['mouse', 'click', '鼠标', '连点'] },
  { char: '⌨️', label: '快捷键', category: 'action', keywords: ['keyboard', 'shortcut', '键盘', '快捷键'] },
  { char: '🧭', label: '快速导航', category: 'action', keywords: ['compass', 'nav', '导航', '跳转'] },
  { char: '🧲', label: '吸附对齐', category: 'action', keywords: ['magnet', 'snap', '吸附', '对齐'] },

  // 应用办公 app (32)
  { char: '🌐', label: '浏览器', category: 'app', keywords: ['browser', 'web', '浏览器', '网页'] },
  { char: '📁', label: '文件夹', category: 'app', keywords: ['folder', 'dir', '文件夹', '目录'] },
  { char: '📂', label: '打开目录', category: 'app', keywords: ['folder', 'open', '打开文件夹'] },
  { char: '🗂️', label: '文件管理', category: 'app', keywords: ['files', 'explorer', '资源管理器', '分类'] },
  { char: '📊', label: '数据表格', category: 'app', keywords: ['chart', 'excel', '图表', '表格'] },
  { char: '📈', label: '趋势分析', category: 'app', keywords: ['trend', 'analytics', '统计', '股票'] },
  { char: '📉', label: '性能监控', category: 'app', keywords: ['monitor', 'drop', '监控', '图表'] },
  { char: '📅', label: '日历日程', category: 'app', keywords: ['calendar', 'schedule', '日历', '日程'] },
  { char: '📧', label: '电子邮箱', category: 'app', keywords: ['email', 'mail', '邮箱', '邮件'] },
  { char: '💬', label: '即时通讯', category: 'app', keywords: ['chat', 'im', '聊天', '消息'] },
  { char: '📞', label: '语音通话', category: 'app', keywords: ['call', 'phone', '通话', '会议'] },
  { char: '🏢', label: '企业办公', category: 'app', keywords: ['office', 'work', '办公', '公司'] },
  { char: '💼', label: '工作区', category: 'app', keywords: ['work', 'briefcase', '工作', '项目'] },
  { char: '📚', label: '知识库', category: 'app', keywords: ['books', 'wiki', '知识库', '阅读'] },
  { char: '📖', label: '阅读模式', category: 'app', keywords: ['read', 'book', '阅读', '文档'] },
  { char: '🗒️', label: '会议纪要', category: 'app', keywords: ['notepad', 'meeting', '纪要', '笔记'] },
  { char: '🧮', label: '计算器', category: 'app', keywords: ['calc', 'math', '计算器', '算账'] },
  { char: '🖨️', label: '打印文档', category: 'app', keywords: ['print', 'printer', '打印'] },
  { char: '☁️', label: '云盘同步', category: 'app', keywords: ['cloud', 'drive', '云盘', '网盘'] },
  { char: '📦', label: '归档打包', category: 'app', keywords: ['package', 'zip', '压缩', '打包'] },
  { char: '🖥️', label: '我的电脑', category: 'app', keywords: ['desktop', 'pc', '电脑', '桌面'] },
  { char: '💻', label: '工作站', category: 'app', keywords: ['laptop', 'workstation', '笔记本', '开发'] },
  { char: '📱', label: '手机投屏', category: 'app', keywords: ['phone', 'mobile', '手机', '投屏'] },
  { char: '🔔', label: '消息中心', category: 'app', keywords: ['bell', 'notify', '通知', '消息'] },
  { char: '🔕', label: '勿扰模式', category: 'app', keywords: ['dnd', 'mute', '勿扰', '静音'] },
  { char: '⚙️', label: '系统设置', category: 'app', keywords: ['settings', 'gear', '设置', '系统'] },
  { char: '🛠️', label: '维护工具', category: 'app', keywords: ['tools', 'utility', '工具', '维护'] },
  { char: '🗄️', label: '本地仓库', category: 'app', keywords: ['cabinet', 'archive', '归档', '数据库'] },
  { char: '📰', label: '资讯订阅', category: 'app', keywords: ['news', 'rss', '新闻', '订阅'] },
  { char: '🧾', label: '账单发票', category: 'app', keywords: ['receipt', 'bill', '发票', '记账'] },
  { char: '🪪', label: '身份账号', category: 'app', keywords: ['id', 'account', '账号', '证件'] },
  { char: '🗺️', label: '地图导航', category: 'app', keywords: ['map', '地图', '导航'] },

  // 影音娱乐 media (32)
  { char: '🎵', label: '音乐播放', category: 'media', keywords: ['music', 'note', '音乐', '歌曲'] },
  { char: '🎶', label: '歌单旋律', category: 'media', keywords: ['melody', 'playlist', '歌单', '音乐'] },
  { char: '🎧', label: '耳机监听', category: 'media', keywords: ['headphones', 'audio', '耳机', '听歌'] },
  { char: '🎤', label: '麦克风', category: 'media', keywords: ['mic', 'voice', '麦克风', '录音'] },
  { char: '🔊', label: '增大音量', category: 'media', keywords: ['volume', 'loud', '音量加', '外放'] },
  { char: '🔉', label: '减小音量', category: 'media', keywords: ['volume', 'down', '音量减'] },
  { char: '🔇', label: '静音开关', category: 'media', keywords: ['mute', 'silent', '静音'] },
  { char: '▶️', label: '播放开始', category: 'media', keywords: ['play', '播放'] },
  { char: '⏸️', label: '暂停播放', category: 'media', keywords: ['pause', '暂停'] },
  { char: '⏹️', label: '停止播放', category: 'media', keywords: ['stop', '停止'] },
  { char: '⏭️', label: '下一首', category: 'media', keywords: ['next', '下一首', '下一曲'] },
  { char: '⏮️', label: '上一首', category: 'media', keywords: ['prev', '上一首', '上一曲'] },
  { char: '🔀', label: '随机播放', category: 'media', keywords: ['shuffle', '随机'] },
  { char: '🔁', label: '列表循环', category: 'media', keywords: ['repeat', 'loop', '循环'] },
  { char: '🎬', label: '视频剪辑', category: 'media', keywords: ['video', 'clip', '影视', '剪辑'] },
  { char: '📺', label: '直播番剧', category: 'media', keywords: ['tv', 'stream', '视频', '直播'] },
  { char: '📷', label: '截屏拍照', category: 'media', keywords: ['camera', 'screenshot', '截图', '拍照'] },
  { char: '📸', label: '闪光截图', category: 'media', keywords: ['capture', 'snap', '截屏', '快照'] },
  { char: '🖼️', label: '相册画廊', category: 'media', keywords: ['picture', 'gallery', '图片', '相册'] },
  { char: '🎨', label: '绘画设计', category: 'media', keywords: ['art', 'design', '绘画', '调色'] },
  { char: '🖌️', label: '修图笔刷', category: 'media', keywords: ['brush', 'ps', '画笔', '修图'] },
  { char: '🎮', label: '游戏手柄', category: 'media', keywords: ['game', 'controller', '游戏', '手柄'] },
  { char: '🕹️', label: '摇杆街机', category: 'media', keywords: ['joystick', 'arcade', '摇杆', '游戏'] },
  { char: '🎲', label: '随机抽选', category: 'media', keywords: ['dice', 'random', '骰子', '随机'] },
  { char: '🏆', label: '成就奖杯', category: 'media', keywords: ['trophy', 'win', '成就', '奖杯'] },
  { char: '🎙️', label: '播客录制', category: 'media', keywords: ['podcast', 'studio', '播客', '录音'] },
  { char: '📻', label: '电台广播', category: 'media', keywords: ['radio', 'fm', '电台', '广播'] },
  { char: '🎞️', label: '胶片素材', category: 'media', keywords: ['film', 'footage', '视频', '胶片'] },
  { char: '📹', label: '屏幕录制', category: 'media', keywords: ['record', 'camcorder', '录屏', '录像'] },
  { char: '🖍️', label: '屏幕标注', category: 'media', keywords: ['crayon', 'annotate', '标注', '画笔'] },
  { char: '🪩', label: '氛围灯效', category: 'media', keywords: ['disco', 'light', '灯光', '特效'] },
  { char: '🎹', label: '音频制作', category: 'media', keywords: ['piano', 'midi', '编曲', '音效'] },

  // 开发极客 dev (32)
  { char: '🧑‍💻', label: '程序员', category: 'dev', keywords: ['coder', 'dev', '开发', '编程'] },
  { char: '🐛', label: 'Bug 调试', category: 'dev', keywords: ['bug', 'debug', '调试', '排错'] },
  { char: '🤖', label: 'AI 机器人', category: 'dev', keywords: ['bot', 'ai', 'agent', '机器人', '人工智能'] },
  { char: '🧠', label: '深度思考', category: 'dev', keywords: ['brain', 'ai', 'llm', '大模型', '思考'] },
  { char: '⚙️', label: '编译构建', category: 'dev', keywords: ['build', 'config', '编译', '构建'] },
  { char: '🔧', label: '修复扳手', category: 'dev', keywords: ['fix', 'wrench', '修复', '调试'] },
  { char: '🔩', label: '底层参数', category: 'dev', keywords: ['param', 'bolt', '底层', '参数'] },
  { char: '🧪', label: '单元测试', category: 'dev', keywords: ['test', 'lab', '测试', '实验'] },
  { char: '🧬', label: '核心算法', category: 'dev', keywords: ['core', 'dna', '算法', '核心'] },
  { char: '🔬', label: '性能剖析', category: 'dev', keywords: ['profile', 'inspect', '检查', '分析'] },
  { char: '📡', label: '网络请求', category: 'dev', keywords: ['api', 'network', '网络', '信号'] },
  { char: '🛰️', label: '远程连接', category: 'dev', keywords: ['ssh', 'remote', '远程', '代理'] },
  { char: '🔌', label: '插件扩展', category: 'dev', keywords: ['plugin', 'ext', '插件', '接口'] },
  { char: '🔋', label: '满血状态', category: 'dev', keywords: ['battery', 'full', '电量', '性能'] },
  { char: '🪫', label: '节能模式', category: 'dev', keywords: ['low', 'battery', '低功耗', '节能'] },
  { char: '💽', label: '镜像文件', category: 'dev', keywords: ['iso', 'disc', '镜像', '光盘'] },
  { char: '💿', label: '安装盘', category: 'dev', keywords: ['cd', 'install', '安装', '光盘'] },
  { char: '🧱', label: '模块组件', category: 'dev', keywords: ['module', 'block', '模块', '组件'] },
  { char: '🪜', label: '代理梯子', category: 'dev', keywords: ['proxy', 'vpn', '梯子', '代理'] },
  { char: '🛡️', label: '安全防护', category: 'dev', keywords: ['shield', 'security', '安全', '防御'] },
  { char: '🔐', label: '加密签名', category: 'dev', keywords: ['encrypt', 'token', '加密', '密钥'] },
  { char: '📜', label: '脚本日志', category: 'dev', keywords: ['script', 'log', '脚本', '日志'] },
  { char: '📐', label: '像素标尺', category: 'dev', keywords: ['ruler', 'ui', '像素', '对齐'] },
  { char: '🧰', label: '开发工具箱', category: 'dev', keywords: ['toolbox', 'sdk', '工具箱'] },
  { char: '⚗️', label: '沙盒实验', category: 'dev', keywords: ['sandbox', 'exp', '沙盒', '实验'] },
  { char: '🔭', label: '日志观测', category: 'dev', keywords: ['observe', 'trace', '监控', '追踪'] },
  { char: '🗜️', label: '压缩优化', category: 'dev', keywords: ['compress', 'zip', '压缩', '精简'] },
  { char: '🪙', label: 'Token 配额', category: 'dev', keywords: ['token', 'quota', '配额', '额度'] },
  { char: '🧩', label: '扩展积木', category: 'dev', keywords: ['extension', 'puzzle', '扩展', '拼图'] },
  { char: '🛸', label: '极客实验', category: 'dev', keywords: ['ufo', 'beta', '极客', '黑科技'] },
  { char: '🦾', label: '自动化宏', category: 'dev', keywords: ['auto', 'macro', '自动化', '脚本'] },
  { char: '⚡', label: '热重载', category: 'dev', keywords: ['hmr', 'hot', '热更新', '闪电'] },

  // 符号状态 symbol (34)
  { char: '✅', label: '已完成', category: 'symbol', keywords: ['done', 'ok', '完成', '通过'] },
  { char: '❌', label: '关闭取消', category: 'symbol', keywords: ['close', 'cancel', '关闭', '取消'] },
  { char: '⚠️', label: '警告注意', category: 'symbol', keywords: ['warn', 'alert', '警告', '注意'] },
  { char: '❗', label: '重要提醒', category: 'symbol', keywords: ['important', '重要', '感叹号'] },
  { char: '❓', label: '帮助疑问', category: 'symbol', keywords: ['help', 'faq', '帮助', '疑问'] },
  { char: 'ℹ️', label: '详情信息', category: 'symbol', keywords: ['info', 'about', '信息', '详情'] },
  { char: '➕', label: '新增添加', category: 'symbol', keywords: ['add', 'plus', '新增', '加号'] },
  { char: '➖', label: '减少移除', category: 'symbol', keywords: ['minus', 'remove', '减少', '减号'] },
  { char: '⭐', label: '星标置顶', category: 'symbol', keywords: ['star', 'favorite', '星星', '收藏'] },
  { char: '🌟', label: '高光推荐', category: 'symbol', keywords: ['glow', 'featured', '闪亮', '推荐'] },
  { char: '🔥', label: '常用高频', category: 'symbol', keywords: ['fire', 'hot', '热门', '高频'] },
  { char: '💡', label: '创意灵感', category: 'symbol', keywords: ['idea', 'tip', '灵感', '灯泡'] },
  { char: '❤️', label: '红心收藏', category: 'symbol', keywords: ['heart', 'love', '喜欢', '红心'] },
  { char: '💜', label: '紫心主题', category: 'symbol', keywords: ['purple', 'theme', '紫心', '主题'] },
  { char: '💙', label: '蓝心偏好', category: 'symbol', keywords: ['blue', 'heart', '蓝心'] },
  { char: '💚', label: '绿心健康', category: 'symbol', keywords: ['green', 'ok', '绿心', '正常'] },
  { char: '🟢', label: '在线运行', category: 'symbol', keywords: ['online', 'green', '在线', '运行中'] },
  { char: '🟡', label: '待机等待', category: 'symbol', keywords: ['idle', 'yellow', '待机', '黄色'] },
  { char: '🔴', label: '录制停止', category: 'symbol', keywords: ['record', 'red', '录制', '红点'] },
  { char: '🔵', label: '蓝点标记', category: 'symbol', keywords: ['blue', 'dot', '蓝点'] },
  { char: '🟣', label: '紫点标记', category: 'symbol', keywords: ['purple', 'dot', '紫点'] },
  { char: '⬆️', label: '向上滚动', category: 'symbol', keywords: ['up', 'top', '向上', '置顶'] },
  { char: '⬇️', label: '向下滚动', category: 'symbol', keywords: ['down', 'bottom', '向下', '底部'] },
  { char: '⬅️', label: '返回上一步', category: 'symbol', keywords: ['left', 'back', '向左', '返回'] },
  { char: '➡️', label: '前往下一步', category: 'symbol', keywords: ['right', 'next', '向右', '前进'] },
  { char: '🔀', label: '交叉切换', category: 'symbol', keywords: ['switch', 'toggle', '切换'] },
  { char: '🔁', label: '循环切换', category: 'symbol', keywords: ['cycle', 'loop', '轮换'] },
  { char: '💯', label: '满分状态', category: 'symbol', keywords: ['100', 'perfect', '满分', '完美'] },
  { char: '🚩', label: '里程碑', category: 'symbol', keywords: ['flag', 'milestone', '旗帜', '标记'] },
  { char: '🛑', label: '强制停止', category: 'symbol', keywords: ['stop', 'halt', '停止', '终止'] },
  { char: '♻️', label: '循环回收', category: 'symbol', keywords: ['recycle', 'clean', '回收', '清理'] },
  { char: '🆗', label: '确认 OK', category: 'symbol', keywords: ['ok', 'confirm', '确认'] },
  { char: '🆕', label: '全新功能', category: 'symbol', keywords: ['new', '新建', '最新'] },
  { char: '🔝', label: '回到顶部', category: 'symbol', keywords: ['top', '置顶', '顶部'] },

  // 日常心情 life (32)
  { char: '☕', label: '咖啡休息', category: 'life', keywords: ['coffee', 'break', '咖啡', '休息'] },
  { char: '🍵', label: '喝茶摸鱼', category: 'life', keywords: ['tea', 'relax', '喝茶', '休息'] },
  { char: '🥤', label: '快乐水', category: 'life', keywords: ['drink', 'cola', '饮料', '可乐'] },
  { char: '🍕', label: '点餐午饭', category: 'life', keywords: ['pizza', 'food', '披萨', '外卖'] },
  { char: '🍔', label: '快餐汉堡', category: 'life', keywords: ['burger', 'food', '汉堡', '吃饭'] },
  { char: '🍜', label: '干饭面条', category: 'life', keywords: ['noodle', 'lunch', '面条', '干饭'] },
  { char: '🍉', label: '吃瓜群众', category: 'life', keywords: ['watermelon', '吃瓜', '夏天'] },
  { char: '☀️', label: '晴天浅色', category: 'life', keywords: ['sun', 'day', '太阳', '白天'] },
  { char: '🌙', label: '夜间模式', category: 'life', keywords: ['moon', 'night', '月亮', '夜晚'] },
  { char: '🌈', label: '好心情', category: 'life', keywords: ['rainbow', 'happy', '彩虹', '心情'] },
  { char: '🌊', label: '心流沉浸', category: 'life', keywords: ['wave', 'flow', '海浪', '心流'] },
  { char: '🍀', label: '幸运草', category: 'life', keywords: ['clover', 'luck', '幸运', '四叶草'] },
  { char: '🌸', label: '樱花主题', category: 'life', keywords: ['sakura', 'flower', '樱花', '粉色'] },
  { char: '🌵', label: '自律打卡', category: 'life', keywords: ['cactus', 'plant', '仙人掌', '桌面'] },
  { char: '🐱', label: '猫猫摸鱼', category: 'life', keywords: ['cat', 'cute', '猫', '宠物'] },
  { char: '🐶', label: '狗狗陪伴', category: 'life', keywords: ['dog', 'cute', '狗', '宠物'] },
  { char: '🦊', label: '小狐狸', category: 'life', keywords: ['fox', '狐狸'] },
  { char: '🐼', label: '熊猫国宝', category: 'life', keywords: ['panda', '熊猫'] },
  { char: '🦉', label: '熬夜加班', category: 'life', keywords: ['owl', 'night', '猫头鹰', '熬夜'] },
  { char: '😎', label: '酷炫大佬', category: 'life', keywords: ['cool', 'sunglasses', '墨镜', '酷'] },
  { char: '🥳', label: '庆祝搞定', category: 'life', keywords: ['party', 'celebrate', '庆祝', '搞定'] },
  { char: '🤔', label: '思考问题', category: 'life', keywords: ['think', 'hmm', '思考', '疑问'] },
  { char: '😴', label: '休眠待机', category: 'life', keywords: ['sleep', 'zzz', '休眠', '睡觉'] },
  { char: '🤯', label: '头脑风暴', category: 'life', keywords: ['mindblown', 'idea', '脑暴', '震撼'] },
  { char: '👍', label: '点赞支持', category: 'life', keywords: ['thumb', 'good', '赞', '好'] },
  { char: '👏', label: '鼓掌致意', category: 'life', keywords: ['clap', 'bravo', '鼓掌', '棒'] },
  { char: '🙏', label: '拜托感谢', category: 'life', keywords: ['pray', 'thanks', '感谢', '拜托'] },
  { char: '💪', label: '加油冲刺', category: 'life', keywords: ['muscle', 'power', '加油', '冲刺'] },
  { char: '🎉', label: '撒花庆祝', category: 'life', keywords: ['tada', 'party', '撒花', '发布'] },
  { char: '🎁', label: '惊喜盲盒', category: 'life', keywords: ['gift', 'box', '礼物', '彩蛋'] },
  { char: '🏠', label: '回到主页', category: 'life', keywords: ['home', 'house', '家', '下班'] },
  { char: '✈️', label: '摸鱼出游', category: 'life', keywords: ['plane', 'travel', '飞机', '旅行'] },
];

/**
 * 规范化 6 位 HEX 颜色字符串（支持 URL 编码如 %23rrggbb），非法值返回 null。
 */
export function normalizeHexColor(raw?: string | null): string | null {
  if (typeof raw !== 'string') return null;
  let decoded = raw;
  try {
    decoded = decodeURIComponent(raw);
  } catch {
    decoded = raw;
  }
  const trimmed = decoded.trim();
  if (!/^#[0-9a-fA-F]{6}$/.test(trimmed)) return null;
  return trimmed.toLowerCase();
}

function splitIconQuery(body: string): { id: string; colorParam?: string } {
  const qIndex = body.indexOf('?');
  if (qIndex === -1) {
    return { id: body.trim() };
  }
  const id = body.slice(0, qIndex).trim();
  const query = body.slice(qIndex + 1);
  let colorParam: string | undefined;
  for (const pair of query.split('&')) {
    if (!pair) continue;
    const eqIndex = pair.indexOf('=');
    const key = (eqIndex === -1 ? pair : pair.slice(0, eqIndex)).trim();
    if (key === 'color') {
      colorParam = eqIndex === -1 ? '' : pair.slice(eqIndex + 1).trim();
      break;
    }
  }
  return { id, colorParam };
}

/**
 * 解析动作图标字符串（lucide:<id>[?color=#rrggbb]、brand:<id>[?color=brand|#rrggbb]、iconfile:<filename> 或纯文本/Emoji）。
 * 若内置图标 ID 未命中，则安全回退为文本兜底，确保渲染层不会崩溃。
 */
export function parseIconValue(value?: string): ParsedIcon {
  const trimmed = typeof value === 'string' ? value.trim() : '';
  if (!trimmed) {
    return { kind: 'text', text: '' };
  }

  if (trimmed.startsWith('lucide:')) {
    const { id, colorParam } = splitIconQuery(trimmed.slice('lucide:'.length));
    const component = LUCIDE_ICON_MAP[id];
    if (component) {
      const customColor = normalizeHexColor(colorParam);
      if (customColor) {
        return { kind: 'lucide', id, component, colorMode: 'custom', customColor };
      }
      return { kind: 'lucide', id, component, colorMode: 'theme' };
    }
    return { kind: 'text', text: id ? id.slice(0, 2) : '•' };
  }

  if (trimmed.startsWith('brand:')) {
    const { id, colorParam } = splitIconQuery(trimmed.slice('brand:'.length));
    const brand = BRAND_ICON_MAP[id];
    if (brand) {
      if (colorParam === 'brand') {
        return { kind: 'brand', id, brand, colorMode: 'brand' };
      }
      const customColor = normalizeHexColor(colorParam);
      if (customColor) {
        return { kind: 'brand', id, brand, colorMode: 'custom', customColor };
      }
      return { kind: 'brand', id, brand, colorMode: 'theme' };
    }
    return { kind: 'text', text: id ? id.slice(0, 2).toUpperCase() : '•' };
  }

  if (trimmed.startsWith('iconfile:')) {
    const filename = trimmed.slice('iconfile:'.length).trim();
    if (filename) {
      return { kind: 'iconfile', filename };
    }
    return { kind: 'text', text: '•' };
  }

  return { kind: 'text', text: trimmed };
}

/**
 * 构造 Lucide 图标协议字符串，存在合法 HEX 颜色时附带 ?color=#rrggbb。
 */
export function buildLucideIconValue(id: string, customColor?: string | null): string {
  const hex = normalizeHexColor(customColor);
  return hex ? `lucide:${id}?color=${hex}` : `lucide:${id}`;
}

/**
 * 构造品牌图标协议字符串，支持随主题（省略 query）、官方原色（?color=brand）或自定义固定 HEX。
 */
export function buildBrandIconValue(id: string, colorOption?: 'theme' | 'brand' | string | null): string {
  if (colorOption === 'brand') {
    return `brand:${id}?color=brand`;
  }
  const hex = normalizeHexColor(colorOption);
  return hex ? `brand:${id}?color=${hex}` : `brand:${id}`;
}

/**
 * 获取 Lucide 图标所属分类的默认建议色值。
 */
export function getLucideDefaultColor(entry: LucideIconEntry): string {
  return LUCIDE_CATEGORY_COLORS[entry.category] ?? '#2563eb';
}

/**
 * 解析图标配置中的显式颜色（官方品牌色或自定义固定 HEX）；随主题单色或文本/文件图标返回 null。
 */
export function getIconResolvedHex(value?: string): string | null {
  const parsed = parseIconValue(value);
  if (parsed.kind === 'brand' && parsed.colorMode === 'brand') {
    return parsed.brand.brandColor;
  }
  if ((parsed.kind === 'lucide' || parsed.kind === 'brand') && parsed.colorMode === 'custom') {
    return parsed.customColor ?? null;
  }
  return null;
}

/**
 * 获取图标值的中文可读展示标签。
 */
export function getIconDisplayLabel(value?: string): string {
  const trimmed = typeof value === 'string' ? value.trim() : '';
  if (!trimmed) return '未设置';

  const parsed = parseIconValue(trimmed);
  if (parsed.kind === 'lucide') {
    return LUCIDE_ENTRY_MAP[parsed.id]?.label ?? (parsed.id || '未知图标');
  }
  if (parsed.kind === 'brand') {
    return parsed.brand.label;
  }
  if (parsed.kind === 'iconfile') {
    return '自定义图标';
  }

  if (trimmed.startsWith('lucide:')) {
    const { id } = splitIconQuery(trimmed.slice('lucide:'.length));
    return id || '未知图标';
  }
  if (trimmed.startsWith('brand:')) {
    const { id } = splitIconQuery(trimmed.slice('brand:'.length));
    return id || '未知品牌图标';
  }
  if (trimmed.startsWith('iconfile:')) {
    return '未设置';
  }

  return parsed.text;
}
