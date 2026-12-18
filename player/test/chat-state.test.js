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
        assert.deepEqual(state, { items: [], typing: [], composer: ask.slice(0, Math.floor(ask.length / 2)) });
    });

    test("just after turn-1.ask is sent, it has arrived as the viewer's, the composer is empty and the send touch starts", () => {
        assert.deepEqual(stateAt(request, 5.6), {
            items: [
                {
                    kind: "message",
                    id: "turn-1.ask",
                    actor: "owner",
                    viewers: true,
                    text: ask,
                    at_s: arrival(request, "turn-1.ask"),
                    chronicle_t: chronicleT("turn-1.ask"),
                },
            ],
            typing: [],
            composer: "",
            sendTouch_s: arrival(request, "turn-1.ask"),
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

describe("the working block in UA-1's request", () => {
    /** The video time the call on chronicle line `line` returns in the request. */
    const returned = (line) => request.events.find((event) => event.line === line).at_s;
    const blocks = (t) => stateAt(request, t).items.filter(({ kind }) => kind === "working-block");

    test("before the first call returns, there is no block", () => assert.deepEqual(blocks(returned(5) - 0.01), []));

    test("it holds the calls returned so far, one line each", () => {
        const [block] = blocks(returned(6));
        assert.equal(block.actor, "naomi");
        assert.equal(block.viewers, false);
        assert.equal(block.at_s, returned(5));
        assert.deepEqual(block.calls.map(({ summary }) => summary), ["read templates/standard.typ", "read pilot-notes.md"]);
    });

    test("turn 1's six calls form one block, with the failed compile before the fix", () => {
        const all = blocks(returned(10));
        assert.equal(all.length, 1);
        assert.deepEqual(
            all[0].calls.map(({ tool, ok }) => [tool, ok]),
            [["read_file", true], ["read_file", true], ["write_file", true], ["shell", false], ["write_file", true], ["shell", true]],
        );
        assert.deepEqual(all[0].calls[3], {
            tool: "shell",
            summary: "typst compile report.typ: unknown variable: accent",
            ok: false,
            at_s: returned(8),
        });
    });
});

describe("chatState in UA-1's pictures", () => {
    const reply = (state) => state.items.find((item) => item.id === "turn-2.reply");

    test("before its edits, turn-2.reply reads its own text, and Naomi has stopped typing", () => {
        const state = stateAt(pictures, 35.8);
        assert.deepEqual(reply(state), {
            kind: "message",
            id: "turn-2.reply",
            actor: "naomi",
            viewers: false,
            text: "Done.",
            at_s: arrival(pictures, "turn-2.reply"),
            chronicle_t: chronicleT("turn-2.reply"),
        });
        assert.deepEqual(state.typing, []);
    });

    test("during the first edit, turn-2.reply reads its text", () => {
        assert.equal(reply(stateAt(pictures, 36.5)).text, "Done. Each page now has a photo");
    });

    test("during the second edit, turn-2.reply reads its text", () => {
        assert.equal(reply(stateAt(pictures, 37.0)).text, "Done. Each page now has a photo, with a caption.");
    });

    test("messages and the working block arrive in order", () => {
        assert.deepEqual(
            stateAt(pictures, 37.0).items.map(({ kind, id }) => id ?? kind),
            ["turn-2.ask", "working-block", "turn-2.reply"],
        );
    });

    test("no send touch before the viewer has sent a message", () => assert.equal(stateAt(request, arrival(request, "turn-1.ask") - 0.01).sendTouch_s, undefined));

    test("turn 2's three calls form one working block", () => {
        const [block] = stateAt(pictures, 37.0).items.filter(({ kind }) => kind === "working-block");
        assert.deepEqual(block.calls.map(({ tool }) => tool), ["list_files", "write_file", "shell"]);
    });
});

describe("chatState in UA-5's polls", () => {
    const ua5 = parseChronicle(readFileSync(new URL("../../examples/ua-5-meeting/ua-5.chronicle.jsonl", import.meta.url), "utf8"));
    const ua5Order = JSON.parse(readFileSync(new URL("ua-5.running-order.json", import.meta.url), "utf8"));
    const poll = (id) => ua5.events.find((event) => event.id === id);
    /** The poll item `id` in `scene` at `t`, with the owner as viewer. */
    const pollAt = (scene, id, t) => chatState(scene, ua5, "owner", true, t).items.find((item) => item.id === id);

    [
        { scene: ua5Order.scenes[1], id: "part-1.approve", answerLine: 9 },
        { scene: ua5Order.scenes[4], id: "part-2.approve", answerLine: 22 },
    ].forEach(({ scene, id, answerLine }) => {
        const arrived = scene.events.find((event) => event.id === id).at_s;
        const answered = scene.events.find((event) => event.line === answerLine).at_s;
        const { actor, question, options } = poll(id);

        test(`${id} has not arrived before its video time`, () => assert.equal(pollAt(scene, id, arrived - 0.01), undefined));

        test(`${id} arrives unanswered, as the newest item`, () => {
            const state = chatState(scene, ua5, "owner", true, arrived);
            assert.deepEqual(state.items.at(-1), { kind: "poll", id, actor, viewers: false, question, options, at_s: arrived });
        });

        test(`${id} is still unanswered just before its poll_answer`, () => assert.equal(pollAt(scene, id, answered - 0.01).chosen, undefined));

        test(`${id} has "Approve" chosen once its poll_answer arrives`, () => assert.equal(pollAt(scene, id, answered).chosen, "Approve"));

        test(`${id} gives the owner's touch the video time of their poll_answer`, () => assert.equal(pollAt(scene, id, answered).touch_s, answered));

        test(`${id} gives no touch to a viewer who did not answer it`, () => {
            const poll = chatState(scene, ua5, "naomi", true, answered).items.find((item) => item.id === id);
            assert.equal(poll.chosen, "Approve");
            assert.equal(poll.touch_s, undefined);
        });

        const ask = id.replace("approve", "ask");
        test(`${ask} gives the owner's send touch its video time`, () => {
            assert.equal(chatState(scene, ua5, "owner", true, answered).sendTouch_s, scene.events.find((event) => event.id === ask).at_s);
        });
    });
});

describe("chatState's files", () => {
    test("turn-1.reply carries turn-1.pdf once it has arrived, and not before", () => {
        const at = arrival(request, "turn-1.pdf");
        const before = stateAt(request, at - 0.01).items.find((item) => item.id === "turn-1.reply");
        const after = stateAt(request, at).items.find((item) => item.id === "turn-1.reply");
        assert.equal(before?.files, undefined);
        assert.deepEqual(after.files.map((file) => file.id), ["turn-1.pdf"]);
    });
});

describe("chatState's reactions", () => {
    const header = { kinesmith: 1, title: "T", started: "2026-12-14T09:12:03Z", actors: {}, conversations: { hq: { title: "HQ" } } };
    const events = [
        { t: 1, kind: "message", id: "ask", actor: "owner", conversation: "hq", text: "Hi" },
        { t: 2, kind: "reaction", id: "ask.seen", actor: "naomi", reacts_to: "ask", emoji: "👀" },
        { t: 3, kind: "reaction", actor: "sam", reacts_to: "ask", emoji: "👍" },
        { t: 4, kind: "reaction", actor: "rita", reacts_to: "ask", emoji: "👀" },
        { t: 5, kind: "redaction", redacts: "ask.seen" },
        { t: 5, kind: "reaction", actor: "naomi", reacts_to: "ask", emoji: "✅" },
    ];
    const reactions = { header, events };
    /** One video second for each chronicle second. */
    const scene = { start_s: 0, end_s: 10, events: events.map((event, i) => ({ line: i + 2, at_s: event.t })), skips: [] };
    const reactionsAt = (t) => chatState(scene, reactions, "owner", true, t).reactions;

    test("there are none before the first arrives", () => assert.equal(reactionsAt(1.5), undefined));
    test("each emoji is counted once for each actor who chose it", () => {
        assert.deepEqual(reactionsAt(4), { ask: [{ emoji: "👀", count: 2 }, { emoji: "👍", count: 1 }] });
    });
    test("a redaction takes away the reaction it names", () => {
        assert.deepEqual(reactionsAt(5), { ask: [{ emoji: "👍", count: 1 }, { emoji: "👀", count: 1 }, { emoji: "✅", count: 1 }] });
    });
});
