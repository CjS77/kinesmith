/**
 * The chat state: what a `chat` scene shows at one video time, worked out from its scene timing and the chronicle. Pure, so
 * the frame stays a function of `t`, and the scene drawers only draw what it says.
 */
import { chronicleEvent } from "./documents.js";
import type {
    Chronicle, ChronicleEvent, EditEvent, FileEvent, MessageEvent, PollAnswerEvent, PollEvent, ReactionEvent, SceneTiming, Skip,
    TimedEvent,
} from "./documents.js";

/** An arrived message: its id where it has one, its actor, whether it is the viewer's, its latest text, its arrived files
 *  and when it arrived. */
export interface ChatMessage {
    kind: "message";
    id?: string;
    actor: string;
    viewers: boolean;
    text: string;
    /** The arrived files `attached_to` it, in the order they arrived; absent when none has. */
    files?: FileEvent[];
    /** The video time it arrived. */
    at_s: number;
    /** The chronicle time it was sent. */
    chronicle_t: number;
}

/** An arrived poll: its id, its actor, whether it is the viewer's, its question and options, and when it arrived. */
export interface ChatPoll {
    kind: "poll";
    id: string;
    actor: string;
    viewers: boolean;
    question: string;
    options: string[];
    /** The option its arrived `poll_answer` chose, once one has arrived. */
    chosen?: string;
    /** The video time of that `poll_answer`, when it is the viewer's: their touch on the chosen option starts then. */
    touch_s?: number;
    /** The video time it arrived. */
    at_s: number;
}

/** A returned tool call, as its working block shows it. */
export interface ToolCallLine {
    tool: string;
    summary: string;
    ok: boolean;
    /** The video time it returned. */
    at_s: number;
}

/** A working block: a run of one actor's tool calls with no message, poll or file between them, holding those returned so far. */
export interface WorkingBlock {
    kind: "working-block";
    actor: string;
    viewers: boolean;
    /** The returned calls, in order; never empty. */
    calls: ToolCallLine[];
    /** The video time its first call returned. */
    at_s: number;
}

/** An item in the conversation: a message, a poll or a working block. */
export type ChatItem = ChatMessage | ChatPoll | WorkingBlock;

/** One emoji on a message, file or poll, and how many actors chose it. */
export interface ReactionCount {
    emoji: string;
    count: number;
}

export interface ChatState {
    /** The arrived messages, polls and working blocks, in the order they arrived. */
    items: ChatItem[];
    /** The arrived reactions not taken away by an arrived redaction, by the id of the message, file or poll they name; each
     *  id's emoji in the order they first arrived. Absent when there are none. */
    reactions?: Record<string, ReactionCount[]>;
    /** The actors other than the viewer whose last `typing` is `on`. */
    typing: string[];
    /** The composer's text: the start of the viewer's message as typed so far, or empty outside a composing window. */
    composer: string;
    /** The video time the viewer's latest arrived message was sent: their touch on the send button starts then. */
    sendTouch_s?: number;
    /** The skip chip showing, if any. */
    skipChip?: Skip;
}

/** A scene's event at its video time, with its chronicle event. */
export interface PlacedEvent {
    timed: TimedEvent;
    event: ChronicleEvent;
}

/** The scene's events, each with its chronicle event. */
export function placedEvents(scene: SceneTiming, chronicle: Chronicle): PlacedEvent[] {
    return scene.events.map((timed) => ({ timed, event: chronicleEvent(chronicle, timed) }));
}

/** The files among `files` that are `attached_to` the message `id`, in their order; none when it has no id. */
export function attachedFiles(id: string | undefined, files: FileEvent[]): FileEvent[] {
    return id === undefined ? [] : files.filter((file) => file.attached_to === id);
}

/** The chat state of a `chat` scene with `viewer` at video time `t`, within the scene. */
export function chatState(scene: SceneTiming, chronicle: Chronicle, viewer: string, showSkips: boolean, t: number): ChatState {
    const placed = placedEvents(scene, chronicle);
    const arrivedPlaced = placed.filter(({ timed }) => timed.at_s <= t);
    const arrived = arrivedPlaced.map(({ event }) => event);
    const skipChip = showSkips ? skipShowing(scene, t) : undefined;
    const items = arrivedItems(arrivedPlaced, viewer);
    const sendTouch_s = items.filter((item) => item.kind === "message" && item.viewers).at(-1)?.at_s;
    const reactions = reactionsOn(arrived);
    return {
        items,
        ...(Object.keys(reactions).length > 0 && { reactions }),
        typing: typingActors(arrived, viewer),
        composer: composerText(placed, t),
        ...(sendTouch_s !== undefined && { sendTouch_s }),
        ...(skipChip && { skipChip }),
    };
}

