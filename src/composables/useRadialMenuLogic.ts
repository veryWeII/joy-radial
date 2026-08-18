import { ref, computed, toValue, ComputedRef } from 'vue';
import type { Segment, GeometrySegment, PhysicsConfig, ThemeConfig } from '../types';

export function useRadialMenuLogic(
  inputState: { coords: { x: number, y: number } }, 
  options: { items: ComputedRef<Segment[]>, physics: PhysicsConfig, theme: ThemeConfig }
) {
    const selectedIndex = ref(-1);

    const items = computed(() => toValue(options.items));
    const numItems = computed(() => items.value.length);
    const anglePerItem = computed(() => (numItems.value > 0 ? 360 / numItems.value : 0));
    const rotationOffset = computed(() => anglePerItem.value / 2);

    const geometry = computed<GeometrySegment[]>(() => {
        if (numItems.value === 0) return [];

        return items.value.map((item, i) => {
            const centerAngle = (i * anglePerItem.value - 90) + rotationOffset.value;
            const enterHalfAngle = anglePerItem.value / 2;
            const margin = typeof options.physics?.inescapableMargin === 'number' 
                ? options.physics.inescapableMargin 
                : (enterHalfAngle * ((options.theme?.selection?.inescapableZoneExpansionFactor ?? 1.25) - 1));
            const inescapableHalfAngle = enterHalfAngle + margin;
            
            return {
                ...item,
                index: i,
                centerAngle,
                enter: [centerAngle - enterHalfAngle, centerAngle + enterHalfAngle],
                inescapable: [centerAngle - inescapableHalfAngle, centerAngle + inescapableHalfAngle],
            };
        });
    });

    const isAngleBetween = (angle: number, start: number, end: number) => {
        start = (start + 360) % 360; end = (end + 360) % 360; angle = (angle + 360) % 360;
        if (start < end) return angle >= start && angle <= end;
        else return angle >= start || angle <= end;
    };

    const updateSelection = () => {
        if (geometry.value.length === 0) {
            selectedIndex.value = -1;
            return;
        }
        const coords = inputState.coords;
        const distanceSq = coords.x ** 2 + coords.y ** 2;
        const deadzone = options.physics?.radii?.deadzone ?? 45;
        if (distanceSq < deadzone ** 2) {
            selectedIndex.value = -1;
            return;
        }
        const angle = Math.atan2(coords.y, coords.x) * (180 / Math.PI);
        const currentSelection = selectedIndex.value >= 0 && selectedIndex.value < geometry.value.length
            ? geometry.value[selectedIndex.value]
            : geometry.value.find(g => g.index === selectedIndex.value);
        if (currentSelection && isAngleBetween(angle, currentSelection.inescapable[0], currentSelection.inescapable[1])) {
            return;
        }
        const newSelection = geometry.value.find(g => isAngleBetween(angle, g.enter[0], g.enter[1]));
        selectedIndex.value = newSelection ? newSelection.index : -1;
    };

    return { 
        state: { 
            get selectedIndex() { return selectedIndex.value },
        }, 
        geometry,
        updateSelection 
    };
}
