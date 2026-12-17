/**
 * Entry point of the Kinesmith player: plain TypeScript, loaded by Chrome as a native ES module.
 *
 * No wall clock in a frame. The frame for a video time depends on that time alone, so the frame stepper gets the same
 * picture whenever it asks. Nothing here, nor in `stage.ts`, nor in any scene drawer, uses setTimeout, setInterval,
 * requestAnimationFrame, or a CSS animation or transition: every change on the stage comes from `draw(t)`.
 *
 * The one use of the wall clock is play, in the preview controls (`controls.ts`), shown only when the URL has
 * `?preview`. Play reads the clock with requestAnimationFrame only to choose which `t` to draw next, never how a
 * frame looks.
 */
import {
    type Documents,
    parseChronicle,
    type RunningOrder,
    type Storyboard,
    type StoryboardScene,
    type Watermark,
} from "./documents.js";
import { chatState } from "./chat-state.js";
import { cardText } from "./span.js";
import { previewControls } from "./controls.js";
import { mailState } from "./mail-state.js";
import { drawMailThread } from "./mail-thread.js";
import { drawSkipChip } from "./skip-chip.js";
import { drawPhone } from "./phone.js";
import { beforeAfter } from "./before-after.js";
import { drawPages, loadPagePictures } from "./pages-scene.js";
import { drawPan } from "./pan.js";
import { type SceneOnStage, STAGE_HEIGHT, STAGE_WIDTH, sceneStyle, scenesOnStage } from "./stage.js";
import { TOUCH_S } from "./touch.js";
import { drawWatermark } from "./watermark.js";

/** What the frame stepper and the preview drive the player through. */
interface Kinesmith {
    /** Resolves once the documents are loaded, every font face has loaded and every still's picture and page picture has decoded. */
    ready: Promise<Documents>;
    /** Sets the video time `t`, in seconds, and resolves once the frame for it is drawn. */
    draw(t: number): Promise<void>;
}

declare global {
    interface Window {
        kinesmith: Kinesmith;
    }
}

/** Draws one scene kind: returns a layer covering the stage, for a scene on stage. */
type SceneDrawer = (scene: StoryboardScene, onStage: SceneOnStage, documents: Documents) => HTMLElement;

/** The drawer for each scene kind the player can draw so far. */
const drawers: Partial<Record<StoryboardScene["kind"], SceneDrawer>> = {
    card: drawCard,
    chat: drawChat,
    mail: drawMail,
    still: drawStill,
    pages: (scene, onStage, { runningOrder }) => {
        if (scene.kind !== "pages" || (scene.move !== "none" && scene.move !== "pan")) {
            return drawKindName(scene);
        }
        const timing = runningOrder.scenes[onStage.scene];
        const length_s = timing.end_s - timing.start_s;
        const progress = onStage.localTime / length_s;
        return scene.move === "pan" ? drawPan(scene, progress) : drawPages(scene, beforeAfter(progress, length_s));
    },
};

const stage = document.getElementById("stage") as HTMLElement;

async function fetchText(url: string): Promise<string> {
    const response = await fetch(url);
    if (!response.ok) {
        throw new Error(`${url}: ${response.status} ${response.statusText}`);
    }
    return response.text();
}

async function loadDocuments(): Promise<Documents> {
    const [chronicle, storyboard, runningOrder, watermark] = await Promise.all([
        fetchText("chronicle.jsonl").then(parseChronicle),
        fetchText("storyboard.json").then((text) => JSON.parse(text) as Storyboard),
        fetchText("running-order.json").then((text) => JSON.parse(text) as RunningOrder),
        fetchText("watermark.json").then((text) => JSON.parse(text) as Watermark),
    ]);
    return { chronicle, storyboard, runningOrder, watermark };
}

/** Scales the stage to fit the window above the preview controls, if shown, keeping its aspect ratio. */
function fitStage(): void {
    const controlsHeight = document.getElementById("controls")?.offsetHeight ?? 0;
    const scale = Math.min(window.innerWidth / STAGE_WIDTH, (window.innerHeight - controlsHeight) / STAGE_HEIGHT);
    stage.style.transform = `scale(${scale})`;
}

/**
 * Draws the frame for video time `t`: each scene on stage, back to front, in its style, then the watermark, if any, over them all,
 * steady through transitions.
 */
function drawFrame(documents: Documents, t: number): void {
    stage.dataset.t = String(t);
    const onStage = scenesOnStage(documents.runningOrder, t);
    stage.replaceChildren(...onStage.map((scene, index) => drawStyledScene(documents, scene, onStage[index + 1])));
    const text = documents.watermark.watermark;
    if (text !== undefined) {
        stage.append(drawWatermark(text));
    }
}

function drawStyledScene(documents: Documents, onStage: SceneOnStage, inFront?: SceneOnStage): HTMLElement {
    const layer = drawScene(documents, onStage);
    const { opacity, offset } = sceneStyle(onStage, inFront);
    layer.style.opacity = String(opacity);
    layer.style.translate = `${offset.x}px ${offset.y}px`;
    return layer;
}

