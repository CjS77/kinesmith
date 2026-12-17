# kinesmith: context map

|            |                                                                                                      |
|------------|------------------------------------------------------------------------------------------------------|
| **Status** | Draft 0.1, 2026-12-15. Drawn from the spec, the mission, the two schemas, the glossary and the epics |

This file lists kinesmith's bounded contexts, where each one lives in the repo, and how the contexts that talk to each other are
related. Terms are the glossary's (`design/glossary.md`), which groups its entries by the context that owns them. This file says how
the contexts fit together, not how any one of them works inside.

**Patterns** are Evans's, from *Domain-Driven Design*:

- **Published language (PL):** a documented, versioned format that one side writes and the other reads.
- **Conformist (CF):** the downstream context uses the upstream context's model as it is, with no translation.
- **Customer/supplier (C/S):** the downstream context (the customer) states what it needs, and the upstream context (the supplier)
  delivers it.
- **Anti-corruption layer (ACL):** a translation layer that keeps an outside system's model out of ours.
- **Shared kernel:** a part of the model that two contexts share and change only together.

**Upstream and downstream.** Upstream is the side whose model the other side depends on. Arrows point downstream.

---

## 1. The contexts

### Chronicle

- **Job:** loads a chronicle into a model that is valid by construction, or reports every fault in it with its line number.
- **Owns:** the glossary's Chronicle section: chronicle, header, event, event kind (all ten), id, anchor, marker, actor, conversation,
  asset, reference, chronicle time and duration.
- **Lives in:** `crates/chronicle`, package `kinesmith-chronicle`.

### Storyboard

- **Job:** loads a storyboard and checks it, by itself, against its chronicle and against the files it names, reporting every fault
  with its scene and field.
- **Owns:** the glossary's Storyboard section: storyboard, print, layout, voice, pace, idle limit, scene, scene kind (all six),
  narration, narration offset, chapter, transition (all four kinds), length, hold, viewer, device, trim, tap, callout, music cue
  and storyboard JSON.
- **Lives in:** `crates/storyboard`, package `kinesmith-storyboard`.

### Running order

- **Job:** works out the timing of one print from a checked chronicle and storyboard and each clip's length, as pure logic with no I/O.
- **Owns:** the glossary's Running order section: running order, video time, scene length, pacing, skip and composing window.
- **Lives in:** `crates/running-order`, package `kinesmith-running-order`.

### Page pictures

- **Job:** turns a PDF's pages into PNG files, page pictures, before the player runs, so the player draws only pictures, never PDFs.
- **Owns:** the glossary's Page pictures section: page picture.
- **Lives in:** `crates/page-pictures`, package `kinesmith-page-pictures`.
- **Sharpness:** a page picture's longer side is 4320 px, so a page shown at up to twice the stage's height is
  still sharp in a 2x frame.
- **Where the pictures go,** proposed for review: a fresh temporary folder each time preview starts, with no cache. The examples'
  two-page PDFs take well under a second.

### Player

- **Job:** draws the frame for any video time from the chronicle, the storyboard JSON, the running order and the assets, with no timers,
  and no wall clock in how a frame looks (play, in the preview controls, uses it only to choose `t`). It renders a text's Markdown
  itself, with marked (MIT), shipped beside the player; raw HTML in a text is escaped and drawn as text.
- **Owns:** the glossary's Player section: player, preview, chat state, composer, composing, file chip, house look, poll panel,
  scene drawer, scene on stage, skip chip, streamed edit and touch.
- **Lives in:** `player/`, the TypeScript player. It is not a Rust crate.

### Frame stepper

- **Job:** turns the player into frames: one 2x screenshot for each frame of the print, 30 to a second.
- **Owns:** the glossary's Frame stepper section: frame and frame stepper.
- **Lives in:** `crates/frame-stepper`, package `kinesmith-frame-stepper`.

### Speech

- **Job:** turns each scene's narration into a clip in the storyboard's voice through the speech provider, and makes the captions.
- **Owns:** the glossary's Speech section: clip, caption, speech provider and project settings.
- **Lives in:** `crates/speech`, package `kinesmith-speech`.

### Assembly

- **Job:** joins the frames and clips with ffmpeg into the print's outputs.
- **Owns:** the glossary's Assembly section: render, output, master, web, vertical, poster, thumbnail, captions file and chapters file.
- **Lives in:** `crates/assembly`, package `kinesmith-assembly`.

### The `kinesmith` CLI: the application layer

- **Job:** wires the contexts together behind `kinesmith check`, `kinesmith preview`, `kinesmith render` and `kinesmith verify <file>`,
  and holds no domain logic. `preview` and `render` resolve the edition before serving or encoding.
