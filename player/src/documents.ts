/**
 * The documents the player draws from, typed from their published languages: the storyboard JSON
 * (`schema/storyboard-json.md`), the running order JSON (`schema/running-order.md`) and the watermark JSON
 * (`schema/watermark.md`) field for field, and the chronicle (`schema/chronicle.md`) as far as its header and the event kinds the scenes draw so far.
 */

/** The chronicle's header, line 1 of the JSONL file (`schema/chronicle.md` §1.1). */
export interface ChronicleHeader {
    kinesmith: 1;
    title: string;
    /** The RFC 3339 time, in UTC, of chronicle time 0. */
    started: string;
    /** The IANA zone clock times are shown in; UTC if left out. */
    time_zone?: string;
    actors: Record<string, Actor>;
    conversations: Record<string, Conversation>;
}

/** Someone who does something in the chronicle. */
export interface Actor {
    name: string;
    avatar?: string;
    handle?: string;
}

/** A conversation in the chronicle's header: its `title` is the name shown in the device's title bar. */
export interface Conversation {
    title: string;
}

/** The fields every chronicle event has (`schema/chronicle.md` §1.2). */
interface EventFields {
    t: number;
    id?: string;
    actor?: string;
    conversation?: string;
}

export interface MessageEvent extends EventFields {
    kind: "message";
    actor: string;
    text: string;
    subject?: string;
    reply_to?: string;
}

/** A message's whole new text; `replaces` names the first message, never an earlier edit. */
export interface EditEvent extends EventFields {
    kind: "edit";
    replaces: string;
    text: string;
}

export interface TypingEvent extends EventFields {
    kind: "typing";
    actor: string;
    on: boolean;
}

/** A question put to the conversation, with two or more different options. */
export interface PollEvent extends EventFields {
    kind: "poll";
    id: string;
    actor: string;
    question: string;
    options: string[];
}

/** An actor's answer to a poll: `option` is one of the poll's options, word for word. */
export interface PollAnswerEvent extends EventFields {
    kind: "poll_answer";
    actor: string;
    poll: string;
    option: string;
}

/** An actor's `emoji` on the message, file or poll named in `reacts_to`: usually one emoji, but any short text. */
export interface ReactionEvent extends EventFields {
    kind: "reaction";
    actor: string;
    reacts_to: string;
    emoji: string;
}

/** The removal of the message, file, poll or reaction named in `redacts`. */
export interface RedactionEvent extends EventFields {
    kind: "redaction";
    redacts: string;
}

/** A tool call, written when it returned: its `t` is when it returned, and `duration_s` how long it ran. */
export interface ToolCallEvent extends EventFields {
    kind: "tool_call";
    actor: string;
    tool: string;
    summary: string;
    ok: boolean;
    duration_s?: number;
}

/** A file: `path` is under the bundle's `assets/`, `name` is shown in place of the path's file name, and `attached_to` names
 *  the message or mail that carries it. */
export interface FileEvent extends EventFields {
    kind: "file";
    path: string;
    name?: string;
    mime: string;
    attached_to?: string;
}

/** An event of a kind no scene draws yet, typed only as far as the fields every event has. */
export interface UndrawnEvent extends EventFields {
    kind: "marker" | "terminal";
}

/** A chronicle event (`schema/chronicle.md` §1.3), told apart by its `kind`. */
export type ChronicleEvent =
    | MessageEvent
    | EditEvent
    | TypingEvent
    | PollEvent
    | PollAnswerEvent
    | ReactionEvent
    | RedactionEvent
    | ToolCallEvent
    | FileEvent
    | UndrawnEvent;

/** A chronicle: its header, then its events in line order, so event `i` is on line `i + 2`. */
export interface Chronicle {
    header: ChronicleHeader;
    events: ChronicleEvent[];
}

/** The storyboard JSON (`schema/storyboard-json.md`). */
export interface Storyboard {
    kinesmith: 1;
    layout: "16:9" | "9:16";
    show_skips: boolean;
    scenes: StoryboardScene[];
}

export type StoryboardScene =
    | { kind: "card"; text: string }
    | { kind: "chat" | "mail"; conversation: string; viewer: string; device: "phone" | "tablet" | "browser"; tap?: string }
    | {
          kind: "pages";
          file: string;
          pages: number[];
          before?: string;
          move: "none" | "pan" | "zoom";
          callouts: { page: number; text: string; at: [number, number] }[];
      }
    | { kind: "still"; file: string; label?: string }
    | { kind: "terminal" };

/** The running order JSON (`schema/running-order.md`). Every `_s` field is in seconds. */
export interface RunningOrder {
    kinesmith: 1;
    length_s: number;
    duration_s: number;
    thumbnail_at_s?: number;
    chapters: TimedChapter[];
    scenes: SceneTiming[];
}

export interface TimedChapter {
    name: string;
    start_s: number;
}

export interface SceneTiming {
    start_s: number;
    end_s: number;
    narration_start_s?: number;
    transition_in?: TransitionWindow;
    transition_out?: TransitionWindow;
    events: TimedEvent[];
    skips: Skip[];
}

/** An event named by its chronicle `id`, or by its chronicle `line` where it has none. */
export type TimedEvent = ({ id: string } | { line: number }) & {
    at_s: number;
    /** When composing starts: only on the viewer's message in a `chat` scene. */
    composing_start_s?: number;
};

export interface Skip {
    at_s: number;
    passed_s: number;
}

export type TransitionWindow =
    | { kind: "fade"; start_s: number; end_s: number }
    | { kind: "slide"; direction: "left" | "right" | "up" | "down"; start_s: number; end_s: number };

/** The watermark JSON (`schema/watermark.md`): `watermark` is the text to draw, present only when the print is watermarked. */
export interface Watermark {
    kinesmith: number;
    watermark?: string;
}

/** The documents the player draws from, together. */
export interface Documents {
    chronicle: Chronicle;
    storyboard: Storyboard;
    runningOrder: RunningOrder;
    watermark: Watermark;
}

/** A timed event's chronicle event: the one with its `id`, or the one on its `line`. */
export function chronicleEvent(chronicle: Chronicle, timed: TimedEvent): ChronicleEvent {
    return "id" in timed ? chronicle.events.find((event) => event.id === timed.id)! : chronicle.events[timed.line - 2];
}

/** Splits a chronicle's JSONL text into its header and events. */
export function parseChronicle(text: string): Chronicle {
    const [header, ...events] = text.trimEnd().split("\n").map((line) => JSON.parse(line));
    return { header: header as ChronicleHeader, events: events as ChronicleEvent[] };
}
