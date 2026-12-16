// Tests for dist/stage.js, run by `npm test` with Node's built-in runner after the build.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { describe, test } from "node:test";

import { scenesOnStage } from "../dist/stage.js";

const fade = (start_s, end_s) => ({ kind: "fade", start_s, end_s });
const slide = (start_s, end_s) => ({ kind: "slide", direction: "left", start_s, end_s });
const timing = (start_s, end_s, windows) => ({ start_s, end_s, ...windows, events: [], skips: [] });

/** Three scenes: a card with both windows, a scene fading in, and a scene sliding in that fades out. */
const order = {
    kinesmith: 1,
    length_s: 16,
    duration_s: 100,
    chapters: [],
    scenes: [
        timing(0, 4, { transition_in: fade(0, 0.5), transition_out: fade(3.5, 4) }),
        timing(4, 10, { transition_in: fade(4, 4.5) }),
        timing(10, 16, { transition_in: slide(10, 11), transition_out: fade(15, 16) }),
    ],
};
const [firstIn, firstOut] = [order.scenes[0].transition_in, order.scenes[0].transition_out];
const secondIn = order.scenes[1].transition_in;
const [thirdIn, thirdOut] = [order.scenes[2].transition_in, order.scenes[2].transition_out];

describe("scenesOnStage", () => {
    test("inside a scene with no window, the scene is on stage alone", () => {
        assert.deepEqual(scenesOnStage(order, 2), [{ scene: 0, localTime: 2 }]);
        assert.deepEqual(scenesOnStage(order, 7), [{ scene: 1, localTime: 3 }]);
    });

    test("in a transition_out window, the scene is on stage with its window, through the window's end", () => {
        const out = (localTime, progress) => [{ scene: 2, localTime, window: { transition: "out", window: thirdOut, progress } }];
        assert.deepEqual(scenesOnStage(order, 15), out(5, 0));
        assert.deepEqual(scenesOnStage(order, 15.5), out(5.5, 0.5));
        assert.deepEqual(scenesOnStage(order, 14.75), [{ scene: 2, localTime: 4.75 }]);
    });

    test("in a transition_in window, the previous scene is held at its last frame behind the incoming scene", () => {
        const held = { scene: 1, localTime: 6 };
        const incoming = (localTime, progress) => ({ scene: 2, localTime, window: { transition: "in", window: thirdIn, progress } });
        assert.deepEqual(scenesOnStage(order, 10), [held, incoming(0, 0)]);
        assert.deepEqual(scenesOnStage(order, 10.5), [held, incoming(0.5, 0.5)]);
    });

    test("at a transition_in window's end, the scene is alone again", () => {
        assert.deepEqual(scenesOnStage(order, 11), [{ scene: 2, localTime: 1 }]);
    });

    test("a held scene with a transition_out shows that window's end", () => {
        assert.deepEqual(scenesOnStage(order, 4), [
            { scene: 0, localTime: 4, window: { transition: "out", window: firstOut, progress: 1 } },
            { scene: 1, localTime: 0, window: { transition: "in", window: secondIn, progress: 0 } },
        ]);
    });

    test("the first scene's transition_in has no previous scene behind it", () => {
        const window = { transition: "in", window: firstIn, progress: 0.5 };
        assert.deepEqual(scenesOnStage(order, 0.25), [{ scene: 0, localTime: 0.25, window }]);
    });

    test("before 0 is the first scene at 0", () => {
        assert.deepEqual(scenesOnStage(order, -3), scenesOnStage(order, 0));
        assert.deepEqual(scenesOnStage(order, 0), [{ scene: 0, localTime: 0, window: { transition: "in", window: firstIn, progress: 0 } }]);
    });

    test("at or past the print's length is the last scene at its end", () => {
        const end = [{ scene: 2, localTime: 6, window: { transition: "out", window: thirdOut, progress: 1 } }];
        assert.deepEqual(scenesOnStage(order, 16), end);
        assert.deepEqual(scenesOnStage(order, 30), end);
    });
});

describe("UA-5's running order", () => {
    const ua5 = JSON.parse(readFileSync(new URL("ua-5.running-order.json", import.meta.url), "utf8"));
    const picked = (t) => scenesOnStage(ua5, t).map(({ scene }) => scene);

    test("at the start of each scene, a scene that slides or fades in has the one before it behind", () => {
        const expected = [[0], [1], [1, 2], [2, 3], [3, 4], [5], [6], [6, 7]];
        assert.deepEqual(ua5.scenes.map(({ start_s }) => picked(start_s)), expected);
    });

    test("just before the end of each scene, it is on stage alone", () => {
        assert.deepEqual(ua5.scenes.map(({ end_s }) => picked(end_s - 0.01)), [[0], [1], [2], [3], [4], [5], [6], [7]]);
    });

    test("at the end of each slide's transition_in, the scene is on stage alone", () => {
        const slidesIn = ua5.scenes.flatMap(({ transition_in }, scene) => (transition_in?.kind === "slide" ? [scene] : []));
        assert.deepEqual(slidesIn, [2, 3, 4]);
        assert.deepEqual(slidesIn.map((scene) => picked(ua5.scenes[scene].transition_in.end_s)), [[2], [3], [4]]);
    });

    test("at the print's length, the closing card is at its end, faded out", () => {
        const [last] = scenesOnStage(ua5, ua5.length_s);
        assert.equal(last.scene, 7);
        assert.equal(last.window.transition, "out");
        assert.equal(last.window.progress, 1);
    });
});
