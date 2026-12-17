/** The watermark (`design/kinesmith-spec.md` §9): its text in the stage's bottom-right corner, over every scene. Pure. */

/** The watermark showing `text`, for the stage to place over its scene layers. */
export function drawWatermark(text: string): HTMLElement {
    const watermark = document.createElement("div");
    watermark.className = "watermark";
    watermark.textContent = text;
    return watermark;
}
