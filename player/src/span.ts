/** The span format: how a card writes a duration or a length. Pure. */

/** `seconds` rounded to whole seconds: `45 s` under a minute, `5 min 13 s` from a minute, `2 min` on an exact minute. */
export function spanText(seconds: number): string {
    const whole = Math.round(seconds);
    const [minutes, rest] = [Math.floor(whole / 60), whole % 60];
    if (minutes === 0) {
        return `${rest} s`;
    }
    return rest === 0 ? `${minutes} min` : `${minutes} min ${rest} s`;
}

/** A card's text with `{duration}` and `{length}` filled in from the running order's `duration_s` and `length_s`. */
export function cardText(text: string, durationSeconds: number, lengthSeconds: number): string {
    return text.replaceAll("{duration}", spanText(durationSeconds)).replaceAll("{length}", spanText(lengthSeconds));
}
