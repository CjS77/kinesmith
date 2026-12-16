/**
 * The poll panel: how a poll is drawn in the conversation. Its question, then one button for each option. Once the poll is
 * answered, the chosen option fills with the accent colour and the others dim.
 */
import type { ChatPoll } from "./chat-state.js";

/** The poll panel for `poll`, as the chat state has it at one video time. */
export function drawPollPanel(poll: ChatPoll): HTMLElement {
    const panel = document.createElement("div");
    panel.className = "poll-panel";
    const question = panel.appendChild(document.createElement("div"));
    question.className = "poll-question";
    question.textContent = poll.question;
    panel.append(...poll.options.map((option) => optionButton(option, poll.chosen)));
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
