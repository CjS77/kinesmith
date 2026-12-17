# Fades and slides

Fade a print in from black and out to black, and slide from one scene to the next, without making the print any
longer.

*Every command on this page was run on kinesmith 0.1.0, built from commit `8f5041a`.*

## What you'll have at the end

The long print from [A second print](second-print.md), with transitions: the title card fades in and out, the second and
third steps slide in, and the end card fades in and out. It is 798 frames long, 26.6 seconds, exactly as long as it was
without them.

## What you need

- kinesmith and its player, built as in [Installation](../installation.md), with Chrome for `render`.
- [A second print from the same chronicle](second-print.md) done, for its chronicle, `printer.chronicle.jsonl`.

## Steps

### 1. Write the storyboard

Beside `printer.chronicle.jsonl`, save this as `slides.storyboard.toml`:

```toml
{{#include files/transitions/slides.storyboard.toml}}
```

- **`transition_in`** says how a scene arrives, and **`transition_out`** how it leaves. A scene without one starts or
  ends with a `cut`: the next frame is simply the next scene.
- **`fade`** brings the scene up from black over its first `duration_s`, or takes it down to black over its last.
  Where the title card meets the first chat, the card fades to black, and the chat starts with a cut.
- **`slide`** pushes: the scenes move in `direction`. With `"left"`, the new scene comes in from the right edge and
  the old one's last frame leaves by the left, edge to edge. With `"up"`, the new one comes in from the bottom.

### 2. Check it, and render its frames

```sh
kinesmith check slides.storyboard.toml
kinesmith render slides.storyboard.toml --from 0 --to 60
```

```text
slides.storyboard.toml: ok
narration: 0 spoken, 0 from the clip store
frame 798 of 798
outputs: skipped for a range render
slides.render
```

### 3. See where they sit

A transition sits inside its scene's length; it never overlaps the scene before it. The third scene starts at
11.7 seconds, and its slide takes its first 0.6 seconds, frames 351 to 368. During the slide, the second scene's last
frame is pushed out to the left. In `slides.render/frames/000360.png`, halfway through, the old phone is leaving by
the left edge and the new one coming in from the right.

So adding transitions moves nothing: the print is 798 frames, as the same scenes were without them in
[A second print](second-print.md), and its chapters would start at the same times. A fade out and the next scene's fade
in play one after the other, each in its own scene, so going from one scene to the next takes as long as
both fades together.

## What can go wrong

- **``scene 3 (chat): its transitions last 30.0 s, longer than the scene's 7.4 s``.** A scene's `transition_in` and
  `transition_out` together must fit inside it. A `chat` or `mail` scene's length is known only after pacing, so
  `check` passes it, and `preview` and `render` refuse it with 1. The same holds for a card: `check` passes a 1-second
  card with a 0.8-second fade in and a 0.5-second fade out, and `render` says:

  ```text
  tight.storyboard.toml: scene 1 (card): its transitions last 1.3 s, longer than the scene's 1.0 s
  ```

- **``scene 4 (chat): transition_in: not drawn yet in this version``.** That is a `zoom`, the one transition that
  plays two scenes on stage together. v1.0 doesn't draw it, and `check` exits with 1. Use a `slide` or a `fade`.
- **No cross-fade.** A `fade` goes to or from black. There is no transition that blends one scene into the next.

## Reference

- [Storyboard: transitions](../reference/storyboard.md#transitions): every kind, its fields, and where it sits.
- [Storyboard: not drawn in v1.0](../reference/storyboard.md#not-drawn-in-v10): `zoom`.
- Next: [rebuild every print with one command](rebuild-prints.md).
