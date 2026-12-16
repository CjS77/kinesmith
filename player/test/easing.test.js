// Tests for dist/easing.js, run by `npm test` with Node's built-in runner after the build.
import assert from "node:assert/strict";
import { describe, test } from "node:test";

import { eased } from "../dist/easing.js";

const steps = Array.from({ length: 101 }, (_, i) => i / 100);

describe("eased", () => {
    test("is 0 at 0 and 1 at 1", () => {
        assert.equal(eased(0), 0);
        assert.equal(eased(1), 1);
    });

    test("rises steadily", () => {
        steps.slice(1).forEach((progress, i) => assert.ok(eased(progress) > eased(steps[i]), `at ${progress}`));
    });

    test("is symmetric about the middle", () => {
        assert.equal(eased(0.5), 0.5);
        steps.forEach((progress) => assert.ok(Math.abs(eased(1 - progress) - (1 - eased(progress))) < 1e-12, `at ${progress}`));
    });
});
