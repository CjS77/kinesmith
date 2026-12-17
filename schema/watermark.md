# The watermark JSON

|               |                                                                                       |
|---------------|---------------------------------------------------------------------------------------|
| **Status**    | Draft 0.1, a first pass, 2026-12-17. Proposed, not agreed                             |
| **Builds on** | `design/kinesmith-spec.md` §9; `design/context-map.md` §3 (application layer to player) |
| **Version**   | version 1: `"kinesmith": 1`                                                           |

The application layer (`crates/kinesmith`) decides whether a print is watermarked, from `--watermark` and the `watermark`
feature's default, and serves the player this JSON at `/watermark.json`. One JSON object.

| Field       | Type    | Meaning                                                                              |
|-------------|---------|--------------------------------------------------------------------------------------|
| `kinesmith` | integer | The format's version: `1`                                                            |
| `watermark` | string  | The watermark text to draw. Present when the print is watermarked; left out otherwise |

Watermarked:

```json
{"kinesmith": 1, "watermark": "Created by Kinesmith v0.1"}
```

Not watermarked:

```json
{"kinesmith": 1}
```
