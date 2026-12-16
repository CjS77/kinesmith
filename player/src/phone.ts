/**
 * The phone: the device a `chat` scene is drawn on, which belongs to the scene's viewer. A phone frame centred on the
 * stage holds a title bar with the conversation's `title`, the message list and the composer.
 */
import type { Chronicle } from "./documents.js";

/** A layer covering the stage with the phone for `conversation`, a conversation id in the chronicle's header. */
export function drawPhone(conversation: string, chronicle: Chronicle): HTMLElement {
    const titleBar = element("title-bar", chronicle.header.conversations[conversation].title);
    const composer = element("composer");
    composer.append(element("text-field"), element("send-button", "↑"));
    const screen = element("screen");
    screen.append(titleBar, element("message-list"), composer);
    const phone = element("phone");
    phone.append(screen);
    const layer = element("phone-scene");
    layer.append(phone);
    return layer;
}

function element(className: string, text = ""): HTMLElement {
    const div = document.createElement("div");
    div.className = className;
    div.textContent = text;
    return div;
}
