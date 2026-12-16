/** What the preview controls show and step by: the video time as text, one frame, and the current scene. Pure. */
import type { RunningOrder, Storyboard, StoryboardScene } from "./documents.js";
import { scenesOnStage } from "./stage.js";

/** Frames per second of the print: the slider moves in steps of one frame. */
export const FRAME_RATE = 30;

/** The current scene at a video time: its number counting from 1, its kind, and the chapter it is in, if any. */
export interface CurrentScene {
    number: number;
    kind: StoryboardScene["kind"];
    chapter?: string;
}

/** Video time `t` as `m:ss.ff`: minutes, seconds, and hundredths of a second. */
export function videoTimeText(t: number): string {
    const hundredths = Math.round(Math.max(t, 0) * 100);
    const [minutes, seconds, fraction] = [Math.floor(hundredths / 6000), Math.floor(hundredths / 100) % 60, hundredths % 100];
    return `${minutes}:${String(seconds).padStart(2, "0")}.${String(fraction).padStart(2, "0")}`;
}

/** Video time `t` moved to the nearest frame. */
export function snapToFrame(t: number): number {
    return Math.round(t * FRAME_RATE) / FRAME_RATE;
}

/** The scene in front at video time `t`, and the last chapter started by then. */
export function currentScene(order: RunningOrder, storyboard: Storyboard, t: number): CurrentScene {
    const front = scenesOnStage(order, t).at(-1)!.scene;
    const chapter = order.chapters.filter(({ start_s }) => start_s <= order.scenes[front].start_s).at(-1)?.name;
    return { number: front + 1, kind: storyboard.scenes[front].kind, ...(chapter !== undefined && { chapter }) };
}
