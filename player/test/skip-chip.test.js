// Tests for dist/skip-chip.js's pure parts, run by `npm test` with Node's built-in runner after the build.
import assert from "node:assert/strict";
import { describe, test } from "node:test";

import { skipChipText } from "../dist/skip-chip.js";

describe("skipChipText", () => {
    test("under a minute", () => assert.equal(skipChipText(41), "41 s later"));
    test("over a minute", () => assert.equal(skipChipText(282), "4 min 42 s later"));
});
