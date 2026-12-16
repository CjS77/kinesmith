// Tests for dist/mail-state.js, run by `npm test` with Node's built-in runner after the build.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { describe, test } from "node:test";

import { mailState } from "../dist/mail-state.js";
import { parseChronicle } from "../dist/documents.js";

const chronicle = parseChronicle(readFileSync(new URL("../../examples/ua-5-meeting/ua-5.chronicle.jsonl", import.meta.url), "utf8"));
const order = JSON.parse(readFileSync(new URL("ua-5.running-order.json", import.meta.url), "utf8"));
const [charlie, charlieUpdate] = [order.scenes[2], order.scenes[6]];
const event = (id) => chronicle.events.find((e) => e.id === id);
/** The video time event `id` arrives in `scene`. */
const arrival = (scene, id) => scene.events.find((timed) => timed.id === id).at_s;

describe("mailState in UA-5's first mail scene", () => {
    test("before the invitation arrives, there are no mails and the skip chip shows", () => {
        const t = arrival(charlie, "part-1.charlie") - 0.01;
        assert.deepEqual(mailState(charlie, chronicle, true, t), { mails: [], skipChip: charlie.skips[0] });
    });

    test("once the invitation has arrived, it is the one mail, without its attachment until that arrives", () => {
        const { subject, text } = event("part-1.charlie");
        const at_s = arrival(charlie, "part-1.charlie");
        assert.deepEqual(mailState(charlie, chronicle, true, at_s), {
            mails: [{ id: "part-1.charlie", actor: "calendar", subject, text, at_s }],
        });
    });

    test("once invite.ics has arrived, the invitation carries it", () => {
        const { mails } = mailState(charlie, chronicle, false, arrival(charlie, "part-1.charlie.ics"));
        assert.deepEqual(mails.map((mail) => mail.files.map((file) => file.path)), [["assets/invite.ics"]]);
    });
});

describe("mailState draws only the scene's range", () => {
    test("UA-5's last mail scene has the update, not the first invitation", () => {
        const { mails } = mailState(charlieUpdate, chronicle, true, charlieUpdate.end_s);
        assert.deepEqual(mails.map((mail) => mail.id), ["part-2.charlie"]);
    });
});
