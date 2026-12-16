// Tests for dist/chat-state.js, run by `npm test` with Node's built-in runner after the build.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { describe, test } from "node:test";

import { chatState } from "../dist/chat-state.js";
import { chronicleEvent, parseChronicle } from "../dist/documents.js";

const chronicle = parseChronicle(readFileSync(new URL("../../examples/ua-1-report/ua-1.chronicle.jsonl", import.meta.url), "utf8"));
const order = JSON.parse(readFileSync(new URL("ua-1.running-order.json", import.meta.url), "utf8"));
const [request, pictures] = [order.scenes[1], order.scenes[3]];
const text = (id) => chronicle.events.find((event) => event.id === id).text;
const ask = text("turn-1.ask");
/** The chronicle time of event `id`. */
const chronicleT = (id) => chronicle.events.find((event) => event.id === id).t;
/** The video time event `id` arrives in `scene`. */
const arrival = (scene, id) => scene.events.find((event) => event.id === id).at_s;

/** UA-1's chat scene `scene` at `t`, with the owner as viewer and skips shown. */
const stateAt = (scene, t, showSkips = true) => chatState(scene, chronicle, "owner", showSkips, t);

describe("chronicleEvent", () => {
    test("finds an event by its id", () => assert.equal(chronicleEvent(chronicle, { id: "turn-2.reply", at_s: 0 }).text, "Done."));
    test("finds an event by its line", () => assert.equal(chronicleEvent(chronicle, { line: 22, at_s: 0 }).kind, "edit"));
});

describe("chatState in UA-1's request", () => {
    test("halfway through composing turn-1.ask, the composer holds the first half of its text", () => {
        const { composing_start_s, at_s } = request.events.find((event) => event.id === "turn-1.ask");
        const state = stateAt(request, (composing_start_s + at_s) / 2);
        assert.deepEqual(state, { messages: [], typing: [], composer: ask.slice(0, Math.floor(ask.length / 2)) });
    });

    test("just after turn-1.ask is sent, it has arrived as the viewer's and the composer is empty", () => {
        assert.deepEqual(stateAt(request, 5.6), {
            messages: [{ id: "turn-1.ask", actor: "owner", viewers: true, text: ask, at_s: arrival(request, "turn-1.ask"), chronicle_t: chronicleT("turn-1.ask") }],
            typing: [],
            composer: "",
        });
    });

    test("over a skip's wait, its chip shows with Naomi typing", () => {
        const state = stateAt(request, 10.5);
        assert.deepEqual(state.skipChip, { at_s: 9.9, passed_s: 40.7 });
        assert.deepEqual(state.typing, ["naomi"]);
    });

    test("with show_skips off, no chip shows", () => assert.equal(stateAt(request, 10.5, false).skipChip, undefined));
    test("after the last skip's next event arrives, no chip shows", () => assert.equal(stateAt(request, 16).skipChip, undefined));
});

describe("chatState in UA-1's pictures", () => {
    const reply = (state) => state.messages.find((message) => message.id === "turn-2.reply");

    test("before its edits, turn-2.reply reads its own text, and Naomi has stopped typing", () => {
        const state = stateAt(pictures, 35.8);
        assert.deepEqual(reply(state), { id: "turn-2.reply", actor: "naomi", viewers: false, text: "Done.", at_s: arrival(pictures, "turn-2.reply"), chronicle_t: chronicleT("turn-2.reply") });
        assert.deepEqual(state.typing, []);
    });

    test("during the first edit, turn-2.reply reads its text", () => {
        assert.equal(reply(stateAt(pictures, 36.5)).text, "Done. Each page now has a photo");
    });

    test("during the second edit, turn-2.reply reads its text", () => {
        assert.equal(reply(stateAt(pictures, 37.0)).text, "Done. Each page now has a photo, with a caption.");
    });

    test("messages arrive in order", () => {
        assert.deepEqual(
            stateAt(pictures, 37.0).messages.map(({ id }) => id),
            ["turn-2.ask", "turn-2.reply"],
        );
    });
});
