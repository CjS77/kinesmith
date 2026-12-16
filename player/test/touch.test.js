// Tests for dist/touch.js's pure parts, run by `npm test` with Node's built-in runner after the build.
import assert from "node:assert/strict";
import { describe, test } from "node:test";

import { ripple } from "../dist/touch.js";

describe("ripple", () => {
    test("as it starts, a ripple has no size and is at its strongest", () => {
        assert.equal(ripple(0).radius_px, 0);
        assert.equal(ripple(0).opacity, 0.6);
    });
    test("halfway through, it has grown more than half, easing out, and faded by half", () => {
        assert.deepEqual(ripple(0.5), { radius_px: 48, opacity: 0.3 });
    });
    test("as it ends, it is at full size and gone", () => assert.deepEqual(ripple(1), { radius_px: 64, opacity: 0 }));
    test("it grows and fades steadily", () => {
        const steps = [0, 0.25, 0.5, 0.75, 1].map(ripple);
        steps.slice(1).forEach((step, i) => {
            assert.ok(step.radius_px > steps[i].radius_px);
            assert.ok(step.opacity < steps[i].opacity);
        });
    });
});
