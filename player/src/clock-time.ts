/** The clock time a chronicle moment is shown at, as a chat app writes beside a message. */

/** The clock time, `HH:MM` on a 24-hour clock, of chronicle time `t` after `started`, shown in `timeZone` (UTC if left out). */
export function clockTime(started: string, timeZone: string | undefined, t: number): string {
    const at = new Date(Date.parse(started) + t * 1000);
    return new Intl.DateTimeFormat("en-GB", { timeZone: timeZone ?? "UTC", hour: "2-digit", minute: "2-digit", hourCycle: "h23" }).format(at);
}
