/**
 * The three documents the player draws from, typed from their published languages: the storyboard JSON
 * (`schema/storyboard-json.md`) and the running order JSON (`schema/running-order.md`) field for field, and the
 * chronicle (`schema/chronicle.md`) only as far as splitting it into a header and events.
 */

/**
 * The chronicle's header, line 1 of the JSONL file (`schema/chronicle.md` §1.1), typed only as far as its version
 * and its conversations. Its other fields are typed by the scenes that draw them.
 */
export interface ChronicleHeader {
    kinesmith: 1;
    conversations: Record<string, Conversation>;
}

/** A conversation in the chronicle's header: its `title` is the name shown in the device's title bar. */
export interface Conversation {
    title: string;
}

/**
 * A chronicle event, typed only as far as the fields every event has (`schema/chronicle.md` §1.2).
 * Each kind's own fields are typed by the scene that draws that kind.
 */
export interface ChronicleEvent {
    t: number;
    kind: string;
    id?: string;
    actor?: string;
    conversation?: string;
}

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
    | { kind: "chat" | "mail"; conversation: string; viewer: string; device: "phone" | "tablet" | "browser" }
    | { kind: "pages" | "terminal" | "still" };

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
export type TimedEvent = ({ id: string } | { line: number }) & { at_s: number };

export interface Skip {
    at_s: number;
    passed_s: number;
}

export type TransitionWindow =
    | { kind: "fade"; start_s: number; end_s: number }
    | { kind: "slide"; direction: "left" | "right" | "up" | "down"; start_s: number; end_s: number };

/** The three documents, together. */
export interface Documents {
    chronicle: Chronicle;
    storyboard: Storyboard;
    runningOrder: RunningOrder;
}

/** Splits a chronicle's JSONL text into its header and events. */
export function parseChronicle(text: string): Chronicle {
    const [header, ...events] = text.trimEnd().split("\n").map((line) => JSON.parse(line));
    return { header: header as ChronicleHeader, events: events as ChronicleEvent[] };
}
