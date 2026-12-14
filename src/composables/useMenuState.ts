// src/composables/useMenuState.ts
import { computed } from 'vue';
import { store, initState, syncState, switchWheel, switchSegmentItem } from '../store';
import type { Action, FlatSegment, WheelSegment } from '../types';

const segmentViewIds = new WeakMap<WheelSegment, string>();
let nextSegmentViewId = 1;

function getSegmentViewId(segment: WheelSegment) {
  let id = segmentViewIds.get(segment);
  if (!id) {
    id = `segment-${nextSegmentViewId}`;
    nextSegmentViewId += 1;
    segmentViewIds.set(segment, id);
  }
  return id;
}

const createClipboardAction = (
  type: 'CLIPBOARD_SAVE_SELECTION' | 'CLIPBOARD_SAVE_CLIPBOARD' | 'CLIPBOARD_CLEAR_SLOT',
  segmentIndex: number,
): Action => {
  const actionText = {
    CLIPBOARD_SAVE_SELECTION: { name: '保存选中文本', icon: '', clipboardSource: 'selection' as const },
    CLIPBOARD_SAVE_CLIPBOARD: { name: '保存剪贴板', icon: '', clipboardSource: 'clipboard' as const },
    CLIPBOARD_CLEAR_SLOT: { name: '清空当前槽位', icon: '🗑️', clipboardSource: undefined },
  }[type];

  return {
    name: actionText.name,
    icon: actionText.icon,
    type,
    wheelIndex: store.currentWheelIndex,
    segmentIndex,
    slotIndex: 0,
    clipboardSource: actionText.clipboardSource,
  };
};

const resolveClipboardSlotAction = (
  segment: WheelSegment,
  segmentIndex: number,
  slotIndex = store.segmentSelection[segmentIndex] ?? 0,
): Action => {
  const selectedItemIndex = ((slotIndex % 2) + 2) % 2;
  const savedAction = segment.items[0];

  if (!savedAction) {
    return selectedItemIndex === 1
      ? createClipboardAction('CLIPBOARD_SAVE_CLIPBOARD', segmentIndex)
      : createClipboardAction('CLIPBOARD_SAVE_SELECTION', segmentIndex);
  }

  return selectedItemIndex === 1
    ? createClipboardAction('CLIPBOARD_CLEAR_SLOT', segmentIndex)
    : savedAction;
};

export function useMenuState() {
  // --- 从 store 中暴露状态 ---
  const currentWheel = computed(() => {
    if (!store.menuConfig) return null;
    return store.menuConfig.wheels[store.currentWheelIndex];
  });

  // --- 核心：适配器/视图模型 ---
  const activeMenuItems = computed<FlatSegment[]>(() => {
    if (!currentWheel.value) return [];

    const isClipboard = currentWheel.value.kind === 'clipboard';

    return currentWheel.value.segments.map((segment, segmentIndex) => {
      const rawSelection = store.segmentSelection[segmentIndex] ?? 0;

      let actionCount = 0;
      let selectedActionIndex = 0;
      let prevActionName = '';
      let nextActionName = '';
      let rawAction: Action | undefined;

      if (isClipboard) {
        actionCount = 2;
        selectedActionIndex = ((rawSelection % 2) + 2) % 2;
        const slot0Action = resolveClipboardSlotAction(segment, segmentIndex, 0);
        const slot1Action = resolveClipboardSlotAction(segment, segmentIndex, 1);
        prevActionName = selectedActionIndex === 1 ? (slot0Action?.name || '') : '';
        nextActionName = selectedActionIndex === 0 ? (slot1Action?.name || '') : '';
        rawAction = selectedActionIndex === 0 ? slot0Action : slot1Action;
      } else {
        const count = segment.items.length;
        if (count <= 1) {
          actionCount = count;
          selectedActionIndex = 0;
          prevActionName = '';
          nextActionName = '';
        } else if (count === 2) {
          const idx = ((rawSelection % 2) + 2) % 2;
          actionCount = 2;
          selectedActionIndex = idx;
          prevActionName = idx === 1 ? (segment.items[0]?.name || '') : '';
          nextActionName = idx === 0 ? (segment.items[1]?.name || '') : '';
        } else {
          const idx = ((rawSelection % count) + count) % count;
          actionCount = count;
          selectedActionIndex = idx;
          prevActionName = segment.items[(idx - 1 + count) % count]?.name || '';
          nextActionName = segment.items[(idx + 1) % count]?.name || '';
        }
        rawAction = segment.items[selectedActionIndex];
      }

      const action = rawAction || { name: '空', icon: '', type: 'COMMAND', command: '' };

      let icon = '';
      if (isClipboard) {
        if (action.type === 'PASTE_TEXT') {
          icon = action.icon || '📝';
        } else if (action.type === 'CLIPBOARD_CLEAR_SLOT') {
          icon = action.icon || '🗑️';
        } else if (action.type === 'CLIPBOARD_SAVE_SELECTION' || action.type === 'CLIPBOARD_SAVE_CLIPBOARD') {
          icon = '';
        } else {
          icon = action.icon || '';
        }
      } else {
        if (!rawAction || !rawAction.type || (rawAction.type === 'COMMAND' && !rawAction.command && rawAction.name === '空')) {
          icon = '';
        } else if (rawAction.type === 'PASTE_TEXT') {
          icon = rawAction.icon || '📝';
        } else if (rawAction.icon) {
          icon = rawAction.icon;
        } else if (rawAction.name && rawAction.name !== '空') {
          icon = rawAction.name.substring(0, 2);
        } else {
          icon = '';
        }
      }

      return {
        id: getSegmentViewId(segment),
        label: segment.label,
        icon,
        action,
        actionCount,
        selectedActionIndex,
        prevActionName,
        nextActionName,
      };
    });
  });

  // --- 暴露方法 ---
  return {
    // 状态
    currentWheel,
    activeMenuItems,
    
    // 方法
    initState,
    syncState,
    switchWheel,
    switchSegmentItem,
  };
}
