// Tests for dist/before-after.js's pure parts, run by `npm test` with Node's built-in runner after the build.
import assert from "node:assert/strict";
import { describe, test } from "node:test";

import { beforeAfter, beforePictures } from "../dist/before-after.js";

describe("beforeAfter", () => {
    test("the old pages show for the first 40% of the scene", () => {
        assert.equal(beforeAfter(0, 10), 0);
        assert.equal(beforeAfter(0.4, 10), 0);
    });
    test("the fade takes 1 s from there", () => {
        assert.ok(Math.abs(beforeAfter(0.45, 10) - 0.5) < 1e-9);
        assert.ok(Math.abs(beforeAfter(0.5, 10) - 1) < 1e-9);
    });
    test("the new pages show for the rest", () => {
        assert.equal(beforeAfter(0.8, 10), 1);
        assert.equal(beforeAfter(1, 10), 1);
    });
});

describe("beforePictures", () => {
    test("names the before PDF's pictures for the scene's pages, and skips scenes without before", () => {
        const storyboard = {
            scenes: [
                { kind: "pages", file: "a.pdf", pages: [1, 2], callouts: [] },
                { kind: "pages", file: "b.pdf", before: "a.pdf", pages: [2, 3], callouts: [] },
                { kind: "card", text: "x" },
            ],
        };
        assert.deepEqual(beforePictures(storyboard), [
            { file: "a.pdf", page: 2 },
            { file: "a.pdf", page: 3 },
        ]);
    });
});
