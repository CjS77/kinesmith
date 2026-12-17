#!/usr/bin/env python3
"""Check the WCAG 2.x contrast ratio of every text and background pair in the brand palette.

Reads the colours from tokens.css beside this file, so the check always runs on the palette as shipped.
Every pair is body text and must reach AA, 4.5:1. Prints one line per pair and exits 1 if any fails.

    python3 assets/brand/contrast.py
"""

import re
import sys
from pathlib import Path

AA_BODY = 4.5

# (text, background, where the pair is used)
PAIRS = [
    ("ink", "paper", "body text, light"),
    ("ink", "card", "sidebar, search and popups, light"),
    ("ink", "chalk", "inline code, table heads and popup hover, light"),
    ("ink", "marquee-wash", "search hits, light"),
    ("ink-muted", "paper", "secondary text, light"),
    ("ink-muted", "card", "sidebar labels, light"),
    ("ink-muted", "chalk", "secondary text in table heads, light"),
    ("marquee-deep", "paper", "links and reel numbers, light"),
    ("marquee-deep", "card", "the active sidebar link, light"),
    ("marquee-deep", "chalk", "links in table heads, light"),
    ("silver", "screen", "body text, dark; the menu bar"),
    ("silver", "house", "sidebar, code and popups, dark"),
    ("silver", "aisle", "inline code, table heads and popup hover, dark; the copy button on hover"),
    ("silver", "marquee-dusk", "search hits, dark"),
    ("ash", "screen", "secondary text, dark; menu bar icons"),
    ("ash", "house", "sidebar labels; code comments; the copy button"),
    ("ash", "aisle", "secondary text in table heads, dark"),
    ("marquee", "screen", "links and reel numbers, dark; the menu bar"),
    ("marquee", "house", "the active sidebar link; code keywords"),
    ("marquee", "aisle", "links in table heads, dark"),
    ("gel-green", "house", "code strings"),
    ("gel-rose", "house", "code numbers and literals"),
    ("gel-blue", "house", "code names"),
    ("screen", "marquee", "text on an amber button"),
]


def read_tokens(css: Path) -> dict[str, str]:
    return dict(re.findall(r"--ks-([a-z-]+):\s*(#[0-9A-Fa-f]{6})\s*;", css.read_text()))


def luminance(hex_colour: str) -> float:
    def linear(channel: int) -> float:
        c = channel / 255
        return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4

    r, g, b = (int(hex_colour[i : i + 2], 16) for i in (1, 3, 5))
    return 0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)


def ratio(fg: str, bg: str) -> float:
    lighter, darker = sorted((luminance(fg), luminance(bg)), reverse=True)
    return (lighter + 0.05) / (darker + 0.05)


def main() -> int:
    tokens = read_tokens(Path(__file__).with_name("tokens.css"))
    results = [(fg, bg, use, ratio(tokens[fg], tokens[bg])) for fg, bg, use in PAIRS]
    for fg, bg, use, r in results:
        verdict = "pass" if r >= AA_BODY else "FAIL"
        print(f"{verdict}  {r:5.2f}:1  {fg:>12} on {bg:<12}  {use}")
    failures = sum(r < AA_BODY for *_, r in results)
    print(f"\n{len(results) - failures} of {len(results)} pairs reach AA ({AA_BODY}:1).")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
