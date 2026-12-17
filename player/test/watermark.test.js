// Tests for dist/watermark.js, run by `npm test` with Node's built-in runner after the build. Node has no DOM, so a stand-in
// `document` makes plain objects for elements.
import assert from "node:assert/strict";
import { test } from "node:test";

globalThis.document = { createElement: (tagName) => ({ tagName }) };
const { drawWatermark } = await import("../dist/watermark.js");

test("drawWatermark is a div of class watermark showing the text", () => {
    const watermark = drawWatermark("Created by Kinesmith v0.1");
    assert.equal(watermark.tagName, "div");
    assert.equal(watermark.className, "watermark");
    assert.equal(watermark.textContent, "Created by Kinesmith v0.1");
});
