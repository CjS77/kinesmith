// Tests for dist/phone.js's pure parts, run by `npm test` with Node's built-in runner after the build.
import assert from "node:assert/strict";
import { describe, test } from "node:test";

import { EASE_IN_S, grownIn, initials, reactionChipText } from "../dist/phone.js";

describe("grownIn", () => {
    test("a bubble has not grown at all as it arrives", () => assert.equal(grownIn(10, 10), 0));
    test("halfway through its ease-in, a bubble has grown more than half, easing out", () => {
        assert.equal(grownIn(10, 10 + EASE_IN_S / 2), 0.75);
    });
    test("from the end of its ease-in on, a bubble is fully grown", () => {
        assert.equal(grownIn(10, 10 + EASE_IN_S), 1);
        assert.equal(grownIn(10, 20), 1);
    });
});

describe("initials", () => {
    test("one word gives its first letter", () => assert.equal(initials("Naomi"), "N"));
    test("several words give the first letters of the first and last", () => assert.equal(initials("rita de sousa"), "RS"));
});

describe("reactionChipText", () => {
    test("an emoji one actor chose shows alone", () => assert.equal(reactionChipText({ emoji: "👀", count: 1 }), "👀"));
    test("an emoji several actors chose shows their count", () => assert.equal(reactionChipText({ emoji: "👍", count: 3 }), "👍 3"));
});
