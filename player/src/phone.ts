/**
 * The phone: the device a `chat` scene is drawn on, which belongs to the scene's viewer. A phone frame centred on the
 * stage holds a title bar with the conversation's `title`, the message list and the composer.
 *
 * The message list holds a bubble for each arrived message, the viewer's on the right and everyone else's on the left,
 * under their name and beside an avatar of their initials. It is anchored to the composer, so earlier bubbles move up as
 * new ones arrive. A new bubble grows into the list over `EASE_IN_S` after it arrives, so the list moves rather than
 * jumps. While another actor is typing, a bubble of three still dots sits on their side under the last message. During
 * a composing window the composer's text field holds the chat state's composer text; at the message's video time the
 * field empties, the bubble arrives and the viewer's touch plays on the send button. A poll sits among the messages, in the
 * order it arrived, as its poll panel on its actor's side, and grows in as a bubble does. A working block sits among them
 * in the same way, on its actor's side. A message's, file's or poll's reactions sit under its bubble, file chip or poll
 * panel as reaction chips. A scene's `tap` touch plays on the chip of the file it names, else on the bubble of the message
 * it names. Everything is worked out from the video time alone.
 */
import type { ChatItem, ChatMessage, ChatPoll, ChatState, ReactionCount, WorkingBlock } from "./chat-state.js";
import { clockTime } from "./clock-time.js";
import type { Chronicle } from "./documents.js";
import { fileChip } from "./file-chip.js";
import { messageHtml } from "./message-text.js";
import { drawPollPanel } from "./poll-panel.js";
import { drawTouch } from "./touch.js";
import { drawWorkingBlock } from "./working-block.js";

/** How long a new bubble takes to grow into the message list, in seconds. */
export const EASE_IN_S = 0.25;

/** The chat state's reactions, by the id of the message, file or poll they name. */
type Reactions = ChatState["reactions"];

/** A scene's `tap`: the id of the file or message the viewer touches, and the video time the touch starts. */
export interface Tap {
    id: string;
    start_s: number;
}

/**
 * A layer covering the stage with the phone for `conversation`, a conversation id in the chronicle's header, showing the
 * chat state `state` at video time `t`, with the `tap` touch, if any.
 */
