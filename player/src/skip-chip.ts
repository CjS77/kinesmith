/**
 * The skip chip: marks a skipped wait with the chronicle time that really passed. The device's screen places it near its
 * top, over whatever is beneath; it is not an item in the message list. Pure.
 */
import { spanText } from "./span.js";

/** The words on the chip for a skip where `passedSeconds` really passed, e.g. `41 s later`. */
export function skipChipText(passedSeconds: number): string {
    return `${spanText(passedSeconds)} later`;
}

/** The chip for a skip where `passedSeconds` really passed, for a device's screen to place. */
export function drawSkipChip(passedSeconds: number): HTMLElement {
    const chip = document.createElement("div");
    chip.className = "skip-chip";
    chip.textContent = skipChipText(passedSeconds);
    return chip;
}
