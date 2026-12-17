// Tests for dist/stage.js, run by `npm test` with Node's built-in runner after the build.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { describe, test } from "node:test";

import { sceneStyle, scenesOnStage } from "../dist/stage.js";

const fade = (start_s, end_s) => ({ kind: "fade", start_s, end_s });
const slide = (start_s, end_s) => ({ kind: "slide", direction: "left", start_s, end_s });
const timing = (start_s, end_s, windows) => ({ start_s, end_s, ...windows, events: [], skips: [] });

/**
 * Four scenes: a card with both fades, a scene fading in and out, a scene sliding in that ends on a cut, and a scene
 * fading in after that cut and fading out.
 */
const order = {
    kinesmith: 1,
    length_s: 20,
    duration_s: 100,
    chapters: [],
    scenes: [
        timing(0, 4, { transition_in: fade(0, 0.5), transition_out: fade(3.5, 4) }),
        timing(4, 10, { transition_in: fade(4, 4.5), transition_out: fade(9.5, 10) }),
        timing(10, 16, { transition_in: slide(10, 11) }),
        timing(16, 20, { transition_in: fade(16, 16.5), transition_out: fade(19, 20) }),
    ],
};
const firstIn = order.scenes[0].transition_in;
const [secondIn, secondOut] = [order.scenes[1].transition_in, order.scenes[1].transition_out];
const thirdIn = order.scenes[2].transition_in;
const [fourthIn, fourthOut] = [order.scenes[3].transition_in, order.scenes[3].transition_out];

describe("scenesOnStage", () => {
    test("inside a scene with no window, the scene is on stage alone", () => {
        assert.deepEqual(scenesOnStage(order, 2), [{ scene: 0, localTime: 2 }]);
        assert.deepEqual(scenesOnStage(order, 7), [{ scene: 1, localTime: 3 }]);
    });

    test("in a transition_out window, the scene is on stage with its window, through the window's end", () => {
        const out = (localTime, progress) => [{ scene: 3, localTime, window: { transition: "out", window: fourthOut, progress } }];
        assert.deepEqual(scenesOnStage(order, 19), out(3, 0));
        assert.deepEqual(scenesOnStage(order, 19.5), out(3.5, 0.5));
        assert.deepEqual(scenesOnStage(order, 18.75), [{ scene: 3, localTime: 2.75 }]);
    });

    test("in a slide's transition_in window, the previous scene is held at its last frame behind the incoming scene", () => {
        const held = { scene: 1, localTime: 6, window: { transition: "out", window: secondOut, progress: 1 } };
        const incoming = (localTime, progress) => ({ scene: 2, localTime, window: { transition: "in", window: thirdIn, progress } });
        assert.deepEqual(scenesOnStage(order, 10), [held, incoming(0, 0)]);
        assert.deepEqual(scenesOnStage(order, 10.5), [held, incoming(0.5, 0.5)]);
    });

    test("at a transition_in window's end, the scene is alone again", () => {
        assert.deepEqual(scenesOnStage(order, 11), [{ scene: 2, localTime: 1 }]);
    });

    test("in a fade's transition_in window, the incoming scene is on stage alone, after a fade out or a cut", () => {
        assert.deepEqual(scenesOnStage(order, 4), [{ scene: 1, localTime: 0, window: { transition: "in", window: secondIn, progress: 0 } }]);
        assert.deepEqual(scenesOnStage(order, 16.25), [
            { scene: 3, localTime: 0.25, window: { transition: "in", window: fourthIn, progress: 0.5 } },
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
        const end = [{ scene: 3, localTime: 4, window: { transition: "out", window: fourthOut, progress: 1 } }];
        assert.deepEqual(scenesOnStage(order, 20), end);
        assert.deepEqual(scenesOnStage(order, 30), end);
    });
});

describe("sceneStyle", () => {
    const opacityAt = (t) => scenesOnStage(order, t).map((onStage) => sceneStyle(onStage).opacity);

    test("a fade in has opacity 0 at its window's start and nearly 1 just before its end", () => {
        assert.deepEqual(opacityAt(16), [0]);
        assert.ok(opacityAt(16.499)[0] > 0.99);
        assert.deepEqual(opacityAt(16.5), [1]);
    });

    test("a fade out has opacity 1 at its window's start and 0 at its end", () => {
        assert.deepEqual(opacityAt(19), [1]);
        assert.deepEqual(opacityAt(20), [0]);
    });

    test("a scene outside a fade is opaque, as is each scene during a slide", () => {
        assert.deepEqual(opacityAt(7), [1]);
        assert.deepEqual(opacityAt(10.5), [0, 1]);
    });
});

describe("sceneStyle in a slide's transition_in", () => {
    const slideIn = (direction, progress) => {
        const window = { kind: "slide", direction, start_s: 10, end_s: 11 };
        const held = { scene: 1, localTime: 6 };
        const incoming = { scene: 2, localTime: progress, window: { transition: "in", window, progress } };
        return { held: sceneStyle(held, incoming).offset, incoming: sceneStyle(incoming).offset };
    };
    /** Where the incoming scene enters from, as a stage's width or height across and down, for each direction. */
    const entries = { left: [1920, 0], right: [-1920, 0], up: [0, 1080], down: [0, -1080] };

    for (const [direction, [x, y]] of Object.entries(entries)) {
        describe(direction, () => {
            test("at progress 0, the incoming scene is fully off the stage and the held scene is at rest", () => {
                const { held, incoming } = slideIn(direction, 0);
                assert.ok(incoming.x === x && incoming.y === y);
                assert.ok(held.x === 0 && held.y === 0);
            });

            test("just before progress 1, the incoming scene is nearly at rest", () => {
                const { incoming } = slideIn(direction, 0.999);
                assert.ok(Math.abs(incoming.x) < 1 && Math.abs(incoming.y) < 1);
            });

            test("at every progress, the two layers touch edge to edge", () => {
                Array.from({ length: 31 }, (_, step) => slideIn(direction, step / 30)).forEach(({ held, incoming }) => {
                    assert.ok(Math.abs(incoming.x - held.x - x) < 1e-9 && Math.abs(incoming.y - held.y - y) < 1e-9);
                });
            });
        });
    }

    test("outside a slide's transition_in, a scene is at rest", () => {
        assert.deepEqual(scenesOnStage(order, 7).map((onStage) => sceneStyle(onStage).offset), [{ x: 0, y: 0 }]);
        assert.deepEqual(scenesOnStage(order, 16.25).map((onStage) => sceneStyle(onStage).offset), [{ x: 0, y: 0 }]);
    });
});

describe("UA-5's running order", () => {
    const ua5 = JSON.parse(readFileSync(new URL("ua-5.running-order.json", import.meta.url), "utf8"));
    const picked = (t) => scenesOnStage(ua5, t).map(({ scene }) => scene);

    test("at the start of each scene, a scene that slides in has the one before it behind", () => {
        const expected = [[0], [1], [1, 2], [2, 3], [3, 4], [5], [6], [7]];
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
