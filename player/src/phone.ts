/**
 * The phone: the device a `chat` scene is drawn on, which belongs to the scene's viewer. A phone frame centred on the
 * stage holds a title bar with the conversation's `title`, the message list and the composer.
 *
 * The message list holds a bubble for each arrived message, the viewer's on the right and everyone else's on the left,
 * under their name and beside an avatar of their initials. It is anchored to the composer, so earlier bubbles move up as
 * new ones arrive. A new bubble grows into the list over `EASE_IN_S` after it arrives, so the list moves rather than
 * jumps. Everything is worked out from the video time alone.
 */
import type { ChatMessage } from "./chat-state.js";
import type { Chronicle } from "./documents.js";
import { messageHtml } from "./message-text.js";

/** How long a new bubble takes to grow into the message list, in seconds. */
export const EASE_IN_S = 0.25;

/** A layer covering the stage with the phone for `conversation`, a conversation id in the chronicle's header, at video time `t`. */
export function drawPhone(conversation: string, chronicle: Chronicle, messages: ChatMessage[], t: number): HTMLElement {
    const titleBar = element("title-bar", chronicle.header.conversations[conversation].title);
    const messageList = element("message-list");
    messageList.append(...messages.map((message) => messageRow(message, chronicle, t)));
    const composer = element("composer");
    composer.append(element("text-field"), element("send-button", "↑"));
    const screen = element("screen");
    screen.append(titleBar, messageList, composer);
    const phone = element("phone");
    phone.append(screen);
    const layer = element("phone-scene");
    layer.append(phone);
    return layer;
}

/** How far a bubble that arrived at `at_s` has grown into the list at video time `t`, eased, from 0 to 1. */
export function grownIn(at_s: number, t: number): number {
    const progress = Math.min((t - at_s) / EASE_IN_S, 1);
    return 1 - (1 - progress) ** 2;
}

/** The initials of a `name`: the first letters of its first and last words, capitalised. */
export function initials(name: string): string {
    const words = name.trim().split(/\s+/);
    const ends = words.length > 1 ? [words[0], words.at(-1)!] : words;
    return ends.map((word) => Array.from(word)[0].toUpperCase()).join("");
}

/** A message's row in the list: its bubble on its side, cut to the height it has grown to by `t`. */
function messageRow(message: ChatMessage, chronicle: Chronicle, t: number): HTMLElement {
    const row = element("message-row");
    const grown = grownIn(message.at_s, t);
    if (grown < 1) {
        row.style.gridTemplateRows = `${grown}fr`;
    }
    row.append(message.viewers ? viewerMessage(message) : otherMessage(message, chronicle.header.actors[message.actor].name));
    return row;
}

function viewerMessage(message: ChatMessage): HTMLElement {
    const side = element("message viewer");
    side.append(bubble(message));
    return side;
}

function otherMessage(message: ChatMessage, name: string): HTMLElement {
    const column = element("message-column");
    column.append(element("actor-name", name), bubble(message));
    const side = element("message other");
    side.append(element("avatar", initials(name)), column);
    return side;
}

/** A bubble holding the message's latest text. */
function bubble(message: ChatMessage): HTMLElement {
    const text = element("bubble message-text");
    text.innerHTML = messageHtml(message.text);
    return text;
}

function element(className: string, text = ""): HTMLElement {
    const div = document.createElement("div");
    div.className = className;
    div.textContent = text;
    return div;
}
