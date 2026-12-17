#!/usr/bin/env python3
"""The donation addresses and the donors, rendered from `donations.toml` at the repository root.

`donations.toml` is the one source of both: a new donor or address goes live by editing that file alone.
repo_links.py replaces the `{{#donation-addresses}}` and `{{#donors}}` markers with `addresses_markdown` and
`donors_markdown`. Run as a script, it prints the addresses as an HTML table for site/build.sh.
"""

import html
import os
import sys
import tomllib

ADDRESSES_MARKER = "{{#donation-addresses}}"
DONORS_MARKER = "{{#donors}}"
DONATIONS_FILE = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))), "donations.toml")


class DonationsError(Exception):
    """`donations.toml` does not parse, or lacks `[addresses]` or `[donors]`."""


def load(path=DONATIONS_FILE):
    """The `[addresses]` and `[donors]` tables of `path`."""
    try:
        with open(path, "rb") as f:
            data = tomllib.load(f)
    except (OSError, tomllib.TOMLDecodeError) as e:
        raise DonationsError(f"{path}: {e}") from e
    missing = [t for t in ("addresses", "donors") if not isinstance(data.get(t), dict)]
    if missing:
        raise DonationsError(f"{path}: no [{'] or ['.join(missing)}] table")
    return data["addresses"], data["donors"]


def markdown_text(text):
    """`text` safe in a Markdown table cell: HTML escaped, and `|` cannot end the cell."""
    return html.escape(str(text)).replace("|", "&#124;")


def coins(value):
    if value is None:
        return ""
    return "🪙" if value <= 100 else "🪙🪙" if value <= 250 else "🪙🪙🪙"


def donor_name(donor):
    name = markdown_text(donor["name"])
    email = donor.get("email")
    return f'<a href="mailto:{html.escape(email)}">{name}</a>' if email else name


def addresses_markdown(addresses):
    rows = [f"| {markdown_text(c.upper())} | <code>{markdown_text(a)}</code> |" for c, a in addresses.items()]
    return "\n".join(["| Currency | Address |", "| --- | --- |", *rows])


def donors_markdown(donors):
    if not donors:
        return "No donors yet."
    rows = [f"| {donor_name(d)} | {coins(d.get('value'))} |" for d in donors.values()]
    return "\n".join(["| Donor | Donation |", "| --- | --- |", *rows])


def addresses_html(addresses):
    rows = [f"<tr><td>{html.escape(c.upper())}</td><td><code>{html.escape(a)}</code></td></tr>" for c, a in addresses.items()]
    return "\n".join(["<table>", "<tr><th>Currency</th><th>Address</th></tr>", *rows, "</table>"])


def render(content):
    """`content` with both markers replaced; the file is read only when a marker is present."""
    if ADDRESSES_MARKER not in content and DONORS_MARKER not in content:
        return content
    addresses, donors = load()
    return content.replace(ADDRESSES_MARKER, addresses_markdown(addresses)).replace(DONORS_MARKER, donors_markdown(donors))


if __name__ == "__main__":
    try:
        print(addresses_html(load()[0]))
    except DonationsError as e:
        print(f"donations: {e}", file=sys.stderr)
        sys.exit(1)
