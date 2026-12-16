// Tests for dist/scrub.js, run by `npm test` with Node's built-in runner after the build.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { describe, test } from "node:test";

import { currentScene, snapToFrame, videoTimeText } from "../dist/scrub.js";

describe("videoTimeText", () => {
    test("zero is 0:00.00", () => assert.equal(videoTimeText(0), "0:00.00"));
    test("pads seconds and hundredths", () => assert.equal(videoTimeText(4.5), "0:04.50"));
    test("from a minute carries into minutes", () => assert.equal(videoTimeText(73.25), "1:13.25"));
    test("rounds to hundredths, carrying up", () => {
        assert.equal(videoTimeText(1 / 30), "0:00.03");
        assert.equal(videoTimeText(59.996), "1:00.00");
    });
    test("drops rounding noise", () => assert.equal(videoTimeText(47.29999999999998), "0:47.30"));
});

describe("snapToFrame", () => {
    test("a frame's time stays", () => assert.equal(snapToFrame(1 / 30), 1 / 30));
    test("moves to the nearest frame", () => {
        assert.equal(snapToFrame(0.01), 0);
        assert.equal(snapToFrame(0.02), 1 / 30);
        assert.equal(snapToFrame(2), 2);
    });
});

describe("currentScene in UA-5's running order", () => {
    const order = JSON.parse(readFileSync(new URL("ua-5.running-order.json", import.meta.url), "utf8"));
    const storyboard = { scenes: ["card", "chat", "mail", "mail", "chat", "still", "mail", "card"].map((kind) => ({ kind })) };
    const at = (t) => currentScene(order, storyboard, t);

    test("the opening card is scene 1, before any chapter", () => assert.deepEqual(at(0), { number: 1, kind: "card" }));
    test("a scene starting a chapter is in it", () => assert.deepEqual(at(4), { number: 2, kind: "chat", chapter: "Setting it up" }));
    test("a scene after a chapter's start stays in it", () => {
        assert.deepEqual(at(order.scenes[2].end_s - 0.01), { number: 3, kind: "mail", chapter: "Setting it up" });
    });
    test("during a transition_in, the incoming scene is current", () => {
        assert.equal(at(order.scenes[3].start_s).number, 4);
    });
    test("at the print's length, the closing card is current, in the last chapter", () => {
        assert.deepEqual(at(order.length_s), { number: 8, kind: "card", chapter: "Moving it" });
    });
});
