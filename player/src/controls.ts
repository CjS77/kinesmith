/**
 * The preview controls: a slider, play and pause, the video time and the current scene, built beside the stage.
 *
 * Play is the player's one use of the wall clock. It only chooses which `t` to draw next; the frame itself still comes
 * from `draw(t)` alone.
 */
import type { Documents } from "./documents.js";
import { currentScene, FRAME_RATE, snapToFrame, videoTimeText } from "./scrub.js";

type Draw = (t: number) => Promise<void>;

/** Builds the preview controls for `documents`, drawing through `draw`, and draws video time 0. */
export function previewControls(documents: Documents, draw: Draw): HTMLElement {
    const length = documents.runningOrder.length_s;
    const slider = element("input", { type: "range", min: "0", max: String(length), step: String(1 / FRAME_RATE), value: "0" });
    const play = element("button", { type: "button" }, "Play");
    const time = element("span", { className: "time" });
    const scene = element("span", { className: "scene" });
    let current = 0;
    let playing: number | undefined;

    const show = (t: number): void => {
        current = t;
        slider.value = String(t);
        time.textContent = videoTimeText(t);
        const { number, kind, chapter } = currentScene(documents.runningOrder, documents.storyboard, t);
        scene.textContent = `Scene ${number} (${kind})${chapter === undefined ? "" : ` · ${chapter}`}`;
        void draw(t);
    };
    const pause = (): void => {
        if (playing !== undefined) cancelAnimationFrame(playing);
        playing = undefined;
        play.textContent = "Play";
    };
    const start = (): void => {
        const from = current >= length ? 0 : current;
        const tick = (startedAt: number) => (now: number) => {
            const t = Math.min(snapToFrame(from + (now - startedAt) / 1000), length);
            show(t);
            if (t < length) {
                playing = requestAnimationFrame(tick(startedAt));
            } else {
                pause();
            }
        };
        playing = requestAnimationFrame((now) => tick(now)(now));
        play.textContent = "Pause";
    };

    slider.addEventListener("input", () => {
        pause();
        show(Number(slider.value));
    });
    play.addEventListener("click", () => (playing === undefined ? start() : pause()));
    show(0);
    const controls = element("div", { id: "controls" });
    controls.append(slider, play, time, scene);
    return controls;
}

function element<K extends keyof HTMLElementTagNameMap>(
    tag: K,
    properties: Partial<HTMLElementTagNameMap[K]>,
    text?: string,
): HTMLElementTagNameMap[K] {
    const made = Object.assign(document.createElement(tag), properties);
    if (text !== undefined) made.textContent = text;
    return made;
}
