/**
 * The mail state: what a `mail` scene shows at one video time, worked out from its scene timing and the chronicle. Pure, so
 * the frame stays a function of `t`, and the mail thread only draws what it says.
 */
import { attachedFiles, placedEvents, skipShowing } from "./chat-state.js";
import type { Chronicle, FileEvent, MessageEvent, SceneTiming, Skip } from "./documents.js";

/** An arrived mail: its sender, its subject where it has one, its text, its arrived attachments and when it arrived. */
export interface Mail {
    id?: string;
    actor: string;
    subject?: string;
    text: string;
    /** The arrived files `attached_to` it, in the order they arrived; absent when none has. */
    files?: FileEvent[];
    /** The video time it arrived. */
    at_s: number;
}

export interface MailState {
    /** The scene's arrived mails, oldest first. */
    mails: Mail[];
    /** The skip chip showing, if any. */
    skipChip?: Skip;
}

/** The mail state of a `mail` scene at video time `t`, within the scene. */
export function mailState(scene: SceneTiming, chronicle: Chronicle, showSkips: boolean, t: number): MailState {
    const arrived = placedEvents(scene, chronicle).filter(({ timed }) => timed.at_s <= t);
    const files = arrived.flatMap(({ event }) => (event.kind === "file" ? [event] : []));
    const mails = arrived.flatMap(({ timed, event }) => (event.kind === "message" ? [mail(event, files, timed.at_s)] : []));
    const skipChip = showSkips ? skipShowing(scene, t) : undefined;
    return { mails, ...(skipChip && { skipChip }) };
}

function mail({ id, actor, subject, text }: MessageEvent, files: FileEvent[], at_s: number): Mail {
    const attached = attachedFiles(id, files);
    return { ...(id && { id }), actor, ...(subject && { subject }), text, ...(attached.length > 0 && { files: attached }), at_s };
}
