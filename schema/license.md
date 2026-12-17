# The license and the licensing JSON

|               |                                                                                                   |
|---------------|---------------------------------------------------------------------------------------------------|
| **Status**    | Draft 0.1, a first pass, 2026-12-17. Proposed, not agreed                                         |
| **Builds on** | `design/context-map.md` §1 and §3 (Licensing); `schema/settings.md`, which says where a license is found |
| **Version**   | version 1: `kinesmith = 1` in the license file, `"kinesmith": 1` in the licensing JSON            |

Two formats belong to the Licensing context: the license file a licensee is given (§1), and the licensing JSON it hands the player (§2).

## 1 The license file

A TOML file, signed by the developer and checked offline.

```toml
kinesmith = 1
id = "KS-2026-0042"
licensee = "Example Ltd"
contact = "video@example.com"
until = "2027-12-31"
scheme = "ed25519"
signature = "q83vEjRWeJq8..."
```

| Field       | Type    | Needed | Meaning                                                                    |
|-------------|---------|--------|----------------------------------------------------------------------------|
| `kinesmith` | integer | yes    | The format's version: `1`                                                  |
| `id`        | string  | yes    | The license id. Not empty                                                  |
| `licensee`  | string  | yes    | The licensee's name. Not empty                                             |
| `contact`   | string  | yes    | How to reach the licensee. Not empty                                       |
| `until`     | string  | yes    | The last day the license is valid, as `YYYY-MM-DD`                         |
| `scheme`    | string  | yes    | The signature scheme: `"ed25519"`, the only scheme so far                  |
| `signature` | string  | yes    | The signature over the signed bytes (§1.1), in standard base64, of the length the scheme gives |

`scheme` names the algorithm and `signature` has no fixed length, so another scheme, such as a post-quantum one, is added as a new
`scheme` value without changing this format, the metadata tags or their callers.

### 1.1 The signed bytes

The signature is over this byte string:

1. the domain separator `kinesmith-license-v1\0` (the ASCII text and one zero byte);
2. then, in this order, `scheme`, `id`, `licensee`, `contact` and `until`, each as its length in bytes as a `u64`, big-endian,
   followed by its UTF-8 bytes.

## 2 The licensing JSON

Served to the player at `/licensing.json`. One JSON object.

| Field       | Type    | Meaning                                                                                    |
|-------------|---------|--------------------------------------------------------------------------------------------|
| `kinesmith` | integer | The format's version: `1`                                                                  |
| `watermark` | string  | The watermark text to draw. Present in the community edition, and with `--watermark`; left out otherwise |

The community edition:

```json
{"kinesmith": 1, "watermark": "Created by Kinesmith vNN.nn"}
```

Licensed, without `--watermark`:

```json
{"kinesmith": 1}
```
