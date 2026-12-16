# The storyboard JSON

|               |                                                                                                    |
|---------------|----------------------------------------------------------------------------------------------------|
| **Status**    | Draft 0.1, a first pass, 2026-12-16. Proposed, not agreed                                          |
| **Builds on** | `schema/storyboard.md`, whose checked storyboard this is written from; `design/context-map.md` §3 |
| **Version**   | version 1: `"kinesmith": 1` in the object                                                          |

The player gets each scene's content from this JSON form of a checked storyboard, not from the running order and not by parsing
TOML. It holds only what the player draws; a field the player doesn't draw yet is left out. It is one JSON object.

## 1 The top level

| Field        | Type    | Meaning                                                                              |
|--------------|---------|--------------------------------------------------------------------------------------|
| `kinesmith`  | integer | The format's version: `1`                                                            |
| `layout`     | string  | `"16:9"` or `"9:16"`, the storyboard's `layout`                                      |
| `show_skips` | boolean | The storyboard's `[pace]` `show_skips`, `true` if left out there: whether to draw skip chips |
| `scenes`     | array   | One object per scene, in storyboard order                                            |

## 2 A scene

Every scene has `kind`: `"chat"`, `"mail"`, `"pages"`, `"terminal"`, `"card"` or `"still"`. Every kind but `terminal` has
more so far; the epic that draws it adds its fields.

| Kind             | Its own fields                                                                                   |
|------------------|--------------------------------------------------------------------------------------------------|
| `card`           | `text`, as written in the storyboard: `{duration}` and `{length}` are left for the player        |
| `chat` or `mail` | `conversation`, `viewer` and `device`, below; a `chat` scene also `tap`, when it has one        |
| `pages`          | `file`, `pages`, `before`, `move` and `callouts`, below                                          |
| `still`          | `file`, and `label` when the scene has one                                                       |

| Field          | Type   | Meaning                                                                                              |
|----------------|--------|------------------------------------------------------------------------------------------------------|
| `conversation` | string | The conversation's id; where the storyboard leaves it out, the chronicle's one conversation          |
| `viewer`       | string | The viewer's actor id                                                                                |
| `device`       | string | `"phone"`, `"tablet"` or `"browser"`: the scene's `device`, else the storyboard's, else `"phone"`    |
| `tap`          | string | The id of the file or message the viewer touches as the scene ends; left out when there is none      |
| `file`         | string | The PDF or picture, as written in the storyboard: relative to the storyboard                         |
| `label`        | string | A `still` scene's label; left out when it has none                                                   |
| `pages`        | array  | The page numbers shown, from 1; where the storyboard leaves them out, every page of the PDF          |
| `before`       | string | The PDF the pages are compared against, as written; left out when there is none                      |
| `move`         | string | `"none"`, `"pan"` or `"zoom"`                                                                        |
| `callouts`     | array  | Each `{ "page": number, "text": string, "at": [x, y] }`, `x` and `y` from 0 to 1 across and down      |

## 3 An example

```json
{
  "kinesmith": 1,
  "layout": "16:9",
  "show_skips": true,
  "scenes": [
    { "kind": "card", "text": "A finished report, from one message." },
    { "kind": "chat", "conversation": "hq", "viewer": "owner", "device": "phone", "tap": "turn-1.pdf" },
    {
      "kind": "pages",
      "file": "assets/report-v1.pdf",
      "pages": [1, 2],
      "move": "pan",
      "callouts": [{ "page": 1, "text": "The standard template", "at": [0.5, 0.06] }]
    },
    { "kind": "still", "file": "assets/calendar.png", "label": "Rita's calendar, Friday 18 December" },
    { "kind": "card", "text": "Real session: {duration}. Shown in {length}." }
  ]
}
```
