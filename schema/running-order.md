# The running order JSON

|               |                                                                                                       |
|---------------|-------------------------------------------------------------------------------------------------------|
| **Status**    | Draft 0.1, a first pass, 2026-12-16. Proposed, not agreed                                             |
| **Builds on** | `schema/storyboard.md` and `schema/chronicle.md`, whose checked forms it is worked out from; `design/context-map.md` §3 |
| **Version**   | version 1: `"kinesmith": 1` in the object                                                             |

The player gets the print's timing from this JSON form of the running order: when each scene starts and ends in video time, when
each of a `chat` or `mail` scene's events shows, where skips fall, and when transitions, chapters and the thumbnail happen. It is pure
timing: each scene's content comes from the storyboard JSON, and each event's content from the chronicle. It is one JSON object.

Every time is in seconds, as a JSON number. A field ending in `_s` is either a point in video time, counted from the start of the
print, or a span; the tables say which. The numbers are as Rust works them out, so they may carry rounding noise such as
`19.599999999999998`.

## 1 The top level

| Field            | Type    | Meaning                                                                                        |
|------------------|---------|------------------------------------------------------------------------------------------------|
| `kinesmith`      | integer | The format's version: `1`                                                                      |
| `length_s`       | number  | The print's length, the sum of its scenes' lengths: what a card shows as `{length}`            |
| `duration_s`     | number  | The chronicle's duration, in chronicle time: what a card shows as `{duration}`                 |
| `thumbnail_at_s` | number  | The video time of the thumbnail frame. Left out if no scene has `thumbnail_s`                  |
| `chapters`       | array   | One object per chapter, in order; see §2. Empty if no scene has `chapter`                      |
| `scenes`         | array   | One object per scene, in storyboard order, so the same index as in the storyboard JSON; see §3 |

## 2 A chapter

| Field     | Type   | Meaning                                                  |
|-----------|--------|----------------------------------------------------------|
| `name`    | string | The scene's `chapter`                                    |
| `start_s` | number | The video time the chapter starts: its scene's `start_s` |

## 3 A scene

| Field               | Type   | Meaning                                                                                          |
|---------------------|--------|--------------------------------------------------------------------------------------------------|
| `start_s`           | number | The video time the scene starts: the previous scene's `end_s`, or `0` for the first              |
| `end_s`             | number | The video time the scene ends: its start plus its scene length                                   |
| `narration_start_s` | number | When its narration begins: `start_s` plus the narration's `offset_s`. Left out with no narration |
| `transition_in`     | object | When its `transition_in` plays, over the scene's first seconds; see §3.3. Left out for a cut     |
| `transition_out`    | object | When its `transition_out` plays, over the scene's last seconds; see §3.3. Left out for a cut     |
| `events`            | array  | A `chat` or `mail` scene's events in line order; see §3.1. Empty for other kinds                 |
| `skips`             | array  | A `chat` or `mail` scene's skips in order; see §3.2. Empty for other kinds and with no skips     |

### 3.1 An event

An event is named by its `id` where it has one, else by its `line` in the chronicle: exactly one of the two is present.

| Field  | Type    | Meaning                                                 |
|--------|---------|---------------------------------------------------------|
| `id`   | string  | The event's `id` in the chronicle                       |
| `line` | integer | The event's line in the chronicle, where it has no `id` |
| `at_s` | number  | The video time the event shows                          |
| `composing_start_s` | number | The video time composing starts: the event's `at_s` less the 1.5 s composing window. Only on the viewer's message in a `chat` scene; every other event leaves it out |

### 3.2 A skip

| Field      | Type   | Meaning                                                                                   |
|------------|--------|-------------------------------------------------------------------------------------------|
| `at_s`     | number | The video time where the shortened wait starts                                            |
| `passed_s` | number | The chronicle time that really passed over the wait, a span in seconds, for the skip chip |

### 3.3 A transition window

| Field       | Type   | Meaning                                                                             |
|-------------|--------|-------------------------------------------------------------------------------------|
| `kind`      | string | `"fade"` or `"slide"`, as in the storyboard                                         |
| `direction` | string | A slide's `direction`: `"left"`, `"right"`, `"up"` or `"down"`. Left out for a fade |
| `start_s`   | number | The video time it starts                                                            |
| `end_s`     | number | The video time it ends: `start_s` plus its `duration_s`                             |

## 4 An example

This example predates the composing window: `turn-1.ask`, the viewer's message, has no `composing_start_s` yet, and it and
everything after it move when the running order adds it.

UA-1's running order with no narration clips, cut to its first two scenes:

```json
{
  "kinesmith": 1,
  "length_s": 48.3,
  "duration_s": 140.2,
  "thumbnail_at_s": 27.6,
  "chapters": [
    { "name": "The request", "start_s": 4.0 },
    { "name": "Adding pictures", "start_s": 25.6 }
  ],
  "scenes": [
    {
      "start_s": 0.0,
      "end_s": 4.0,
      "transition_in": { "kind": "fade", "start_s": 0.0, "end_s": 0.5 },
      "transition_out": { "kind": "fade", "start_s": 3.5, "end_s": 4.0 },
      "events": [],
      "skips": []
    },
    {
      "start_s": 4.0,
      "end_s": 19.6,
      "narration_start_s": 4.0,
      "events": [
        { "id": "turn-1", "at_s": 4.0 },
        { "id": "turn-1.ask", "at_s": 4.4 },
        { "line": 4, "at_s": 6.1 },
        { "line": 5, "at_s": 8.1 },
        { "line": 6, "at_s": 8.8 },
        { "line": 7, "at_s": 10.8 },
        { "line": 8, "at_s": 12.8 },
        { "line": 9, "at_s": 14.8 },
        { "line": 10, "at_s": 16.6 },
        { "line": 11, "at_s": 17.5 },
        { "id": "turn-1.reply", "at_s": 17.9 },
        { "id": "turn-1.pdf", "at_s": 18.1 }
      ],
      "skips": [
        { "at_s": 6.1, "passed_s": 4.7 },
        { "at_s": 8.8, "passed_s": 40.7 },
        { "at_s": 10.8, "passed_s": 2.8 },
        { "at_s": 12.8, "passed_s": 7.3 }
      ]
    }
  ]
}
```

A slide's window carries its direction, as in UA-5's third scene:

```json
{ "kind": "slide", "direction": "left", "start_s": 15.1, "end_s": 15.7 }
```
