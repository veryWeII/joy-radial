import { reactive } from 'vue';
import type { PhysicsConfig } from '../types';

export type PhysicsConfigPatch = Partial<Omit<PhysicsConfig, 'radii'>> & {
  radii?: Partial<PhysicsConfig['radii']>;
};

export const defaultPhysicsConfig: PhysicsConfig = {
  radii: {
    deadzone: 45,   // 白圈-死区半径 (10~80)
    settle: 75,     // 蓝圈-停靠激活半径 (40~150)
    maxInput: 130,  // 黄圈-最大输入半径 (80~250)
  },
  falloffDelay: 200,      // 黄区回落延迟 ms (0~500)
  decayRate: 0.08,        // 黄区回落衰减速度 (0.01~0.5)
  moveSpeed: 1.5,         // 基础灵敏度 (0.1~3.0)
  inescapableMargin: 5,   // 分区防抖容差角度 (0~15°)
  fallbacks: {
    fallBackTimeMs: 400,
    delayBeforeFallbackMs: 200,
  },
};

export const physicsConfig: PhysicsConfig = reactive({
  ...defaultPhysicsConfig,
  radii: { ...defaultPhysicsConfig.radii },
  fallbacks: { ...defaultPhysicsConfig.fallbacks },
});

export function updatePhysicsConfig(patch: PhysicsConfigPatch) {
  if (patch.radii) {
    Object.assign(physicsConfig.radii, patch.radii);
  }
  if (typeof patch.falloffDelay === 'number') physicsConfig.falloffDelay = patch.falloffDelay;
  if (typeof patch.decayRate === 'number') physicsConfig.decayRate = patch.decayRate;
  if (typeof patch.moveSpeed === 'number') physicsConfig.moveSpeed = patch.moveSpeed;
  if (typeof patch.inescapableMargin === 'number') physicsConfig.inescapableMargin = patch.inescapableMargin;
  if (patch.fallbacks) {
    if (!physicsConfig.fallbacks) physicsConfig.fallbacks = {};
    Object.assign(physicsConfig.fallbacks, patch.fallbacks);
  }
}

export function resetPhysicsConfig() {
  updatePhysicsConfig(defaultPhysicsConfig);
}
