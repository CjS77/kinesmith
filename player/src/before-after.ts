/**
 * Before and after, for a `pages` scene with `before`: each page cross-fades in place from its picture in the `before`
 * PDF to its new one, every page at once. The old pages show for the first 40% of the scene, the fade takes 1 s, and the
 * new pages show for the rest.
 */
import type { Storyboard } from "./documents.js";

/** How far through the scene the fade starts. */
const FADE_START = 0.4;
/** How long the fade takes. */
const FADE_S = 1;

/** The new pages' opacity, from 0 to 1, `progress` of the way through a scene `sceneLength_s` long. */
export function beforeAfter(progress: number, sceneLength_s: number): number {
    return Math.min(Math.max(((progress - FADE_START) * sceneLength_s) / FADE_S, 0), 1);
}

/** The `before` PDF's page pictures each `pages` scene with one shows: the same pages as its `file`. */
export function beforePictures(storyboard: Storyboard): { file: string; page: number }[] {
    return storyboard.scenes.flatMap((scene) =>
        scene.kind === "pages" && scene.before !== undefined ? scene.pages.map((page) => ({ file: scene.before!, page })) : [],
    );
}

/** A page slot's pictures: the `before` picture underneath, then the drawn new `page` on top at `opacity`. */
export function crossFade(page: HTMLImageElement, beforeUrl: string, opacity: number): HTMLElement[] {
    const old = page.cloneNode() as HTMLImageElement;
    old.src = beforeUrl;
    page.style.opacity = String(opacity);
    return [old, page];
}
