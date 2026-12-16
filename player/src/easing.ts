/**
 * Easing: how far a transition has moved, given how far through its transition window it is. Pure, so the frame stays a
 * function of `t`.
 */

/** Cubic ease-in-out of `progress`, from 0 to 1: 0 at 0, 1 at 1, slow at both ends and symmetric about the middle. */
export function eased(progress: number): number {
    return progress < 0.5 ? 4 * progress ** 3 : 1 - (2 - 2 * progress) ** 3 / 2;
}
