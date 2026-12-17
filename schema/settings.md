# The project settings

|               |                                                                                             |
|---------------|---------------------------------------------------------------------------------------------|
| **Status**    | Draft 0.1, a first pass, 2026-12-17. Proposed, not agreed                                   |
| **Builds on** | `schema/storyboard.md` §1, whose `voice` names a voice in these settings                    |
| **Version**   | none yet                                                                                    |

`kinesmith.toml`. The project settings say how to reach the speech provider, what each voice a storyboard names stands for, and
where the license is.

```toml
license = "kinesmith-license.toml"      # optional: the license file, see schema/license.md

[provider]
kind = "venice"                         # the only kind so far, and the default
url = "https://api.venice.ai/api/v1"    # the default for venice
socket = "/run/iron-vault/proxy.sock"   # optional: reach the url through this Unix socket
key_env = "VENICE_API_KEY"              # optional: send this variable's value as the bearer key

[voices.narrator]
model = "tts-kokoro"
voice = "bm_george"
```

## 1 Which file each table comes from

kinesmith looks for `kinesmith.toml` in the storyboard's folder and in each folder above it, then for `~/.config/kinesmith.toml`.
`[provider]` and `[voices]` are each taken whole from the first of these files that has that table; the two tables need not come
from the same file. A project can so commit its voices while the machine's own file says how to reach the provider.

`license` is taken from the first of these files that sets it, and a relative path is resolved against that file's folder.
`--license <path>` on `kinesmith preview` and `kinesmith render` overrides it. With neither, there is no license.

If no file has `[provider]`, the provider is `venice` with its defaults. If no file has `[voices]`, no voice is named.

A field this document doesn't list is refused, with the path of the file it is in.

## 2 `[provider]`

| Field     | Type   | Needed | Meaning                                                                                       |
|-----------|--------|--------|-----------------------------------------------------------------------------------------------|
| `kind`    | string | no     | The kind of speech provider: `"venice"`, the only kind so far and the default                 |
| `url`     | string | no     | Where the provider's API is. For `venice`, `"https://api.venice.ai/api/v1"` if left out       |
| `socket`  | path   | no     | A Unix socket to reach `url` through, such as a proxy that adds the key                       |
| `key_env` | string | no     | The name of an environment variable whose value is sent as the bearer key. None if left out   |

## 3 `[voices.<name>]`

One table per voice, named by what a storyboard's `voice` says.

| Field   | Type   | Needed | Meaning                                                      |
|---------|--------|--------|--------------------------------------------------------------|
| `model` | string | yes    | The provider's speech model, such as `"tts-kokoro"`          |
| `voice` | string | yes    | The provider's own name for the voice, such as `"bm_george"` |

A storyboard's `voice` that no `[voices]` table names is an error that lists the settings files looked in.
