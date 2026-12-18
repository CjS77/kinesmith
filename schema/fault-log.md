# kinesmith: The fault log

|               |                                                                                                  |
|---------------|--------------------------------------------------------------------------------------------------|
| **Status**    | Draft 0.1, a first pass, 2026-12-17. Proposed, not agreed                                        |
| **Builds on** | `schema/chronicle.md`, whose lines it reports on; `design/context-map.md` §1, SDK                |

A streamer can write a fault log beside the chronicle it writes. It is optional. The file is JSONL: one JSON object per line, one
line per faulty event, in the order the events were submitted.

<!-- ANCHOR: fields -->
| Field    | Type             | Meaning                                                                                                   |
|----------|------------------|-----------------------------------------------------------------------------------------------------------|
| `line`   | integer          | The chronicle line the event, or its placeholder, is on. If it is not written, the line it would have had |
| `action` | string           | `kept`, `replaced` or `aborted`, after the fault policy `Keep`, `Replace` or `Abort`; or `dropped`        |
| `faults` | array of strings | Each fault's message, in the words `kinesmith check` uses                                                 |
| `event`  | object           | The event as the recorder submitted it, with its `t`                                                      |

An entry with action `dropped` is for a reference to an unknown source key under the unknown-source-key policy `Drop`:
the event was left out, or, for a message, written without `reply_to`. Its `faults` are that reference's alone; a message
whose other fields are faulty gets a second entry, with the fault policy's action, for those.

Each string in `faults` is the message alone, not the `line N:` that `kinesmith check` puts before it; `line` gives that.

```json
{"line": 9, "action": "replaced", "faults": ["`actor` `bob` is not one of the header's actors"], "event": {"t": 99.1, "kind": "message", "actor": "bob", "conversation": "hq", "text": "On my way."}}
```

**Under `Keep`,** the log says what `kinesmith check` would say of the chronicle, apart from assets that don't exist: only
`kinesmith check` tests those, since the streamer does not look at `assets/`.
<!-- ANCHOR_END: fields -->