export function drawPhone(conversation: string, chronicle: Chronicle, state: ChatState, t: number, tap?: Tap): HTMLElement {
    const titleBar = element("title-bar", chronicle.header.conversations[conversation].title);
    const messageList = element("message-list");
    messageList.append(
        ...state.items.map((item) => itemRow(item, chronicle, state.reactions, t)),
        ...state.typing.map((actor) => typingRow(chronicle.header.actors[actor].name)),
    );
    const touch = tap && drawTouch(tap.start_s, t);
    if (tap && touch) {
        tapTarget(messageList, tap.id)?.append(touch);
    }
    const composer = element("composer");
    composer.append(element("text-field", state.composer), sendButton(state, t));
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

/** The text of a reaction chip: its emoji, then its count when more than one actor chose it. */
export function reactionChipText({ emoji, count }: ReactionCount): string {
    return count > 1 ? `${emoji} ${count}` : emoji;
}

/** An item's row in the list, drawn by its kind. */
function itemRow(item: ChatItem, chronicle: Chronicle, reactions: Reactions, t: number): HTMLElement {
    switch (item.kind) {
        case "poll":
            return pollRow(item, chronicle, reactions, t);
        case "working-block":
            return workingBlockRow(item, chronicle, t);
        case "message":
            return messageRow(item, chronicle, reactions, t);
    }
}

/** A message's row in the list: its bubble on its side, cut to the height it has grown to by `t`. */
function messageRow(message: ChatMessage, chronicle: Chronicle, reactions: Reactions, t: number): HTMLElement {
    const row = element("message-row");
    const grown = grownIn(message.at_s, t);
    if (grown < 1) {
        row.style.gridTemplateRows = `${grown}fr`;
    }
    const drawn = [bubble(message, chronicle, reactions), ...reactionChips(reactions, message.id)];
    row.append(message.viewers ? viewerSide(drawn) : otherSide(chronicle.header.actors[message.actor].name, drawn));
    return row;
}

/** A poll's row in the list: its poll panel and reactions on its actor's side, under their name and beside their avatar if not the
 *  viewer's. */
function pollRow(poll: ChatPoll, chronicle: Chronicle, reactions: Reactions, t: number): HTMLElement {
    const row = element("message-row");
    const grown = grownIn(poll.at_s, t);
    if (grown < 1) {
        row.style.gridTemplateRows = `${grown}fr`;
    }
    const drawn = [drawPollPanel(poll, t), ...reactionChips(reactions, poll.id)];
    row.append(poll.viewers ? viewerSide(drawn) : otherSide(chronicle.header.actors[poll.actor].name, drawn));
    return row;
}

/** The reaction chips under the message, file or poll `id`: one for each emoji, in a row; none when it has no reactions. */
function reactionChips(reactions: Reactions, id: string | undefined): HTMLElement[] {
    const counts = id === undefined ? undefined : reactions?.[id];
    if (!counts) {
        return [];
    }
    const chips = element("reactions");
    chips.append(...counts.map((reaction) => element("reaction-chip", reactionChipText(reaction))));
    return [chips];
}

/** The drawn element `id` names: its file's chip, else its message's bubble. */
function tapTarget(messageList: HTMLElement, id: string): Element | null {
    const named = `[data-id="${CSS.escape(id)}"]`;
    return messageList.querySelector(`.file-chip${named}`) ?? messageList.querySelector(`.bubble${named}`);
}

/** The composer's send button, with the viewer's touch on it as their latest message is sent. */
function sendButton(state: ChatState, t: number): HTMLElement {
    const button = element("send-button", "↑");
    const touch = state.sendTouch_s === undefined ? undefined : drawTouch(state.sendTouch_s, t);
    button.append(...(touch ? [touch] : []));
    return button;
}

/** A working block's row in the list: the block on its actor's side, cut to the height it has grown to by `t`. */
function workingBlockRow(block: WorkingBlock, chronicle: Chronicle, t: number): HTMLElement {
    const row = element("message-row");
    const grown = grownIn(block.at_s, t);
    if (grown < 1) {
        row.style.gridTemplateRows = `${grown}fr`;
    }
    const side = element(block.viewers ? "message viewer" : "message other");
    if (!block.viewers) {
        side.append(element("avatar", initials(chronicle.header.actors[block.actor].name)));
    }
    side.append(drawWorkingBlock(block, t));
    row.append(side);
    return row;
}

/** The typing bubble of an actor other than the viewer: three dots on their side, beside their avatar. */
function typingRow(name: string): HTMLElement {
    const dots = element("bubble typing");
    dots.append(element("dot"), element("dot"), element("dot"));
    const side = element("message other");
    side.append(element("avatar", initials(name)), dots);
    const row = element("message-row");
    row.append(side);
    return row;
}

/** The viewer's side of the list, holding `drawn` one under another. */
function viewerSide(drawn: HTMLElement[]): HTMLElement {
    const column = element("message-column");
    column.append(...drawn);
    const side = element("message viewer");
    side.append(column);
    return side;
}

/** The side of the list of the actor named `name`, holding `drawn` under their name and beside their avatar. */
function otherSide(name: string, drawn: HTMLElement[]): HTMLElement {
    const column = element("message-column");
    column.append(element("actor-name", name), ...drawn);
    const side = element("message other");
    side.append(element("avatar", initials(name)), column);
    return side;
}

/** A bubble holding the message's latest text, its files' chips each with its reactions under it, and the clock time it was sent
 *  in its corner. */
function bubble(message: ChatMessage, chronicle: Chronicle, reactions: Reactions): HTMLElement {
    const { started, time_zone } = chronicle.header;
    const text = element("message-text");
    text.innerHTML = messageHtml(message.text);
    const bubble = element("bubble");
    bubble.dataset.id = message.id ?? "";
    const chips = (message.files ?? []).flatMap((file) => {
        const chip = fileChip(file);
        chip.dataset.id = file.id ?? "";
        return [chip, ...reactionChips(reactions, file.id)];
    });
    bubble.append(text, ...chips, element("clock-time", clockTime(started, time_zone, message.chronicle_t)));
    return bubble;
}

function element(className: string, text = ""): HTMLElement {
    const div = document.createElement("div");
    div.className = className;
    div.textContent = text;
    return div;
}
