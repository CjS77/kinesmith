/**
 * The touch: a blue ripple where the viewer touches the screen. It is centred on the element touched, which must be
 * positioned, and is the same on every device: a device appends it to its target. Worked out from the video time alone.
 */

/** How long a touch lasts, in seconds. */
export const TOUCH_S = 0.6;

/** The radius a ripple grows to, in pixels. */
const RIPPLE_RADIUS_PX = 48;

/** How opaque a ripple is as it starts. */
const RIPPLE_OPACITY = 0.6;

/** A ripple's size and strength at one moment. */
export interface Ripple {
    radius_px: number;
    opacity: number;
}

/** The ripple `progress` of the way through a touch, from 0 to 1: it grows out, easing, and fades as it goes. */
export function ripple(progress: number): Ripple {
    return { radius_px: RIPPLE_RADIUS_PX * (1 - (1 - progress) ** 2), opacity: RIPPLE_OPACITY * (1 - progress) };
}

/** The ripple of a touch that started at video time `start_s`, at `t`, or nothing outside the touch. */
export function drawTouch(start_s: number, t: number): HTMLElement | undefined {
    const progress = (t - start_s) / TOUCH_S;
    if (progress < 0 || progress >= 1) {
        return undefined;
    }
    const { radius_px, opacity } = ripple(progress);
    const touch = document.createElement("div");
    touch.className = "touch";
    touch.style.width = touch.style.height = `${2 * radius_px}px`;
    touch.style.opacity = `${opacity}`;
    return touch;
}
