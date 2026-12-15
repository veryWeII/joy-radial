export type BreakGuardPhase =
  | 'disabled'
  | 'working'
  | 'paused'
  | 'rolling_back'
  | 'snoozed'
  | 'break_required'
  | 'manual_paused'

export interface BreakGuardConfig {
  enabled: boolean
  workMinutes: number
  warningSeconds: number
  pauseIdleSeconds: number
  rollbackIdleSeconds: number
  breakReleaseSeconds: number
  snoozeMinutes: number
  maxSnoozeCount: number
  curtainIntensity: number
}

export interface BreakGuardStatus {
  enabled: boolean
  phase: BreakGuardPhase | string
  workedSeconds: number
  workTargetSeconds: number
  idleSeconds: number
  overtimeSeconds: number
  breakIdleSeconds: number
  breakReleaseSeconds: number
  snoozeRemainingSeconds: number
  snoozeCount: number
  maxSnoozeCount: number
  canSnooze: boolean
  curtainIntensity: number
  curtainLevel?: number
  curtainMaxLevel?: number
  curtainRetreating?: boolean
  isPreview: boolean
  warningSentForCycle: boolean
}

export const DEFAULT_BREAK_GUARD_CONFIG: BreakGuardConfig = {
  enabled: false,
  workMinutes: 30,
  warningSeconds: 60,
  pauseIdleSeconds: 60,
  rollbackIdleSeconds: 120,
  breakReleaseSeconds: 45,
  snoozeMinutes: 2,
  maxSnoozeCount: 3,
  curtainIntensity: 0.75,
}

export const DEFAULT_BREAK_GUARD_STATUS: BreakGuardStatus = {
  enabled: false,
  phase: 'disabled',
  workedSeconds: 0,
  workTargetSeconds: 30 * 60,
  idleSeconds: 0,
  overtimeSeconds: 0,
  breakIdleSeconds: 0,
  breakReleaseSeconds: 45,
  snoozeRemainingSeconds: 0,
  snoozeCount: 0,
  maxSnoozeCount: 3,
  canSnooze: false,
  curtainIntensity: 0.75,
  curtainLevel: 0,
  curtainMaxLevel: 60,
  curtainRetreating: false,
  isPreview: false,
  warningSentForCycle: false,
}

export function normalizeBreakGuardPhase(phase: string | undefined | null): BreakGuardPhase {
  switch (phase) {
    case 'working':
      return 'working'
    case 'paused':
      return 'paused'
    case 'rolling_back':
    case 'rollingBack':
      return 'rolling_back'
    case 'snoozed':
      return 'snoozed'
    case 'break_required':
    case 'breakRequired':
      return 'break_required'
    case 'manual_paused':
    case 'manualPaused':
      return 'manual_paused'
    case 'disabled':
    default:
      return 'disabled'
  }
}

export function isBreakGuardManualPaused(phase: string | undefined | null): boolean {
  return normalizeBreakGuardPhase(phase) === 'manual_paused'
}

export function getRemainingSnoozes(
  status: Pick<BreakGuardStatus, 'snoozeCount' | 'maxSnoozeCount'>,
): number {
  return Math.max(0, (status.maxSnoozeCount ?? 0) - (status.snoozeCount ?? 0))
}

export function getBreakGuardPhaseLabel(
  phase: string | undefined | null,
  warningSentForCycle = false,
): string {
  switch (normalizeBreakGuardPhase(phase)) {
    case 'working':
      return warningSentForCycle ? '即将到达休息时间' : '工作中'
    case 'paused':
      return '无操作暂停'
    case 'rolling_back':
      return '空闲回退中'
    case 'snoozed':
      return '已延后提醒'
    case 'break_required':
      return '休息提醒中'
    case 'manual_paused':
      return '已暂停'
    case 'disabled':
    default:
      return '未启用'
  }
}

export function formatDuration(totalSeconds: number): string {
  const safeSeconds = Math.max(0, Math.floor(Number.isFinite(totalSeconds) ? totalSeconds : 0))
  const hours = Math.floor(safeSeconds / 3600)
  const minutes = Math.floor((safeSeconds % 3600) / 60)
  const seconds = safeSeconds % 60
  const mm = String(minutes).padStart(2, '0')
  const ss = String(seconds).padStart(2, '0')
  if (hours > 0) {
    return `${hours}:${mm}:${ss}`
  }
  return `${mm}:${ss}`
}

export function clampNumber(value: number, min: number, max: number): number {
  if (!Number.isFinite(value)) return min
  return Math.min(max, Math.max(min, value))
}
