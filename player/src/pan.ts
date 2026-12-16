/**
 * The `pan` move of a `pages` scene: the pages drawn larger than the stage, so that one page is two-thirds of the stage's
 * width, with the view moving in a straight line from the top-left corner of the row (its labels and margin included) to
 * its bottom-right, eased in and out over the scene's length. The callouts are laid out from the pages' boxes, so they
 * move with their pages.
 */
import {
    type Box,
    drawPages,
    GAP,
    LABEL_GAP,
    LABEL_WIDTH,
    MARGIN,
    type PagesLayout,
    type PagesScene,
    type Side,
    type Size,
} from "./pages-scene.js";
import { STAGE_HEIGHT, STAGE_WIDTH } from "./stage.js";

/** A point on the row, in stage pixels from its top-left corner. */
export interface Point {
    x: number;
    y: number;
}

/** The width of the widest page, as a fraction of the stage's width. */
const PAGE_WIDTH = 2 / 3;

/**
 * The view's top-left corner on a row of size `row`, `progress` of the way through the scene: from the row's top-left
 * at 0 to its bottom-right at 1, in a straight line, easing in from rest and out to rest.
 */
export function pan(progress: number, row: Size): Point {
    const eased = (1 - Math.cos(Math.PI * progress)) / 2;
    return { x: eased * (row.width - STAGE_WIDTH), y: eased * (row.height - STAGE_HEIGHT) };
}

/** The pages' row for `sizes`, at the pan's scale: its size, and where each page sits on it, top-aligned within its margin. */
export function panRow(sizes: Size[], labelSides: Set<Side>): { size: Size; boxes: Box[] } {
    const reserve = (side: Side) => (labelSides.has(side) ? LABEL_WIDTH + LABEL_GAP : 0);
    const scale = (PAGE_WIDTH * STAGE_WIDTH) / Math.max(...sizes.map((size) => size.width));
    const boxes = sizes.map((size, index) => ({
        x: MARGIN + reserve("left") + sizes.slice(0, index).reduce((sum, before) => sum + before.width * scale + GAP, 0),
        y: MARGIN,
        width: size.width * scale,
        height: size.height * scale,
    }));
    const last = boxes.at(-1)!;
    const size = {
        width: last.x + last.width + reserve("right") + MARGIN,
        height: Math.max(...boxes.map((box) => box.height)) + 2 * MARGIN,
    };
    return { size, boxes };
}

/** Where each page sits on the stage, `progress` of the way through the pan: the row, less the view's offset. */
export function panLayout(progress: number): PagesLayout {
    return (sizes, labelSides) => {
        const { size, boxes } = panRow(sizes, labelSides);
        const view = pan(progress, size);
        return boxes.map((box) => ({ ...box, x: box.x - view.x, y: box.y - view.y }));
    };
}

/** A layer covering the stage with a `pages` scene's pages and callouts, `progress` of the way through its pan; it has no `before`. */
export function drawPan(scene: PagesScene, progress: number): HTMLElement {
    return drawPages(scene, 1, panLayout(progress));
}
