// Tests for dist/message-text.js, run by `npm test` with Node's built-in runner after the build.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { describe, test } from "node:test";

import { messageHtml } from "../dist/message-text.js";

describe("messageHtml", () => {
    test("blank lines make paragraphs", () => assert.equal(messageHtml("One.\n\nTwo."), "<p>One.</p>\n<p>Two.</p>\n"));
    test("emphasis and strong", () => assert.equal(messageHtml("*soon* and **now**"), "<p><em>soon</em> and <strong>now</strong></p>\n"));
    test("inline code", () => assert.equal(messageHtml("run `make`"), "<p>run <code>make</code></p>\n"));
    test("a code block", () => assert.equal(messageHtml("```\nmake all\n```"), "<pre><code>make all\n</code></pre>\n"));
    test("a list", () => assert.equal(messageHtml("- one\n- two"), "<ul>\n<li>one</li>\n<li>two</li>\n</ul>\n"));
    test("a link is drawn with no href", () => assert.equal(messageHtml("[Meet](https://meet.google.com)"), "<p><a>Meet</a></p>\n"));
    describe("a javascript: link has no href", () => {
        const forms = {
            inline: ["[x](javascript:alert(1))", "<p><a>x</a></p>\n"],
            autolink: ["<javascript:alert(1)>", "<p><a>javascript:alert(1)</a></p>\n"],
            "angle-bracket destination": ["[x](<javascript:alert(1)>)", "<p><a>x</a></p>\n"],
            reference: ["[x][a]\n\n[a]: javascript:alert(1)", "<p><a>x</a></p>\n"],
        };
        Object.entries(forms).forEach(([form, [text, html]]) => test(form, () => assert.equal(messageHtml(text), html)));
    });
    describe("an image is drawn as its alt text, with no <img>", () => {
        const forms = {
            inline: ["![a chart](https://example.com/c.png)", "<p>a chart</p>\n"],
            reference: ["![a chart][c]\n\n[c]: https://example.com/c.png", "<p>a chart</p>\n"],
            "empty alt text": ["seen![](https://example.com/pixel.gif)", "<p>seen</p>\n"],
        };
        Object.entries(forms).forEach(([form, [text, html]]) => test(form, () => assert.equal(messageHtml(text), html)));
    });
    test("a table", () => {
        const html = messageHtml("| Who | When |\n|---|---|\n| Rita | 10:00 |");
        assert.match(html, /^<table>/);
        assert.match(html, /<th>Who<\/th>/);
        assert.match(html, /<td>Rita<\/td>/);
    });
    test("block HTML comes out as text", () => {
        assert.equal(messageHtml("<script>alert(1)</script>"), "&lt;script&gt;alert(1)&lt;/script&gt;");
    });
    test("inline HTML comes out as text", () => assert.equal(messageHtml("<b>x</b>"), "<p>&lt;b&gt;x&lt;/b&gt;</p>\n"));
    test("UA-5's part-1.plan is a paragraph and a four-item list with bold labels", () => {
        const chronicle = readFileSync(new URL("../../examples/ua-5-meeting/ua-5.chronicle.jsonl", import.meta.url), "utf8");
        const plan = chronicle.split("\n").filter(Boolean).map((line) => JSON.parse(line)).find((record) => record.id === "part-1.plan");
        const html = messageHtml(plan.text);
        assert.match(html, /^<p>Everyone is free at 10:00\. Here is the meeting:<\/p>\n<ul>\n/);
        assert.equal(html.match(/<li>/g).length, 4);
        const items = html.match(/<li><strong>[A-Za-z]+:<\/strong> [^<]+<\/li>/g);
        assert.deepEqual(items.map((item) => item.match(/<strong>(.*?)<\/strong>/)[1]), ["What:", "When:", "Who:", "Where:"]);
    });
});