- **Owns:** no glossary terms. Each command is listed in the glossary with the context whose work it starts.
- **Lives in:** `crates/kinesmith`, package `kinesmith`, which builds the `kinesmith` binary.

### Licensing

- **Job:** decides whether a print carries the watermark, which a valid license switches off, supplies the edition's metadata tags,
  and reads a video's license or watermark back with `kinesmith verify`. With `--watermark`, the watermark is printed whatever the
  license state; without a valid license it is printed with or without the flag.
- **Owns:** the glossary's Licensing section: community edition, community notice, edition, license, licensing JSON, license terms,
  verify and watermark.
- **Lives in:** `crates/licensing`, package `kinesmith-licensing`.
- **Third-party code kinesmith ships,** for EP-14's notices: marked (MIT), shipped beside the player.

### SDK

- **Job:** lets a recorder written in Rust stream a chronicle, checking each event as it is written. It writes what the recorder
  hands it; it does not record.
- **Owns:** the glossary's SDK section: SDK, streamer, fault policy, placeholder and fault log.
- **Lives in:** `crates/sdk`, package `kinesmith-sdk`.

---

## 2. Where they live

The workspace ticket creates these, and nothing else. Each Rust context is a library crate; the CLI is the one binary crate.

| Context           | Directory              | Package                   | Kind                         |
|-------------------|------------------------|---------------------------|------------------------------|
| Chronicle         | `crates/chronicle`     | `kinesmith-chronicle`     | Rust library                 |
| Storyboard        | `crates/storyboard`    | `kinesmith-storyboard`    | Rust library                 |
| Running order     | `crates/running-order` | `kinesmith-running-order` | Rust library                 |
| Page pictures     | `crates/page-pictures` | `kinesmith-page-pictures` | Rust library                 |
| Frame stepper     | `crates/frame-stepper` | `kinesmith-frame-stepper` | Rust library                 |
| Speech            | `crates/speech`        | `kinesmith-speech`        | Rust library                 |
| Assembly          | `crates/assembly`      | `kinesmith-assembly`      | Rust library                 |
| Licensing         | `crates/licensing`     | `kinesmith-licensing`     | Rust library                 |
| SDK               | `crates/sdk`           | `kinesmith-sdk`           | Rust library                 |
| Application layer | `crates/kinesmith`     | `kinesmith`               | Rust binary, `kinesmith`     |
| Player            | `player/`              | `kinesmith-player` (npm)  | TypeScript, already in place |

**Crate dependencies follow the arrows.** A crate may depend only on crates upstream of it:

| Crate                     | May depend on                                                            |
|---------------------------|--------------------------------------------------------------------------|
| `kinesmith-chronicle`     | none                                                                     |
| `kinesmith-licensing`     | none                                                                     |
| `kinesmith-storyboard`    | `kinesmith-chronicle`                                                    |
| `kinesmith-running-order` | `kinesmith-chronicle`, `kinesmith-storyboard`                            |
| `kinesmith-page-pictures` | `kinesmith-storyboard`                                                   |
| `kinesmith-speech`        | `kinesmith-storyboard`, `kinesmith-running-order`                        |
| `kinesmith-frame-stepper` | `kinesmith-running-order`                                                |
| `kinesmith-assembly`      | `kinesmith-running-order`, `kinesmith-speech`, `kinesmith-frame-stepper`, `kinesmith-licensing` |
| `kinesmith-sdk`           | `kinesmith-chronicle`                                                    |
| `kinesmith`               | every crate above but `kinesmith-sdk`                                    |

Speech is downstream of the running order: it needs each scene's start for its captions. The running order also needs each clip's
length, but takes it as the storyboard's `Length`, handed in by the CLI, so it never depends on the speech crate and the crate graph
has no cycle.

---

## 3. The relationships

Upstream on the left, downstream on the right.

