import { reactive, onUnmounted } from 'vue'
import type { PhysicsConfig } from '../types'

interface RadialInputOptions {
    radii?: {
        deadzone?: number;
        settle?: number;
        maxInput?: number;
    };
    falloffDelay?: number;
    decayRate?: number;
    moveSpeed?: number;
    fallbacks?: {
        fallBackTimeMs?: number;
        delayBeforeFallbackMs?: number;
    };
}

export function useRadialInput(options: RadialInputOptions | PhysicsConfig = {}) {
    const state = reactive({
        coords: { x: 0, y: 0 }
    });
    
    let animationFrameId: number | null = null;
    let isRunning = false;
    let lastInputTimestamp: number = 0;
    let rawX = 0;
    let rawY = 0;

    const handleMove = (dx: number, dy: number): void => {
        const speed = options.moveSpeed ?? 1.5;
        rawX += dx * speed;
        rawY += dy * speed;
        lastInputTimestamp = Date.now();
    };

    const reset = (): void => {
        rawX = 0;
        rawY = 0;
        state.coords.x = 0;
        state.coords.y = 0;
    };

    const updateLoop = (): void => {
        if (!isRunning) return;
        const now = Date.now();

        const settle = options.radii?.settle ?? 75;
        const maxInput = options.radii?.maxInput ?? 130;
        const falloffDelay = options.falloffDelay ?? options.fallbacks?.delayBeforeFallbackMs ?? 200;
        const decayRate = options.decayRate ?? 0.08;

        const maxInputSq = maxInput ** 2;
        const settleSq = settle ** 2;

        let distanceSq = rawX ** 2 + rawY ** 2;

        // 超过最大输入限制时，截断到 maxInput
        if (distanceSq > maxInputSq) {
            const currentDistance = Math.sqrt(distanceSq);
            if (currentDistance > 0) {
                const ratio = maxInput / currentDistance;
                rawX *= ratio;
                rawY *= ratio;
                distanceSq = maxInputSq;
            }
        }

        // 停止输入超过延迟时间后，若处于黄区（大于 settle 半径），平滑回落至 settle 圈
        if (now - lastInputTimestamp > falloffDelay) {
            if (distanceSq > settleSq) {
                const curDist = Math.sqrt(distanceSq);
                const nextDist = Math.max(settle, curDist * (1 - decayRate));
                const ratio = nextDist / curDist;
                rawX *= ratio;
                rawY *= ratio;
            }
        }

        if (state.coords.x !== rawX || state.coords.y !== rawY) {
            state.coords.x = rawX;
            state.coords.y = rawY;
        }
        
        animationFrameId = requestAnimationFrame(updateLoop);
    };

    const start = (): void => {
        if (!isRunning) {
            isRunning = true;
            animationFrameId = requestAnimationFrame(updateLoop);
        }
    };

    const stop = (): void => {
        isRunning = false;
        if (animationFrameId !== null) {
            cancelAnimationFrame(animationFrameId);
            animationFrameId = null;
        }
    };

    // 组件卸载时，清除动画帧，防止内存泄漏
    onUnmounted(() => {
        stop();
    });

    start(); // 自动启动循环

    return { 
        state, 
        config: options, 
        handleMove, 
        reset, 
        start, 
        stop, 
        cleanup: stop 
    };
}