/** The arrived messages, polls and working blocks, in arrival order. */
function arrivedItems(arrived: PlacedEvent[], viewer: string): ChatItem[] {
    const events = arrived.map(({ event }) => event);
    const edits = events.filter((event): event is EditEvent => event.kind === "edit");
    const answers = arrived.filter((placed): placed is AnswerPlaced => placed.event.kind === "poll_answer");
    const files = events.filter((event): event is FileEvent => event.kind === "file");
    return arrived.flatMap(({ timed, event }, i): ChatItem[] => {
        switch (event.kind) {
            case "message":
                return [chatMessage(timed, event, edits, files, viewer)];
            case "poll":
                return [chatPoll(timed, event, answers, viewer)];
            case "tool_call":
                return startsRun(arrived, i, event.actor) ? [workingBlock(arrived.slice(i), event.actor, viewer)] : [];
            default:
                return [];
        }
    });
}

/** A message, with the text of its last arrived `edit`, else its own, and the arrived files attached to it. */
function chatMessage(
    timed: TimedEvent,
    { id, actor, text, t: chronicle_t }: MessageEvent,
    edits: EditEvent[],
    files: FileEvent[],
    viewer: string,
): ChatMessage {
    const attached = attachedFiles(id, files);
    return {
        kind: "message",
        ...(id && { id }),
        actor,
        viewers: actor === viewer,
        text: edits.filter((edit) => edit.replaces === id).at(-1)?.text ?? text,
        ...(attached.length > 0 && { files: attached }),
        at_s: timed.at_s,
        chronicle_t,
    };
}

/** An arrived `poll_answer`, with its video time. */
interface AnswerPlaced extends PlacedEvent {
    event: PollAnswerEvent;
}

/** A poll, with the option of its last arrived `poll_answer`, if any, and that answer's video time if it is the viewer's. */
function chatPoll(timed: TimedEvent, { id, actor, question, options }: PollEvent, answers: AnswerPlaced[], viewer: string): ChatPoll {
    const answer = answers.filter(({ event }) => event.poll === id).at(-1);
    const chosen = answer?.event.option;
    const touch_s = answer?.event.actor === viewer ? answer.timed.at_s : undefined;
    return {
        kind: "poll",
        id,
        actor,
        viewers: actor === viewer,
        question,
        options,
        ...(chosen && { chosen }),
        ...(touch_s !== undefined && { touch_s }),
        at_s: timed.at_s,
    };
}

/** The kinds that end a run of tool calls, or carry one on. */
const RUN_KINDS = new Set(["message", "poll", "file", "tool_call"]);

/** Whether `actor`'s tool call `arrived[i]` starts a run: the message, poll, file or tool call before it isn't a call by `actor`. */
function startsRun(arrived: PlacedEvent[], i: number, actor: string): boolean {
    const before = arrived.slice(0, i).filter(({ event }) => RUN_KINDS.has(event.kind)).at(-1)?.event;
    return before?.kind !== "tool_call" || before.actor !== actor;
}

/** The working block of the run starting at `run[0]`, `actor`'s tool call: its calls up to the next message, poll, file or other call. */
function workingBlock(run: PlacedEvent[], actor: string, viewer: string): WorkingBlock {
    const ends = run.findIndex(({ event }) => RUN_KINDS.has(event.kind) && (event.kind !== "tool_call" || event.actor !== actor));
    const calls = (ends < 0 ? run : run.slice(0, ends)).flatMap(({ timed, event }) =>
        event.kind === "tool_call" ? [{ tool: event.tool, summary: event.summary, ok: event.ok, at_s: timed.at_s }] : [],
    );
    return { kind: "working-block", actor, viewers: actor === viewer, calls, at_s: calls[0].at_s };
}

/** The arrived reactions that no arrived redaction names, counted by the id they react to. */
function reactionsOn(arrived: ChronicleEvent[]): Record<string, ReactionCount[]> {
    const redacted = new Set(arrived.flatMap((event) => (event.kind === "redaction" ? [event.redacts] : [])));
    const reactions = arrived.filter(
        (event): event is ReactionEvent => event.kind === "reaction" && (event.id === undefined || !redacted.has(event.id)),
    );
    const targets = new Set(reactions.map((reaction) => reaction.reacts_to));
    return Object.fromEntries([...targets].map((target) => [target, counted(reactions.filter(({ reacts_to }) => reacts_to === target))]));
}

/** Each emoji among `reactions`, in the order it first arrived, with the number of actors who chose it. */
function counted(reactions: ReactionEvent[]): ReactionCount[] {
    const emojis = new Set(reactions.map(({ emoji }) => emoji));
    return [...emojis].map((emoji) => ({
        emoji,
        count: new Set(reactions.filter((reaction) => reaction.emoji === emoji).map(({ actor }) => actor)).size,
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
export function skipShowing(scene: SceneTiming, t: number): Skip | undefined {
    return scene.skips.find((skip) => {
        const next = scene.events.find((timed) => timed.at_s > skip.at_s)?.at_s ?? scene.end_s;
        return skip.at_s <= t && t < next;
    });
}
