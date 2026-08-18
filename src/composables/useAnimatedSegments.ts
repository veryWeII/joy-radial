import { ref, watch, toValue, Ref, ComputedRef } from 'vue';
import { gsap } from 'gsap';
import { themeConfig as defaultThemeConfig } from '../config/theme';
import type { GeometrySegment, ThemeConfig } from '../types';

export function useAnimatedSegments(
  geometry: ComputedRef<GeometrySegment[]>, 
  selectedIndex: Ref<number>, 
  theme: Ref<ThemeConfig | null> | ComputedRef<ThemeConfig | null>
) {
    const animatedSegments = ref<(GeometrySegment & { isSelected: boolean, animatedInnerRadius: number, animatedOuterRadius: number })[]>([]);
    
    const createAnimatedSegment = (geoItem: GeometrySegment) => {
        const themeValue = toValue(theme) ?? defaultThemeConfig;
        return {
            ...geoItem,
            isSelected: false,
            visuals: {
                startAngle: geoItem.enter[0],
                endAngle: geoItem.enter[1],
            },
            animatedInnerRadius: themeValue.radii.center,
            animatedOuterRadius: themeValue.radii.outer,
        };
    };

    watch([geometry, () => toValue(theme)], ([newGeometry]) => {
        animatedSegments.value = newGeometry.map(createAnimatedSegment);
        
        const newIndex = toValue(selectedIndex);
        if (newIndex > -1 && animatedSegments.value[newIndex]) {
            const segment = animatedSegments.value[newIndex];
            const themeValue = toValue(theme) ?? defaultThemeConfig;
            segment.isSelected = true;
            segment.animatedInnerRadius = themeValue.radii.center + (themeValue.animation.selectedInnerRadiusGrowth || 0);
            segment.animatedOuterRadius = themeValue.radii.outer + (themeValue.animation.selectedOuterRadiusGrowth || 0);
        }
    }, { immediate: true, deep: true });

    watch(selectedIndex, (newIndex, oldIndex) => {
        const themeValue = toValue(theme) ?? defaultThemeConfig;

        if (oldIndex > -1 && animatedSegments.value[oldIndex]) {
            const segment = animatedSegments.value[oldIndex];
            segment.isSelected = false;
            gsap.to(segment, {
                duration: themeValue.animation.durationSeconds,
                ease: 'power2.out',
                animatedInnerRadius: themeValue.radii.center,
                animatedOuterRadius: themeValue.radii.outer,
            });
        }

        if (newIndex > -1 && animatedSegments.value[newIndex]) {
            const segment = animatedSegments.value[newIndex];
            segment.isSelected = true;
            gsap.to(segment, {
                duration: themeValue.animation.durationSeconds,
                ease: 'power2.out',
                animatedInnerRadius: themeValue.radii.center + (themeValue.animation.selectedInnerRadiusGrowth || 0),
                animatedOuterRadius: themeValue.radii.outer + (themeValue.animation.selectedOuterRadiusGrowth || 0),
            });
        }
    });

    return { animatedSegments };
}
