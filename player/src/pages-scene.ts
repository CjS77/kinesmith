/**
 * The `pages` scene: a PDF's page pictures side by side, in order, fitted to the stage with a margin, each on the house
 * look's surface with a soft shadow. Each callout's text sits in a label beside the pages, level with its `at`, with a
 * line from the label to that point on its page; it shows for the whole scene.
 *
 * Every page picture is loaded and decoded before the player is ready, so the layout, which needs each picture's size,
 * is a function of the scene alone.
 */
import { beforePictures, crossFade } from "./before-after.js";
import type { Storyboard, StoryboardScene } from "./documents.js";
import { STAGE_HEIGHT, STAGE_WIDTH } from "./stage.js";

/** Space between the pages and the stage's edges. */
export const MARGIN = 64;
/** Space between two pages. */
export const GAP = 48;
/** The width of a callout's label, and the space between it and the pages. */
export const LABEL_WIDTH = 320;
export const LABEL_GAP = 48;

export type PagesScene = Extract<StoryboardScene, { kind: "pages" }>;
type Callout = PagesScene["callouts"][number];

export interface Size {
    width: number;
    height: number;
}

/** Where a page sits on the stage, in stage pixels. */
export interface Box extends Size {
    x: number;
    y: number;
}

/** Which side of the pages a callout's label sits: the left for a page in the first half of the scene's pages. */
export type Side = "left" | "right";

/** Each page picture, loaded and decoded, by its URL. */
const pictures = new Map<string, HTMLImageElement>();

/** The URL preview serves a page picture at: by the PDF's path as the storyboard JSON writes it, and the page number. */
export function pagePictureUrl(file: string, page: number): string {
    return `/page-pictures/${file}/${page}.png`;
}

/** Loads every page picture the storyboard's `pages` scenes show: one promise per picture, resolved once it is decoded. */
export function loadPagePictures(storyboard: Storyboard): Promise<void>[] {
    return storyboard.scenes
        .flatMap((scene) => (scene.kind === "pages" ? scene.pages.map((page) => pagePictureUrl(scene.file, page)) : []))
        .concat(beforePictures(storyboard).map(({ file, page }) => pagePictureUrl(file, page)))
        .map((url) => {
            const img = new Image();
            img.src = url;
            pictures.set(url, img);
            return img.decode();
        });
}

/** The side of the pages the label of the callout on the `index`th of `count` pages sits. */
export function calloutSide(index: number, count: number): Side {
    return index < count / 2 ? "left" : "right";
}

/**
 * Where each page of the given `sizes` sits: side by side, as large as fits the stage less its margin and a label
 * column on each side in `labelSides`, all centred together.
 */
export function pagesLayout(sizes: Size[], labelSides: Set<Side>): Box[] {
    const reserve = (side: Side) => (labelSides.has(side) ? LABEL_WIDTH + LABEL_GAP : 0);
    const gaps = GAP * (sizes.length - 1);
    const scale = Math.min(
        (STAGE_WIDTH - 2 * MARGIN - reserve("left") - reserve("right") - gaps) / sizes.reduce((sum, size) => sum + size.width, 0),
        (STAGE_HEIGHT - 2 * MARGIN) / Math.max(...sizes.map((size) => size.height)),
    );
    const rowWidth = sizes.reduce((sum, size) => sum + size.width * scale, 0) + gaps;
    const rowLeft = (STAGE_WIDTH - reserve("left") - rowWidth - reserve("right")) / 2 + reserve("left");
    return sizes.map((size, index) => {
        const x = rowLeft + sizes.slice(0, index).reduce((sum, before) => sum + before.width * scale + GAP, 0);
        const height = size.height * scale;
        return { x, y: (STAGE_HEIGHT - height) / 2, width: size.width * scale, height };
    });
}

/** Where each page of the given `sizes` sits, given the sides its callouts' labels sit: `pagesLayout` or another. */
export type PagesLayout = (sizes: Size[], labelSides: Set<Side>) => Box[];

/**
 * A layer covering the stage with a `pages` scene's pages and callouts, by `layout`: still by default, for `move = "none"`.
 * With `before`, each page shows its `before` picture under the new one, which has `newOpacity`.
 */
export function drawPages(scene: PagesScene, newOpacity: number, layout: PagesLayout = pagesLayout): HTMLElement {
    const images = scene.pages.map((page) => pictures.get(pagePictureUrl(scene.file, page))!);
    const sides = scene.callouts.map((callout) => calloutSide(scene.pages.indexOf(callout.page), scene.pages.length));
    const boxes = layout(
        images.map((img) => ({ width: img.naturalWidth, height: img.naturalHeight })),
        new Set(sides),
    );
    const layer = element("pages-scene");
    layer.append(...images.flatMap((img, index) => pagePictures(scene, index, drawPage(img, boxes[index]), newOpacity)));
    const lines = svgElement("svg", { width: STAGE_WIDTH, height: STAGE_HEIGHT });
    lines.setAttribute("class", "callout-lines");
    const rowLeft = boxes[0].x;
    const rowRight = boxes.at(-1)!.x + boxes.at(-1)!.width;
    scene.callouts.forEach((callout, index) => {
        const box = boxes[scene.pages.indexOf(callout.page)];
        const edge = sides[index] === "left" ? rowLeft - LABEL_GAP : rowRight + LABEL_GAP;
        const [label, line, dot] = drawCallout(callout, box, sides[index], edge);
        layer.append(label);
        lines.append(line, dot);
    });
    layer.append(lines);
    return layer;
}

/** The `index`th page slot's pictures: the drawn page, or with `before`, its cross-fade. */
function pagePictures(scene: PagesScene, index: number, page: HTMLImageElement, newOpacity: number): HTMLElement[] {
    return scene.before === undefined ? [page] : crossFade(page, pagePictureUrl(scene.before, scene.pages[index]), newOpacity);
}

function drawPage(img: HTMLImageElement, box: Box): HTMLImageElement {
    const page = img.cloneNode() as HTMLImageElement;
    page.className = "page";
    Object.assign(page.style, px({ left: box.x, top: box.y, width: box.width, height: box.height }));
    return page;
}

/** A callout's label, its inner edge at `edge`, level with `at`; then the line from that edge to `at`, and a dot there. */
function drawCallout(callout: Callout, box: Box, side: Side, edge: number): [HTMLElement, Element, Element] {
    const x = box.x + callout.at[0] * box.width;
    const y = box.y + callout.at[1] * box.height;
    const label = element(`callout-label ${side}`);
    label.textContent = callout.text;
    Object.assign(label.style, px({ left: side === "left" ? edge - LABEL_WIDTH : edge, top: y, width: LABEL_WIDTH }));
    const line = svgElement("line", { x1: edge, y1: y, x2: x, y2: y });
    const dot = svgElement("circle", { cx: x, cy: y, r: 8 });
    return [label, line, dot];
}

function px(lengths: Record<string, number>): Record<string, string> {
    return Object.fromEntries(Object.entries(lengths).map(([name, length]) => [name, `${length}px`]));
}

function element(className: string): HTMLElement {
    const div = document.createElement("div");
    div.className = className;
    return div;
}

function svgElement(tag: string, attributes: Record<string, number>): Element {
    const node = document.createElementNS("http://www.w3.org/2000/svg", tag);
    Object.entries(attributes).forEach(([name, value]) => node.setAttribute(name, String(value)));
    return node;
}