| Upstream                      | Downstream    | Pattern | What passes between them                                      |
|-------------------------------|---------------|---------|---------------------------------------------------------------|
| Recorders (outside kinesmith) | Chronicle     | PL      | The chronicle format, `schema/chronicle.md`                   |
| Chronicle                     | SDK           | CF      | The chronicle's checks, `ChronicleContext` and `ChronicleFault` |
| Chronicle                     | Storyboard    | CF      | The chronicle model: ids, actors, conversations, events       |
| Chronicle                     | Running order | CF      | Events and their chronicle times                              |
| Storyboard                    | Running order | CF      | Scenes, pace, transitions, chapters and `thumbnail_s`         |
| Storyboard                    | Speech        | CF      | Each scene's narration, and the voice                         |
| Running order                 | Speech        | CF      | Each scene's start in video time, for its captions            |
| Chronicle                     | Player        | PL      | The chronicle format, and the assets it names                 |
| Storyboard                    | Player        | PL      | The storyboard JSON: each scene's drawable content            |
| Running order                 | Player        | PL      | The running order's JSON form                                 |
| Storyboard                    | Page pictures | CF      | Which PDFs, and which of their pages                          |
| Page pictures                 | Player        | C/S     | Page pictures, as files the page fetches                      |
| Running order                 | Frame stepper | CF      | The print's length, so the video time of every frame          |
| Player                        | Frame stepper | C/S     | A page that sets the video time and says when it has drawn    |
| Running order                 | Assembly      | CF      | Where each clip sits, and the chapters' and thumbnail's times |
| Speech                        | Assembly      | C/S     | Clips and captions                                            |
| Frame stepper                 | Assembly      | C/S     | Frames                                                        |
| Chrome DevTools Protocol      | Frame stepper | ACL     | Commands to set the video time and take a screenshot          |
| Speech provider               | Speech        | ACL     | Speech for a text in a voice                                  |
| ffmpeg                        | Assembly      | ACL     | Command lines out, encoded files and failures back            |
| pdftoppm                      | Page pictures | ACL     | Command lines out, PNG files and failures back                |
| Licensing                     | Player        | PL      | The licensing JSON (`/licensing.json`), carrying the watermark text when unlicensed |
| Licensing                     | Assembly      | CF      | The edition's video metadata tags: the community notice, or the commercial notice with the signed license and render date |
| ffmpeg / ffprobe              | Licensing     | ACL     | Reading a video file's format tags, and sampling corner frames for `kinesmith verify` |

**Why each one is so:**

