# Terminal scenes

A `terminal` scene will play an asciicast, a terminal session recorded by asciinema, inside the frame, through
asciinema-player: a program's run, shown as it happened, beside the chat that asked for it.

It isn't built. asciinema-player isn't shipped with kinesmith v1.0, so `kinesmith check` refuses a `terminal` scene,
with `kind: not drawn yet in this version`. A chronicle may still record a `terminal` event; only the scene that plays
it is refused.

See [Storyboard: `terminal`](../../reference/storyboard.md#terminal).
