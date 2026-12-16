/**
 * The poll panel: how a poll is drawn in the conversation. Its question, then one button for each option. Once the poll is
 * answered, the chosen option fills with the accent colour and the others dim; when the viewer answered it, their touch plays
 * on the chosen option.
 */
import type { ChatPoll } from "./chat-state.js";
import { drawTouch } from "./touch.js";

/** The poll panel for `poll`, as the chat state has it at video time `t`. */
export function drawPollPanel(poll: ChatPoll, t: number): HTMLElement {
    const panel = document.createElement("div");
    panel.className = "poll-panel";
    const question = panel.appendChild(document.createElement("div"));
    question.className = "poll-question";
    question.textContent = poll.question;
    const buttons = poll.options.map((option) => optionButton(option, poll.chosen));
    const touch = poll.touch_s === undefined ? undefined : drawTouch(poll.touch_s, t);
    buttons.find((button) => button.textContent === poll.chosen)?.append(...(touch ? [touch] : []));
    panel.append(...buttons);
    return panel;
}

/** An option's button: plain while the poll is open, then `chosen` or `dimmed` once it is answered. */
function optionButton(option: string, chosen: string | undefined): HTMLElement {
    const button = document.createElement("div");
    const answered = chosen === undefined ? "" : option === chosen ? " chosen" : " dimmed";
    button.className = `poll-option${answered}`;
    button.textContent = option;
    return button;
}