- **Recorders to chronicle: published language.** Recorders are other programs that kinesmith knows nothing of (mission: "not tied to
  any one source"). A documented format with a version (`kinesmith = 1`) lets any of them write a chronicle without kinesmith knowing it.
  The SDK stands on the recorders' side of this format: a recorder built with it still writes the published language, and kinesmith
  reads the file without knowing how it was written.
- **Chronicle to SDK: conformist.** The SDK checks each event with the chronicle's own checks, and uses `ChronicleContext` and
  `ChronicleFault` as they are, so an event the streamer accepts is one `kinesmith check` accepts.
- **Chronicle to storyboard: conformist** (decided). The storyboard uses the chronicle's model as it is, because that model is fixed by
  the chronicle's published language, which serves recorders first. The chronicle never changes shape to suit a storyboard: facts and
  telling stay separate (mission, principle 1).
- **Chronicle and storyboard to running order: conformist.** The running order reads both models as they are, for the same reason: each
  is fixed by its own file format.
- **Storyboard to speech: conformist.** Speech takes the narration and the voice as the storyboard states them.
- **Running order to speech: conformist.** Captions are in step with their clips, so speech places them at the scene times the running
  order gives. A scene lasts at least its narration offset plus its clip's length, so speech also measures each clip, and the CLI hands
  that length to the running order as the storyboard's `Length`. Until speech can, EP-4 uses a stand-in estimate.
- **Chronicle to player: published language.** The player reads the chronicle and its assets in the published format, so the same facts
  don't need a second format.
- **Storyboard to player: published language** (decided). The storyboard crate writes the checked storyboard's drawable content, such
  as a card's text, a chat scene's viewer and device and a pages scene's callouts, as a small versioned JSON document. The player
  reads the chronicle, the storyboard JSON and the running order JSON, so the running order stays pure timing.
- **Running order to player: published language.** The running order's JSON is the contract between the Rust side and the player. It
  crosses a language boundary and is read by both preview and render, so it is documented and versioned.
- **Storyboard to page pictures: conformist.** Page pictures takes the PDFs and pages that the storyboard's `pages` scenes pick, as the
  storyboard states them.
- **Page pictures to player: customer/supplier.** The player is the customer: it draws only pictures, never PDFs, so it needs each
  page it shows as a PNG file it can fetch.
- **Running order to frame stepper: conformist.** The frame stepper captures every frame of the print's length, and takes that length
  as the running order gives it.
- **Player to frame stepper: customer/supplier.** The frame stepper is the customer: it needs a page that draws the frame for a video
  time it sets, and says when that frame is ready to capture. The player provides this (EP-5) for the frame stepper (EP-11).
- **Running order to assembly: conformist.** Assembly places clips, chapters and the thumbnail at the times the running order gives.
- **Speech and frame stepper to assembly: customer/supplier.** Assembly is the customer of both: the outputs it must write (spec §6)
  decide what frames and clips it needs.
- **The anti-corruption layers.** Each outside system is behind a translation layer in the context that uses it, so the rest of
  kinesmith speaks in frames, clips and outputs, never in that system's terms:
  - the **Chrome DevTools Protocol**, in the frame stepper: the rest of the code speaks in frames and video times, not protocol
    messages;
  - the **speech provider**, in speech: the rest of kinesmith asks for a narration in a voice and gets a clip;
  - **ffmpeg**, in assembly: kinesmith builds the command lines and reads ffmpeg's failures back as its own;
  - **pdftoppm** (poppler, GPL), in page pictures: kinesmith runs the installed program, as it runs ffmpeg, and never links it.
    The rest of kinesmith asks for a PDF's pages and gets page pictures.
- **Licensing to player: published language.** The player draws the watermark, so the licensing JSON (`schema/license.md` §2)
  crosses the language boundary like the other JSON the player reads: documented and versioned.
- **Licensing to assembly: conformist.** Assembly writes the edition's metadata tags into each output as licensing gives them.
- **ffmpeg / ffprobe to licensing: anti-corruption layer.** `kinesmith verify` reads a video's format tags and samples its corner
  frames for the watermark through the installed programs; the rest of licensing speaks in licenses and watermarks.
- **The CLI.** The CLI isn't related to the contexts in Evans's sense; it calls each context, and passes each one's results to the next.
  `kinesmith preview` runs page pictures before it serves the player, and `kinesmith render` will too. Both resolve the edition
  first, from the license found (`schema/settings.md`, `--license`) and `--watermark`. `kinesmith render` runs in
  this order: speech makes the clips, the running order takes their lengths, the frame stepper captures
  the frames and speech makes the captions, then assembly joins them.

### 3.1 Faults: each context keeps its own

**Decided: there is no shared kernel for faults.** A fault is a problem found while checking, plus where it was found. Each context
that checks has its own fault type: `ChronicleFault` in the chronicle, `StoryboardFault` in the storyboard and `RunningOrderFault`
in the running order. They share a word and
nothing else: a chronicle fault is placed by a line number, and a storyboard fault by a scene and a field. A shared kernel would tie
both contexts to one type for no gain. The CLI reports both kinds.

kinesmith has no shared kernel anywhere. Where a downstream context uses an upstream context's value types, such as `ChronicleTime`,
`VideoTime` and `Length`, it uses them as a conformist, and only the owning context changes them.

**Recommendation, not decided: keep "fault", don't use "error".** Two reasons:

- **They are different things.** A check finds every fault in one run and reports them all (EP-2, EP-3): a fault is a finding, kept
  in a list. A Rust `Error` is an operation failing, usually stopping at the first. kinesmith will have errors in that sense too, such
  as Chrome not being found (EP-11) or ffmpeg lacking an encoder (EP-13). If both were "error", a problem in the user's chronicle and a
  problem running kinesmith would share one word.
- **One name per concept.** The glossary gives each concept one name. "Fault" is free to mean the finding alone, and "error" keeps its
  usual Rust meaning.

The cost is that "fault" is less familiar than "error" to someone reading `kinesmith check`'s output.

---

## 4. Diagram

Arrows point downstream. The CLI calls every context and is left out.

```mermaid
flowchart LR
    rec(["Recorders (outside)"])
    cdp(["Chrome DevTools Protocol (outside)"])
    prov(["Speech provider (outside)"])
    ffm(["ffmpeg / ffprobe (outside)"])
    ppm(["pdftoppm (outside)"])

    chr[Chronicle]
    stb[Storyboard]
    ro[Running order]
    spe[Speech]
    pp[Page pictures]
    ply[Player]
    fs[Frame stepper]
    asm[Assembly]
    lic[Licensing]
    sdk[SDK]

    rec -->|PL: chronicle format| chr
    chr -->|CF| stb
    chr -->|CF| ro
    stb -->|CF| ro
    stb -->|CF| spe
    ro -->|CF: scene times| spe
    chr -->|PL: chronicle format| ply
    stb -->|PL: storyboard JSON| ply
    ro -->|PL: running order JSON| ply
    stb -->|CF: PDFs, pages| pp
    pp -->|C/S: page pictures| ply
    ro -->|CF| fs
    ply -->|C/S: set video time, ready| fs
    ro -->|CF| asm
    spe -->|C/S: clips, captions| asm
    fs -->|C/S: frames| asm
    cdp -->|ACL| fs
    prov -->|ACL| spe
    ffm -->|ACL| asm
    ppm -->|ACL| pp
    lic -->|PL: licensing JSON| ply
    lic -->|CF: metadata tags| asm
    ffm -->|ACL: tags, corner frames| lic
    chr -->|CF: checks| sdk
```

---

## 5. Not yet placed

These need deciding in the epics named; each changes a relation above. How the player gets the storyboard's scene content is
decided: from the storyboard JSON (§3).

- **How assembly gets the storyboard's music cues and layout.** Assembly may not depend on the storyboard crate, yet `[[music]]`
  and `layout`, which decides whether the vertical output is written, live there. EP-13 must decide how they reach it.
