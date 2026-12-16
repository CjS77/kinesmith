/**
 * The working block: an actor's run of tool calls, drawn as one block in the message list. It grows a line as each call
 * returns, the line growing in over the same ease-in as a bubble: the `tool`, its `summary`, and a tick, or a cross in
 * the failure colour when the call failed. How long a call ran isn't drawn.
 */
import type { ToolCallLine, WorkingBlock } from "./chat-state.js";
import { grownIn } from "./phone.js";

/** The block of `block`'s returned calls at video time `t`, one compact line each. */
export function drawWorkingBlock(block: WorkingBlock, t: number): HTMLElement {
    const lines = document.createElement("div");
    lines.className = "working-block";
    lines.append(...block.calls.map((call) => toolCallRow(call, t)));
    return lines;
}

/** A call's line, cut to the height it has grown to by `t`. */
function toolCallRow(call: ToolCallLine, t: number): HTMLElement {
    const row = element("tool-call-row");
    const grown = grownIn(call.at_s, t);
    if (grown < 1) {
        row.style.gridTemplateRows = `${grown}fr`;
    }
    const line = element(call.ok ? "tool-call" : "tool-call failed");
    line.append(element("tool-mark", call.ok ? "✓" : "✗"), element("tool-name", call.tool), element("tool-summary", call.summary));
    row.append(line);
    return row;
}

function element(className: string, text = ""): HTMLElement {
    const div = document.createElement("div");
    div.className = className;
    div.textContent = text;
    return div;
}
