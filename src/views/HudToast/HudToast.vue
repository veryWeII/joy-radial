<template>
  <div class="hud-container">
    <transition name="hud-fade" @after-leave="onAfterLeave">
      <div
        v-if="visible"
        class="hud-capsule"
        :class="{ 'is-enabled': isEnabled, 'is-disabled': !isEnabled, 'bump': isBumping }"
      >
        <!-- 发光状态点 -->
        <div class="hud-dot">
          <div class="hud-dot-inner"></div>
          <div class="hud-dot-ring"></div>
        </div>

        <!-- 状态文本 -->
        <div class="hud-content">
          <span class="hud-title">
            {{ customTitle || (isEnabled ? '轮盘已启用' : '轮盘已停用') }}
          </span>
          <span class="hud-hint">
            {{ customHint || (isEnabled ? '长按 ~ 呼出' : '~ 正常输入') }}
          </span>
        </div>
      </div>
    </transition>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, onUnmounted, nextTick } from 'vue'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { invoke } from '@tauri-apps/api/core'

interface HudToastPayload {
  enabled?: boolean
  title?: string
  hint?: string
}

const visible = ref(false)
const isEnabled = ref(true)
const customTitle = ref<string | null>(null)
const customHint = ref<string | null>(null)
const isBumping = ref(false)
let hideTimer: ReturnType<typeof setTimeout> | null = null
let unlistenFn: UnlistenFn | null = null

function triggerToast(payload: HudToastPayload) {
  isEnabled.value = payload.enabled ?? true
  customTitle.value = payload.title || null
  customHint.value = payload.hint || null
  visible.value = true
  // 触发微弹性跳动反馈
  isBumping.value = false
  void nextTick(() => {
    isBumping.value = true
  })

  // 防抖重置 1.5 秒淡出定时器
  if (hideTimer) {
    clearTimeout(hideTimer)
    hideTimer = null
  }

  hideTimer = setTimeout(() => {
    visible.value = false
  }, 1500)
}

function onAfterLeave() {
  customTitle.value = null
  customHint.value = null
  // 淡出动画完全结束后，通知后端隐藏原生窗口
  invoke('hide_hud_toast').catch(() => {})
}

onMounted(async () => {
  try {
    unlistenFn = await listen<HudToastPayload>('hud-toast', (event) => {
      triggerToast(event.payload)
    })
  } catch (err) {
    console.error('[HudToast] Failed to subscribe to hud-toast event:', err)
  }
})

onUnmounted(() => {
  if (unlistenFn) {
    unlistenFn()
    unlistenFn = null
  }
  if (hideTimer) {
    clearTimeout(hideTimer)
    hideTimer = null
  }
})
</script>

<style scoped>
.hud-container {
  width: 100vw;
  height: 100vh;
  display: flex;
  align-items: center;
  justify-content: center;
  box-sizing: border-box;
  padding: 4px;
  background: transparent !important;
  border: none;
  pointer-events: none;
  overflow: hidden;
  user-select: none;
  -webkit-user-select: none;
}

.hud-capsule {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  padding: 8px 18px 8px 14px;
  background: rgba(20, 20, 30, 0.95);
  border: 1px solid rgba(255, 255, 255, 0.16);
  border-radius: 9999px;
  box-shadow: 0 4px 16px rgba(0, 0, 0, 0.4);
  color: #ffffff;
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "PingFang SC", "Microsoft YaHei", sans-serif;
  transform-origin: center center;
  will-change: transform, opacity;
}

/* 原地微弹性跳动 */
.hud-capsule.bump {
  animation: hud-pop 0.28s cubic-bezier(0.175, 0.885, 0.32, 1.275);
}

@keyframes hud-pop {
  0% {
    transform: scale(0.94);
  }
  60% {
    transform: scale(1.03);
  }
  100% {
    transform: scale(1.0);
  }
}

/* 发光状态点 */
.hud-dot {
  position: relative;
  width: 10px;
  height: 10px;
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.hud-dot-inner {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  transition: background-color 0.2s ease, box-shadow 0.2s ease;
}

.hud-dot-ring {
  position: absolute;
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
  border-radius: 50%;
  opacity: 0;
  transition: opacity 0.2s ease;
}

/* 启用态 */
.hud-capsule.is-enabled .hud-dot-inner {
  background-color: #10b981;
  box-shadow: 0 0 10px #10b981, 0 0 4px #34d399;
}

.hud-capsule.is-enabled .hud-dot-ring {
  border: 1px solid rgba(16, 185, 129, 0.6);
  opacity: 0.8;
  animation: hud-pulse 1.8s infinite cubic-bezier(0.4, 0, 0.6, 1);
}

/* 停用态 */
.hud-capsule.is-disabled .hud-dot-inner {
  background-color: #94a3b8;
  box-shadow: 0 0 6px rgba(148, 163, 184, 0.4);
}

.hud-capsule.is-disabled .hud-dot-ring {
  opacity: 0;
  animation: none;
}

@keyframes hud-pulse {
  0% {
    transform: scale(0.9);
    opacity: 0.8;
  }
  70% {
    transform: scale(1.6);
    opacity: 0;
  }
  100% {
    transform: scale(1.6);
    opacity: 0;
  }
}

/* 文本区域 */
.hud-content {
  display: flex;
  align-items: baseline;
  gap: 8px;
  white-space: nowrap;
  max-width: 230px;
  overflow: hidden;
}

.hud-title {
  font-size: 13px;
  font-weight: 600;
  color: rgba(255, 255, 255, 0.95);
  letter-spacing: 0.2px;
  flex-shrink: 0;
}

.hud-hint {
  font-size: 11px;
  font-weight: 400;
  color: rgba(255, 255, 255, 0.6);
  letter-spacing: 0.1px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
/* Vue 过渡动画 */
.hud-fade-enter-active {
  transition: opacity 0.2s cubic-bezier(0.16, 1, 0.3, 1), transform 0.2s cubic-bezier(0.16, 1, 0.3, 1);
}

.hud-fade-leave-active {
  transition: opacity 0.3s cubic-bezier(0.4, 0, 1, 1), transform 0.3s cubic-bezier(0.4, 0, 1, 1);
}

.hud-fade-enter-from {
  opacity: 0;
  transform: translateY(8px) scale(0.95);
}

.hud-fade-leave-to {
  opacity: 0;
  transform: translateY(6px) scale(0.95);
}
</style>
