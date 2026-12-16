// Tests for dist/file-chip.js's pure parts, run by `npm test` with Node's built-in runner after the build.
import assert from "node:assert/strict";
import { describe, test } from "node:test";

import { fileChipName, fileIcon } from "../dist/file-chip.js";

describe("fileIcon", () => {
    test("a PDF", () => assert.equal(fileIcon("application/pdf"), "pdf"));
    test("a calendar", () => assert.equal(fileIcon("text/calendar"), "calendar"));
    test("any other type", () => assert.equal(fileIcon("text/csv"), "other"));
});

describe("fileChipName", () => {
    test("its name", () => assert.equal(fileChipName({ name: "report.pdf", path: "assets/report-v1.pdf" }), "report.pdf"));
    test("else the path's file name", () => assert.equal(fileChipName({ path: "assets/report-v1.pdf" }), "report-v1.pdf"));
});
