/**
 * Which scenes are on stage at a video time, picked from the running order. Pure, so the frame stays a function of `t`.
 *
 * Transitions sit inside a scene's length: its `transition_in` window takes its first seconds and its `transition_out`
 * window its last. During a `slide` `transition_in` the previous scene is on stage too, held at its last frame; a `fade`
 * in comes up from black, with nothing behind it.
 */
import type { RunningOrder, SceneTiming, TransitionWindow } from "./documents.js";
import { eased } from "./easing.js";

/** The stage's size, in CSS pixels. */
export const STAGE_WIDTH = 1920;
export const STAGE_HEIGHT = 1080;

/** The transition window a video time is in, which of the scene's two it is, and how far through it, from 0 to 1. */
export interface WindowOnStage {
    transition: "in" | "out";
    window: TransitionWindow;
    progress: number;
}

/** A scene on stage: its index in the running order (and storyboard JSON), its scene-local time, and its window. */
export interface SceneOnStage {
    scene: number;
    localTime: number;
    window?: WindowOnStage;
}

/**
 * The scenes on stage at video time `t`, back to front: one scene, or during a `slide` `transition_in` the previous
 * scene held at its last frame and then the incoming scene. Before 0 is the first scene at 0; at or past the print's
 * length, which is the last scene's `end_s`, is the last scene at its end.
 */
export function scenesOnStage(order: RunningOrder, t: number): SceneOnStage[] {
    const index = order.scenes.findIndex((scene) => t < scene.end_s);
    if (index === -1) {
        return [heldAtEnd(order, order.scenes.length - 1)];
    }
    const onStage = sceneAt(order.scenes[index], index, Math.max(t, 0));
    const slidingIn = onStage.window?.transition === "in" && onStage.window.window.kind === "slide";
    return slidingIn && index > 0 ? [heldAtEnd(order, index - 1), onStage] : [onStage];
}

/** How a scene on stage's layer is drawn over what is behind it: its opacity, and its offset from rest, in CSS pixels. */
export interface SceneStyle {
    opacity: number;
    offset: { x: number; y: number };
}

/**
 * The style of a scene on stage, given the scene in front of it, if any. A `fade` in rises from black with the eased
 * progress, a `fade` out falls back to it. A `slide` in pushes: the incoming scene enters from the edge opposite its
 * `direction`, and the scene held behind it leaves in `direction`, a stage's width (or height) ahead of it.
 */
export function sceneStyle({ window: windowOnStage }: SceneOnStage, inFront?: SceneOnStage): SceneStyle {
    return { opacity: opacityIn(windowOnStage), offset: inFront ? heldOffset(inFront.window) : incomingOffset(windowOnStage) };
}

function opacityIn(windowOnStage?: WindowOnStage): number {
    if (windowOnStage?.window.kind !== "fade") {
        return 1;
    }
    const moved = eased(windowOnStage.progress);
    return windowOnStage.transition === "in" ? moved : 1 - moved;
}

/** The incoming scene of a `slide` in: one less the eased progress of the way back from rest, against `direction`. */
function incomingOffset(windowOnStage?: WindowOnStage): { x: number; y: number } {
    return slideOffset(windowOnStage, (moved) => moved - 1);
}

/** The scene held behind a `slide` in: the eased progress of the way on from rest, in `direction`. */
function heldOffset(windowOnStage?: WindowOnStage): { x: number; y: number } {
    return slideOffset(windowOnStage, (moved) => moved);
}

/** The offset `along(eased progress)` stages in a `slide` in's `direction`; at rest outside one. */
function slideOffset(windowOnStage: WindowOnStage | undefined, along: (moved: number) => number): { x: number; y: number } {
    if (windowOnStage?.transition !== "in" || windowOnStage.window.kind !== "slide") {
        return { x: 0, y: 0 };
    }
    const stages = along(eased(windowOnStage.progress));
    const [x, y] = MOVES[windowOnStage.window.direction];
    return { x: x * stages * STAGE_WIDTH, y: y * stages * STAGE_HEIGHT };
}

/** Which way each `direction` moves the scenes, as unit steps across and down the stage. */
const MOVES = { left: [-1, 0], right: [1, 0], up: [0, -1], down: [0, 1] } as const;

/** Scene `index` at its last frame: the end of its `transition_out`, if it has one. */
function heldAtEnd(order: RunningOrder, index: number): SceneOnStage {
    const scene = order.scenes[index];
    return sceneAt(scene, index, scene.end_s);
}

/** Scene `index` at video time `t`, which is within it. */
function sceneAt(scene: SceneTiming, index: number, t: number): SceneOnStage {
    const windowOnStage = windowAt(scene, t);
    return { scene: index, localTime: t - scene.start_s, ...(windowOnStage && { window: windowOnStage }) };
}

/**
 * The window `t` is in. A `transition_in` window holds from its start up to its end, when the scene is alone again; a
 * `transition_out` window holds through its end, the scene's last frame.
 */
function windowAt(scene: SceneTiming, t: number): WindowOnStage | undefined {
    const { transition_in: incoming, transition_out: outgoing } = scene;
    if (incoming && incoming.start_s <= t && t < incoming.end_s) {
        return { transition: "in", window: incoming, progress: progressThrough(incoming, t) };
    }
    if (outgoing && outgoing.start_s <= t && t <= outgoing.end_s) {
        return { transition: "out", window: outgoing, progress: progressThrough(outgoing, t) };
    }
    return undefined;
}

function progressThrough(transitionWindow: TransitionWindow, t: number): number {
    return (t - transitionWindow.start_s) / (transitionWindow.end_s - transitionWindow.start_s);
}
