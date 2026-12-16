// Tests for dist/pan.js's pure parts, run by `npm test` with Node's built-in runner after the build.
import assert from "node:assert/strict";
import { describe, test } from "node:test";

import { pan, panLayout, panRow } from "../dist/pan.js";

/** An A4 page picture, portrait, 4320 pixels on its longer side. */
const a4 = { width: 3055, height: 4320 };
/** A row larger than the 1920 by 1080 stage. */
const row = { width: 3000, height: 2000 };
/** One frame at 30 frames a second, through a 6-second scene. */
const frame = 1 / 30 / 6;

describe("pan", () => {
    test("starts with the view at the row's top left", () => assert.deepEqual(pan(0, row), { x: 0, y: 0 }));
    test("ends with the view at the row's bottom right", () => assert.deepEqual(pan(1, row), { x: 3000 - 1920, y: 2000 - 1080 }));
    test("is half way at the middle, on the straight line between", () => {
        const middle = pan(0.5, row);
        assert.ok(Math.abs(middle.x - (3000 - 1920) / 2) < 1e-9 && Math.abs(middle.y - (2000 - 1080) / 2) < 1e-9);
    });
    test("has no jump at either end: one frame in moves less than a pixel", () => {
        const start = pan(frame, row);
        const end = pan(1 - frame, row);
        assert.ok(start.x < 1 && start.y < 1);
        assert.ok(3000 - 1920 - end.x < 1 && 2000 - 1080 - end.y < 1);
    });
    test("moves less in a frame than any frame in the middle does", () => {
        const step = (progress) => pan(progress + frame, row).x - pan(progress, row).x;
        assert.ok(step(0) < step(0.5));
        assert.ok(step(1 - frame) < step(0.5));
    });
});

describe("panRow", () => {
    test("draws a page at two-thirds of the stage's width, side by side, within the margin", () => {
        const { boxes } = panRow([a4, a4], new Set());
        assert.equal(boxes[0].width, 1280);
        assert.deepEqual([boxes[0].x, boxes[0].y], [64, 64]);
        assert.equal(boxes[1].x, 64 + 1280 + 48);
    });
    test("leaves room for a label column on the left", () => {
        const { size, boxes } = panRow([a4, a4], new Set(["left"]));
        assert.equal(boxes[0].x, 64 + 320 + 48);
        assert.equal(size.width, 64 + 320 + 48 + 1280 + 48 + 1280 + 64);
        assert.equal(size.height, boxes[0].height + 2 * 64);
    });
});

describe("panLayout", () => {
    test("at the start, places the row's top left on the stage's", () => {
        assert.deepEqual(panLayout(0)([a4, a4], new Set()), panRow([a4, a4], new Set()).boxes);
    });
    test("at the end, places the row's bottom right on the stage's", () => {
        const last = panLayout(1)([a4, a4], new Set()).at(-1);
        assert.ok(Math.abs(last.x + last.width + 64 - 1920) < 1e-9);
        assert.ok(Math.abs(last.y + last.height + 64 - 1080) < 1e-9);
    });
});
