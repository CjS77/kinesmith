// Tests for dist/clock-time.js, run by `npm test` with Node's built-in runner after the build.
import assert from "node:assert/strict";
import { describe, test } from "node:test";

import { clockTime } from "../dist/clock-time.js";

describe("clockTime", () => {
    test("adds the chronicle time to started", () => assert.equal(clockTime("2026-12-14T09:12:03Z", "Europe/Lisbon", 0.4), "09:12"));
    test("is UTC when the zone is left out", () => assert.equal(clockTime("2026-12-14T09:12:03Z", undefined, 120), "09:14"));
    test("is shown in the zone", () => assert.equal(clockTime("2026-07-14T09:12:03Z", "Europe/Lisbon", 0), "10:12"));
    test("is 24-hour", () => assert.equal(clockTime("2026-12-14T21:05:00Z", "Asia/Tokyo", 0), "06:05"));
    test("crosses midnight", () => assert.equal(clockTime("2026-12-14T23:59:30Z", undefined, 45), "00:00"));
});
