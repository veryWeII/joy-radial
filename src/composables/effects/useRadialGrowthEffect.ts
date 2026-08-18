// 文件: src/composables/effects/useRadialGrowthEffect.ts (动画修复版 v2)

import { computed } from 'vue';

export function useRadialGrowthEffect(geometry: any, selectedIndex: any, theme: any) {
    
    const radialGrowthOffset = computed(() => {
        return selectedIndex.value !== -1 ? theme.animation.selectedRadialGrowth : 0;
    });

    const visualSegments = computed(() => {
        if (!geometry.value) return [];

        return geometry.value.map((item: any) => {
            const isSelected = item.index === selectedIndex.value;
            
            const startAngle = item.enter[0];
            const endAngle = item.enter[1];

            // --- 核心修正：半径现在基于固定的 theme 值，不再加上偏移量 ---
            // 选中的扇区会通过 <g> 的 transform 平移，视觉上实现生长，
            // 而不是通过改变自身的半径参数。
            const innerRadius = theme.radii.center;
            const outerRadius = theme.radii.outer;
            
            return {
                ...item,
                isSelected,
                visuals: { startAngle, endAngle, innerRadius, outerRadius }
            };
        });
    });

    return { visualSegments, radialGrowthOffset };
}