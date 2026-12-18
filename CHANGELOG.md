# Changelog

## v1.1.1 (2026-12-18)

### Chronicle

- An eleventh event kind, `reaction`: an actor's `emoji` on the message, file or poll named in `reacts_to`, in that
  event's conversation. `kinesmith check` refuses a `reacts_to` that names no earlier message, file or poll, and a
  `redaction` may name a reaction to take it away.

### SDK

- `Reaction::new(actor, reacts_to, emoji)`, with `.id(..)` and `.source(key)`, and `Reaction::of_source(actor, key,
  emoji)` to name the target by source key. `Redaction::of_source` removes a keyed reaction.
- `.unknown_source_key_policy(UnknownSourceKeyPolicy::Drop)` on the streamer or builder leaves out an edit, redaction,
  reaction or poll answer that names an unknown source key, and writes a message whose `reply_to_source` is unknown
  without `reply_to`; each is logged with action `dropped`. `Fault` stays the default.
- `ChronicleBuilder::unknown_source_keys` lists each source key unknown to the events held so far, in the order
  `finish` writes in, including a reaction's `reacts_to_source`.

### Player

- A `chat` scene draws reactions as chips under the message, file or poll they name, one for each emoji with a count
  when several actors chose it. A redaction takes a reaction away. A `mail` scene draws none.

### Documentation and site

- The chronicle reference's example has Naomi swap 👀 for ✅ on Rita's message, with a picture of the chat scene.
- The SDK reference and glossary cover the unknown-source-key policy, the `dropped` fault log action and
  `unknown_source_keys`.

## v1.1.0 (2026-12-18)

### SDK

- `ChronicleBuilder` takes events in any order, including late actors and conversations, and writes them sorted by
  time at finish, stably and with the streamer's faults.
- Source keys: give a message, file or poll a key with `.source(key)`, and name earlier events by key with
  `Edit::of_source`, `Redaction::of_source`, `Message::reply_to_source` and `PollAnswer::of_source`. `Poll::new_keyed`
  gives options keys. Keys are never written to the chronicle.
- An unknown source key is its reference's only fault; the event's other faults are still found. A reused key, a
  keyed event without an id, and a keyed poll that repeats an option key are refused up front.
- `Assets` copies a recorder's files into `assets/` and returns the paths to write.
- `ChronicleStreamer::next_id` proposes numbered ids under the latest marker.
- `Display` and `Error` for `StreamError`.

### Speech

- A voice's optional style is sent to Venice as its prompt and hashed into the clip key.

### Documentation and site

- The SDK reference covers source keys and building a chronicle from logs with `ChronicleBuilder`.
- The settings page lists a voice's style and which Venice models honour it; the glossary adds builder, source key
  and style.
- The hello-chronicle example and its recipe share release notes through `Assets`, and the book ships the release
  notes the write-from-rust recipe names.
- The watermark pictures are redrawn at half opacity.

## v1.0.0 (2026-12-17)

The first release. Kinesmith turns a chronicle into a 16:9 video using a storyboard.

### Chronicle

- Parse the header and the ten event kinds, refusing duplicate keys, and report every fault by line.
- Check time order, unique ids, who and where, references to earlier lines, and that file and terminal paths exist
  under `assets/`.
- Check events one at a time with `ChronicleContext`.

### Storyboard

- Read `[[scene]]` tables into typed scenes: card, chat, mail, pages and still, with cut, fade and slide transitions.
- Check rules across the whole storyboard, files on disk, PDF page ranges, and chat and mail anchors against the
  chronicle.
- Refuse what v1.0 parses but does not draw yet: the vertical layout, zoom moves and callouts without `at`.
- Write the storyboard JSON for the player.

### Running order

- Pace events, cutting long waits down to the idle limit as skips, and leave room for composing.
- Lay out scenes end to end in video time, with transition windows, chapters and the thumbnail, and fault a scene
  whose transitions don't fit inside it.
- Write the running order JSON, the published language for the player.

### Player

- The house look, with Inter 4.1 fonts, and `draw(t)` over the stage.
- Chat scenes on a phone: Markdown bubbles, clock times, typing dots, composer text, polls, working blocks, file chips,
  skip chips and touches.
- Mail scenes in a browser, pages scenes with callouts, pan and before-and-after, still scenes and title cards.
- Fades to and from black, and slides that push the held scene off the stage.
- Preview controls with `?preview`, and the watermark drawn at half opacity from `/watermark.json`.

### Speech and assembly

- Speak narration through the provider, keep clips in a clip store, and time scenes by the clips' measured lengths.
- Write captions as `.srt` and `.vtt`.
- Mix a normalised narration track, encode the master (H.264 High, BT.709, AAC) and the 1080p web WebM (AV1, Opus) and
  MP4, and write the thumbnail, poster and chapters file. The web WebM is bitexact.
- Write the metadata notice into every output's comment tag.

### Frame stepper and CLI

- Step headless Chrome frame by frame, writing a print's frames or a span's as numbered 4K PNGs.
- `kinesmith check`, `kinesmith preview` (serving page pictures and the storyboard's files) and `kinesmith render`.
- `--watermark` and the default-on `watermark` feature.

### SDK

- Build draft headers and events fluently, and stream a chronicle line by line under the Keep, Replace and Abort fault
  policies, with a fault log.
- The `hello_chronicle` example.

### Documentation and site

- The schema, glossary, context map, and an mdBook manual with chronicle, storyboard, CLI, settings, outputs, SDK and
  watermark references, and a cookbook of recipes.
- The brand, the landing page with a showreel and gallery, and GitHub Pages deployment of the site, manual and SDK API
  docs.
- Licensed under MPL-2.0.
