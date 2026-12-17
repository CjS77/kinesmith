# Changelog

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
