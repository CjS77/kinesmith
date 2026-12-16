/**
 * The file chip: how a non-image file is drawn, as an icon for its type and its name. A message's bubble holds the chips
 * of its files; a mail shows them as its attachments. Pure.
 */
import type { FileEvent } from "./documents.js";

const ICON_FRAME = 'xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5"';

/** The three icons, static inline SVG: a PDF, a calendar (`text/calendar`), and any other type. */
const ICONS = {
    pdf:
        `<svg ${ICON_FRAME}><path d="M6 2h8l4 4v16H6z"/><path d="M14 2v4h4"/>`
        + `<text x="12" y="17" font-size="6" text-anchor="middle" fill="currentColor" stroke="none">PDF</text></svg>`,
    calendar: `<svg ${ICON_FRAME}><rect x="3" y="5" width="18" height="16" rx="2"/><path d="M3 10h18M8 3v4M16 3v4"/></svg>`,
    other: `<svg ${ICON_FRAME}><path d="M6 2h8l4 4v16H6z"/><path d="M14 2v4h4"/></svg>`,
} as const;

/** Which icon a file's `mime` takes. */
export function fileIcon(mime: string): keyof typeof ICONS {
    return mime === "application/pdf" ? "pdf" : mime === "text/calendar" ? "calendar" : "other";
}

/** The name a chip shows: the file's `name`, or else the file name at the end of its `path`. */
export function fileChipName({ name, path }: Pick<FileEvent, "name" | "path">): string {
    return name ?? path.split("/").at(-1)!;
}

/** The chip for `file`: its type's icon and its name. */
export function fileChip(file: FileEvent): HTMLElement {
    const icon = document.createElement("span");
    icon.className = `file-icon ${fileIcon(file.mime)}`;
    icon.innerHTML = ICONS[fileIcon(file.mime)];
    const name = document.createElement("span");
    name.className = "file-name";
    name.textContent = fileChipName(file);
    const chip = document.createElement("div");
    chip.className = "file-chip";
    chip.append(icon, name);
    return chip;
}
