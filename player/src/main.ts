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
import { type Documents, parseChronicle, type RunningOrder, type Storyboard, type StoryboardScene } from "./documents.js";
import { chatState } from "./chat-state.js";
import { cardText } from "./span.js";
import { previewControls } from "./controls.js";
import { drawSkipChip } from "./skip-chip.js";
import { drawPhone } from "./phone.js";
import { type SceneOnStage, scenesOnStage } from "./stage.js";

/** What the frame stepper and the preview drive the player through. */
interface Kinesmith {
    /** Resolves once the three documents are loaded and the fonts have settled. */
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
const drawers: Partial<Record<StoryboardScene["kind"], SceneDrawer>> = { card: drawCard, chat: drawChat, mail: drawMail };

const STAGE_WIDTH = 1920;
const STAGE_HEIGHT = 1080;

const stage = document.getElementById("stage") as HTMLElement;

async function fetchText(url: string): Promise<string> {
    const response = await fetch(url);
    if (!response.ok) {
        throw new Error(`${url}: ${response.status} ${response.statusText}`);
    }
    return response.text();
}

async function loadDocuments(): Promise<Documents> {
    const [chronicle, storyboard, runningOrder] = await Promise.all([
        fetchText("chronicle.jsonl").then(parseChronicle),
        fetchText("storyboard.json").then((text) => JSON.parse(text) as Storyboard),
        fetchText("running-order.json").then((text) => JSON.parse(text) as RunningOrder),
    ]);
    await document.fonts.ready;
    return { chronicle, storyboard, runningOrder };
}

/** Scales the stage to fit the window above the preview controls, if shown, keeping its aspect ratio. */
function fitStage(): void {
    const controlsHeight = document.getElementById("controls")?.offsetHeight ?? 0;
    const scale = Math.min(window.innerWidth / STAGE_WIDTH, (window.innerHeight - controlsHeight) / STAGE_HEIGHT);
    stage.style.transform = `scale(${scale})`;
}

/** Draws the frame for video time `t`: each scene on stage, back to front. */
function drawFrame(documents: Documents, t: number): void {
    stage.dataset.t = String(t);
    stage.replaceChildren(...scenesOnStage(documents.runningOrder, t).map((onStage) => drawScene(documents, onStage)));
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

/** A mail scene: a browser window centred on the stage, its title bar showing the conversation's title. */
function drawMail(scene: StoryboardScene, _onStage: SceneOnStage, documents: Documents): HTMLElement {
    if (scene.kind !== "mail" || scene.device !== "browser") {
        return drawKindName(scene);
    }
    const layer = document.createElement("div");
    layer.className = "browser";
    const frame = layer.appendChild(document.createElement("div"));
    frame.className = "browser-window";
    const titleBar = frame.appendChild(document.createElement("div"));
    titleBar.className = "browser-title-bar";
    titleBar.textContent = documents.chronicle.header.conversations[scene.conversation].title;
    frame.appendChild(document.createElement("div")).className = "mail-view";
    return layer;
}

/** A chat scene: on a phone, its conversation's phone with the chat state's messages; on another device, the kind-name stand-in. */
function drawChat(scene: StoryboardScene, onStage: SceneOnStage, { chronicle, storyboard, runningOrder }: Documents): HTMLElement {
    if (scene.kind !== "chat" || scene.device !== "phone") {
        return drawKindName(scene);
    }
    const timing = runningOrder.scenes[onStage.scene];
    const t = timing.start_s + onStage.localTime;
    const { messages, skipChip } = chatState(timing, chronicle, scene.viewer, storyboard.show_skips, t);
    const phone = drawPhone(scene.conversation, chronicle, messages, t);
    if (skipChip) {
        phone.querySelector(".screen")!.append(drawSkipChip(skipChip.passed_s));
    }
    return phone;
}

/** Stands in for a kind with no drawer yet: an empty stage with the kind's name, small, in a corner. */
function drawKindName(scene: StoryboardScene): HTMLElement {
    const layer = document.createElement("div");
    layer.className = "kind-name";
    layer.textContent = scene.kind;
    return layer;
}

const ready = loadDocuments();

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
