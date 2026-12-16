// Tests for dist/pages-scene.js's pure parts, run by `npm test` with Node's built-in runner after the build.
import assert from "node:assert/strict";
import { describe, test } from "node:test";

import { calloutSide, pagePictureUrl, pagesLayout } from "../dist/pages-scene.js";

/** An A4 page picture, portrait, 4320 pixels on its longer side. */
const a4 = { width: 3055, height: 4320 };

describe("pagePictureUrl", () => {
    test("names the PDF as the storyboard JSON writes it, then the page", () => {
        assert.equal(pagePictureUrl("assets/report-v1.pdf", 2), "/page-pictures/assets/report-v1.pdf/2.png");
    });
});

describe("calloutSide", () => {
    test("a page in the first half has its label on the left", () => {
        assert.equal(calloutSide(0, 1), "left");
        assert.equal(calloutSide(0, 2), "left");
    });
    test("a page in the second half has its label on the right", () => assert.equal(calloutSide(1, 2), "right"));
});

describe("pagesLayout", () => {
    test("two portrait pages fill the stage's height less its margin, side by side, in order", () => {
        const [first, second] = pagesLayout([a4, a4], new Set());
        assert.equal(first.y, 64);
        assert.equal(first.height, 1080 - 2 * 64);
        assert.equal(second.y, first.y);
        assert.equal(second.x, first.x + first.width + 48);
    });
    test("with no labels, the pages are centred across the stage", () => {
        const boxes = pagesLayout([a4, a4], new Set());
        assert.ok(Math.abs(boxes[0].x - (1920 - (boxes[1].x + boxes[1].width))) < 1e-9);
    });
    test("a label column on the left moves the pages right, leaving room for it", () => {
        const plain = pagesLayout([a4, a4], new Set());
        const labelled = pagesLayout([a4, a4], new Set(["left"]));
        assert.ok(labelled[0].x > plain[0].x);
        assert.ok(labelled[0].x >= 64 + 320 + 48);
    });
    test("wide pages fit the stage's width less its margin and labels", () => {
        const wide = { width: 4320, height: 3055 };
        const boxes = pagesLayout([wide, wide], new Set(["left", "right"]));
        const right = boxes[1].x + boxes[1].width;
        assert.ok(Math.abs(right - (1920 - 64 - 320 - 48)) < 1e-9);
        assert.ok(Math.abs(boxes[0].x - (64 + 320 + 48)) < 1e-9);
    });
});
