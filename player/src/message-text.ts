/** A message's `text` (chronicle §1.3) as HTML for a chat bubble or a mail. Pure. */

import { Marked } from "./marked.esm.js";

/** The characters HTML reads as markup, written as entities so that they show as typed. */
const ENTITIES: Record<string, string> = { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" };

const markdown = new Marked({
    renderer: {
        // Raw HTML, block or inline, is shown as text and never obeyed.
        html: ({ text }) => text.replace(/[&<>"']/g, (character) => ENTITIES[character]),
        // A link in a video is drawn, never followed: its text, styled as a link, with no `href` whatever the scheme.
        link({ tokens }) {
            return `<a>${this.parser.parseInline(tokens)}</a>`;
        },
    },
});

/** The HTML for a message's Markdown `text`: paragraphs, emphasis, code, lists, links and tables. */
export function messageHtml(text: string): string {
    return markdown.parse(text, { async: false });
}
