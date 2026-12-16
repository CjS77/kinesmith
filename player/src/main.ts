/**
 * Entry point of the Kinesmith player: plain TypeScript, loaded by Chrome as a native ES module.
 *
 * No wall clock. The frame for a video time depends on that time alone, so the frame stepper gets the same picture
 * whenever it asks. Nothing here, nor in any scene, uses setTimeout, setInterval, requestAnimationFrame state, or a
 * CSS animation or transition: every change on screen comes from `draw(t)`.
 */
import { type Documents, parseChronicle, type RunningOrder, type Storyboard } from "./documents.js";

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

/** Scales the stage to fit the window, keeping its aspect ratio. */
function fitStage(): void {
    const scale = Math.min(window.innerWidth / STAGE_WIDTH, window.innerHeight / STAGE_HEIGHT);
    stage.style.transform = `scale(${scale})`;
}

/** Draws the frame for video time `t`. The stage is empty until scenes are drawn. */
function drawFrame(t: number): void {
    stage.dataset.t = String(t);
}

const ready = loadDocuments();

window.kinesmith = {
    ready,
    draw: async (t) => {
        await ready;
        drawFrame(t);
    },
};

window.addEventListener("resize", fitStage);
fitStage();
