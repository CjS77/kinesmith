// Tests for dist/span.js, run by `npm test` with Node's built-in runner after the build.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { describe, test } from "node:test";

import { cardText, spanText } from "../dist/span.js";

const closing = "Real session: {duration}. Shown in {length}.";

describe("spanText", () => {
    test("under a minute is seconds", () => assert.equal(spanText(45), "45 s"));
    test("zero is 0 s", () => assert.equal(spanText(0), "0 s"));
    test("from a minute is minutes and seconds", () => assert.equal(spanText(313), "5 min 13 s"));
    test("an exact minute drops the seconds", () => assert.equal(spanText(120), "2 min"));
    test("rounds to whole seconds", () => {
        assert.equal(spanText(44.5), "45 s");
        assert.equal(spanText(44.4), "44 s");
    });
    test("rounding up can reach a minute", () => assert.equal(spanText(59.6), "1 min"));
});

describe("cardText", () => {
    test("text with no placeholder reads as written", () => {
        assert.equal(cardText("One meeting, from request to rescheduling.", 313.9, 47.3), "One meeting, from request to rescheduling.");
    });
    test("UA-5's closing card, from its running order", () => {
        const order = JSON.parse(readFileSync(new URL("ua-5.running-order.json", import.meta.url), "utf8"));
        assert.equal(cardText(closing, order.duration_s, order.length_s), "Real session: 5 min 14 s. Shown in 47 s.");
    });
});