function drawScene(documents: Documents, onStage: SceneOnStage): HTMLElement {
    const scene = documents.storyboard.scenes[onStage.scene];
    return (drawers[scene.kind] ?? drawKindName)(scene, onStage, documents);
}

/** A card: its filled-in text, centred, the same for its whole length. */
function drawCard(scene: StoryboardScene, _onStage: SceneOnStage, { runningOrder }: Documents): HTMLElement {
    const layer = document.createElement("div");
    layer.className = "card";
    const text = scene.kind === "card" ? scene.text : "";
    layer.textContent = cardText(text, runningOrder.duration_s, runningOrder.length_s);
    return layer;
}

/** A mail scene: a browser window centred on the stage, its title bar showing the conversation's title over the mail thread. */
function drawMail(scene: StoryboardScene, onStage: SceneOnStage, { chronicle, storyboard, runningOrder }: Documents): HTMLElement {
    if (scene.kind !== "mail" || scene.device !== "browser") {
        return drawKindName(scene);
    }
    const timing = runningOrder.scenes[onStage.scene];
    const t = timing.start_s + onStage.localTime;
    const state = mailState(timing, chronicle, storyboard.show_skips, t);
    const view = drawMailThread(chronicle, state, t);
    if (state.skipChip) {
        view.append(drawSkipChip(state.skipChip.passed_s));
    }
    const layer = document.createElement("div");
    layer.className = "browser";
    const frame = layer.appendChild(document.createElement("div"));
    frame.className = "browser-window";
    const titleBar = frame.appendChild(document.createElement("div"));
    titleBar.className = "browser-title-bar";
    titleBar.textContent = chronicle.header.conversations[scene.conversation].title;
    frame.append(view);
    return layer;
}

/** A chat scene: on a phone, its conversation's phone showing the chat state; on another device, the kind-name stand-in. */
function drawChat(scene: StoryboardScene, onStage: SceneOnStage, { chronicle, storyboard, runningOrder }: Documents): HTMLElement {
    if (scene.kind !== "chat" || scene.device !== "phone") {
        return drawKindName(scene);
    }
    const timing = runningOrder.scenes[onStage.scene];
    const t = timing.start_s + onStage.localTime;
    const state = chatState(timing, chronicle, scene.viewer, storyboard.show_skips, t);
    const tap = scene.tap === undefined ? undefined : { id: scene.tap, start_s: timing.end_s - TOUCH_S };
    const phone = drawPhone(scene.conversation, chronicle, state, t, tap);
    if (state.skipChip) {
        phone.querySelector(".screen")!.append(drawSkipChip(state.skipChip.passed_s));
    }
    return phone;
}

/** Where the preview serves a file named relative to the storyboard. */
function storyboardUrl(file: string): string {
    return `/storyboard/${file}`;
}

/** A still: its picture fitted inside the stage, keeping its shape, with its label, if any, under it. */
function drawStill(scene: StoryboardScene): HTMLElement {
    if (scene.kind !== "still") {
        return drawKindName(scene);
    }
    const layer = document.createElement("div");
    layer.className = "still";
    const picture = layer.appendChild(document.createElement("img"));
    picture.src = storyboardUrl(scene.file);
    if (scene.label !== undefined) {
        const label = layer.appendChild(document.createElement("div"));
        label.className = "still-label";
        label.textContent = scene.label;
    }
    return layer;
}

/**
 * Loads every font face the look declares. Chrome loads a face only once some text is laid out in it, so without this the first frame
 * drawn in a fresh page can catch the face still loading and leave its text out.
 */
function loadFonts(): Promise<FontFace[]> {
    const faces: FontFace[] = [];
    document.fonts.forEach((face) => faces.push(face));
    return Promise.all(faces.map((face) => face.load()));
}

/** Loads and decodes every still's picture, so a frame drawn after `ready` never waits on one. */
async function decodeStills({ storyboard }: Documents): Promise<void> {
    await Promise.all(
        storyboard.scenes.flatMap((scene) => (scene.kind === "still" ? [scene.file] : [])).map((file) => {
            const picture = new Image();
            picture.src = storyboardUrl(file);
            return picture.decode();
        }),
    );
}

/** Stands in for a kind with no drawer yet: an empty stage with the kind's name, small, in a corner. */
function drawKindName(scene: StoryboardScene): HTMLElement {
    const layer = document.createElement("div");
    layer.className = "kind-name";
    layer.textContent = scene.kind;
    return layer;
}

const ready = loadDocuments().then(async (documents) => {
    await Promise.all([loadFonts(), decodeStills(documents), ...loadPagePictures(documents.storyboard)]);
    return documents;
});

window.kinesmith = {
    ready,
    draw: async (t) => {
        drawFrame(await ready, t);
    },
};

window.addEventListener("resize", fitStage);
fitStage();

if (new URLSearchParams(window.location.search).has("preview")) {
    void ready.then((documents) => {
        document.body.append(previewControls(documents, window.kinesmith.draw));
        fitStage();
    });
}
