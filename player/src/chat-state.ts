/**
 * The chat state: what a `chat` scene shows at one video time, worked out from its scene timing and the chronicle. Pure, so
 * the frame stays a function of `t`, and the scene drawers only draw what it says.
 */
import { chronicleEvent } from "./documents.js";
import type { Chronicle, ChronicleEvent, EditEvent, MessageEvent, SceneTiming, Skip, TimedEvent } from "./documents.js";

/** An arrived message: its id where it has one, its actor, whether it is the viewer's, its latest text and when it arrived. */
export interface ChatMessage {
    id?: string;
    actor: string;
    viewers: boolean;
    text: string;
    /** The video time it arrived. */
    at_s: number;
    /** The chronicle time it was sent. */
    chronicle_t: number;
}

export interface ChatState {
    /** The arrived messages, in order. */
    messages: ChatMessage[];
    /** The actors other than the viewer whose last `typing` is `on`. */
    typing: string[];
    /** The composer's text: the start of the viewer's message as typed so far, or empty outside a composing window. */
    composer: string;
    /** The skip chip showing, if any. */
    skipChip?: Skip;
}

/** A scene's event at its video time, with its chronicle event. */
interface PlacedEvent {
    timed: TimedEvent;
    event: ChronicleEvent;
}

/** The chat state of a `chat` scene with `viewer` at video time `t`, within the scene. */
export function chatState(scene: SceneTiming, chronicle: Chronicle, viewer: string, showSkips: boolean, t: number): ChatState {
    const placed = scene.events.map((timed) => ({ timed, event: chronicleEvent(chronicle, timed) }));
    const arrivedPlaced = placed.filter(({ timed }) => timed.at_s <= t);
    const arrived = arrivedPlaced.map(({ event }) => event);
    const skipChip = showSkips ? skipShowing(scene, t) : undefined;
    return {
        messages: arrivedMessages(arrivedPlaced, viewer),
        typing: typingActors(arrived, viewer),
        composer: composerText(placed, t),
        ...(skipChip && { skipChip }),
    };
}

/** The arrived messages, each with the text of its last arrived `edit`, else its own. */
function arrivedMessages(arrived: PlacedEvent[], viewer: string): ChatMessage[] {
    const edits = arrived.map(({ event }) => event).filter((event): event is EditEvent => event.kind === "edit");
    return arrived
        .filter((placed): placed is { timed: TimedEvent; event: MessageEvent } => placed.event.kind === "message")
        .map(({ timed, event: { id, actor, text, t: chronicle_t } }) => ({
            ...(id && { id }),
            actor,
            viewers: actor === viewer,
            text: edits.filter((edit) => edit.replaces === id).at(-1)?.text ?? text,
            at_s: timed.at_s,
            chronicle_t,
        }));
}

/** The actors other than the viewer whose last arrived `typing` is `on`, in the order they first typed. */
function typingActors(arrived: ChronicleEvent[], viewer: string): string[] {
    const lastTyping = new Map(arrived.flatMap((event) => (event.kind === "typing" ? [[event.actor, event.on] as const] : [])));
    return [...lastTyping].filter(([actor, on]) => on && actor !== viewer).map(([actor]) => actor);
}

/** The start of the message being composed at `t`, in proportion to how far through its composing window `t` is. */
function composerText(placed: PlacedEvent[], t: number): string {
    const composing = placed.find(({ timed }) => timed.composing_start_s !== undefined && timed.composing_start_s <= t && t < timed.at_s);
    if (!composing || composing.event.kind !== "message") {
        return "";
    }
    const { timed, event } = composing;
    const letters = Array.from(event.text);
    const progress = (t - timed.composing_start_s!) / (timed.at_s - timed.composing_start_s!);
    return letters.slice(0, Math.floor(letters.length * progress)).join("");
}

/** The skip whose chip shows at `t`: from the skip's `at_s` up to the next event's. */
function skipShowing(scene: SceneTiming, t: number): Skip | undefined {
    return scene.skips.find((skip) => {
        const next = scene.events.find((timed) => timed.at_s > skip.at_s)?.at_s ?? scene.end_s;
        return skip.at_s <= t && t < next;
    });
}
