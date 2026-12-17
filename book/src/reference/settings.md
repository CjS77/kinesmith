# Project settings

The project settings say how to reach the speech provider, and what each voice a storyboard names stands for. They live
in files named `kinesmith.toml`.

This page is the reference for those files. Its tables come from the
[settings schema](../../../schema/settings.md), which defines every field once. A field that isn't listed is refused,
with the path of the file it is in.

Only narration needs the settings. `kinesmith preview` and `kinesmith render` read them when a scene of the storyboard
has narration; `kinesmith check` never reads them.

## Where kinesmith looks

kinesmith looks for `kinesmith.toml` in the storyboard's folder and in each folder above it, up to the root, then for
`~/.config/kinesmith.toml`. Nearer files come first.

## Which table comes from which file

`[provider]` and `[voices]` are each taken whole from the first file that has that table. The two tables need not come
from the same file, and neither is merged across files: a nearer `[voices]` hides every voice of a farther one.

So a project commits its voices beside its storyboards, and each machine says in `~/.config/kinesmith.toml` how it
reaches the provider.

- **No file has `[provider]`:** the provider is `venice` with its defaults.
- **No file has `[voices]`:** no voice is named, so a storyboard with narration fails with an error that lists the
  settings files looked in.

## `[provider]`

How to reach the speech provider.

{{#include ../../../schema/settings.md:provider}}

kinesmith speaks through the `curl` on your `PATH`, posting each narration to `<url>/audio/speech`. It calls the
provider only from `kinesmith render`, and only for a narration whose clip isn't in the
[clip store](outputs.md#the-clip-store).

### Sending the key yourself: `key_env`

`key_env` names an environment variable, and kinesmith sends its value as the bearer key. The key itself is never
written in a settings file. curl reads it on its standard input, so it doesn't show in the process list.

When the variable isn't set, `render` stops before speaking:

```console
$ kinesmith render ua-1-report/ua-1.storyboard.toml
ua-1-report/ua-1.storyboard.toml: the speech provider's key is not set: $VENICE_API_KEY is not in the environment
```

### Reaching Venice through a Unix socket: `socket`

A local proxy can hold the key, so kinesmith never sees it. Set `socket` to the proxy's Unix socket and leave `key_env`
out: curl connects to the socket instead of the network, and the proxy adds the key. `url` is still sent through the
socket, so set it to the address the proxy serves Venice at, such as `http://local/venice/api/v1`.

When nothing listens on the socket, `render` stops before speaking:

```console
$ kinesmith render ua-1-report/ua-1.storyboard.toml
ua-1-report/ua-1.storyboard.toml: can't reach the speech provider through /run/no-such-proxy.sock; is the proxy running and unlocked?
```

## `[voices.<name>]`

One table per voice, named by what a storyboard's `voice` says. A [storyboard](storyboard.md) names one voice for all
of its narration.

{{#include ../../../schema/settings.md:voice}}

### Directing the delivery: `style`

A `style` tells the model how to deliver the narration, in plain words:

```toml
[voices.narrator]
model = "tts-qwen3-1-7b"
voice = "Serena"
style = "Bright, sunny and welcoming, with a subtle smile and crisp pacing."
```

kinesmith sends it to Venice as the request's style `prompt`, whatever the model. Today only Venice's Qwen 3 models,
`tts-qwen3-0-6b` and `tts-qwen3-1-7b`, honour it; the others, such as `tts-kokoro`, ignore it. Venice refuses a style
longer than 500 characters, and `render` reports that as it reports any refusal.

The provider's kind, the model, the voice and the style, when there is one, are part of each clip's key in the clip
store, so changing any of them speaks every line again. How the provider is reached is not, so moving to a proxy keeps
every clip. A voice with no style keeps the clips it had before styles existed.

## Examples

**A project's `kinesmith.toml`,** beside its storyboards: the one at the root of the kinesmith repository, which the
examples use.

```toml
{{#include ../../../kinesmith.toml}}
```

**A machine's `~/.config/kinesmith.toml`** that reaches Venice through a local proxy's Unix socket:

```toml
[provider]
kind = "venice"
url = "http://local/venice/api/v1"
socket = "/run/iron-vault/proxy.sock"
```

**Or one that sends the key from the environment** to Venice's own address, the default `url`:

```toml
[provider]
key_env = "VENICE_API_KEY"
```
