/**
 * The mail thread: how a `mail` scene's mails are drawn in the browser's view. Each mail shows its sender's name and
 * `handle`, its subject, its text and its attachments' file chips. The oldest sits at the top; once the thread is taller
 * than the view, the newest stays in view and the oldest leave over the top. A new mail grows in as a chat bubble does.
 */
import type { Chronicle } from "./documents.js";
import { fileChip } from "./file-chip.js";
import type { Mail, MailState } from "./mail-state.js";
import { messageHtml } from "./message-text.js";
import { grownIn } from "./phone.js";

/** The browser's view holding the mails of `state` at video time `t`. */
export function drawMailThread(chronicle: Chronicle, state: MailState, t: number): HTMLElement {
    const thread = element("mail-thread");
    thread.append(...state.mails.map((mail) => mailRow(mail, chronicle, t)));
    const view = element("mail-view");
    view.append(thread);
    return view;
}

/** A mail's row in the thread, cut to the height it has grown to by `t`. */
function mailRow(mail: Mail, chronicle: Chronicle, t: number): HTMLElement {
    const row = element("mail-row");
    const grown = grownIn(mail.at_s, t);
    if (grown < 1) {
        row.style.gridTemplateRows = `${grown}fr`;
    }
    row.append(drawMail(mail, chronicle));
    return row;
}

/** A mail: its sender, its subject, its text and its attachments. */
function drawMail(mail: Mail, chronicle: Chronicle): HTMLElement {
    const { name, handle } = chronicle.header.actors[mail.actor];
    const sender = element("mail-sender");
    sender.append(element("mail-sender-name", name), ...(handle ? [element("mail-handle", `<${handle}>`)] : []));
    const text = element("message-text");
    text.innerHTML = messageHtml(mail.text);
    const box = element("mail");
    box.append(element("mail-subject", mail.subject ?? ""), sender, text, ...(mail.files ?? []).map(fileChip));
    return box;
}

function element(className: string, text = ""): HTMLElement {
    const div = document.createElement("div");
    div.className = className;
    div.textContent = text;
    return div;
}
