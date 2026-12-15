# kinesmith: mission

|            |                                                         |
|------------|---------------------------------------------------------|
| **Status** | Draft 0.1, 2026-12-15, drawn from `kinesmith-spec.md`    |

## Mission

**kinesmith turns an account of what happened into finished, professional-looking, reproducible video, from plain
text, without a timeline editor.**

A **chronicle** records the facts once. 

Each **storyboard** says how to tell them. 

From one chronicle, many cuts: a 75-second marketing video, a 4-minute training video, a vertical
clip, all rebuilt with one command whenever the facts or the telling change.

## Why

Videos of real sessions (a user acceptance test, an agent at work, a terminal session) are
slow to make by hand and go stale as soon as the thing they show changes. Re-cutting them
in an editor means doing the work again. kinesmith makes the video a build artefact: re-run
the recorder, re-run `kinesmith render`, and every cut is up to date.

## Who it is for

- **People who make the videos,** writing and tidying chronicles and storyboards in an editor.
- **Programs that record what happened,** such as test harnesses, chat loggers and terminal
  recorders, writing chronicles directly.

## What we hold to

These come from the spec's principles; a change that breaks one is off-mission.

1. **Facts and telling stay separate.** The chronicle says what happened; storyboards say how
   to show it. Regenerating a chronicle never breaks its storyboards.
2. **Plain text for people and programs.** Inputs diff, grep and edit like code.
3. **Same inputs, same video.** A video is a pure function of its chronicle, storyboard and
   assets: no timers, no wall clock, no machine-dependent fonts.
4. **A thin layer over mature tools.** Headless Chrome draws, ffmpeg assembles, asciinema
   plays terminals. kinesmith joins them; it does not replace them.
5. **Build for the next real video.** A new scene or event kind arrives when a video needs
   it, not before.

## What success looks like

- A real video, published, made only from a chronicle and a storyboard.
- A second cut of the same chronicle that took minutes, not a second editing session.
- A re-recorded chronicle that renders through its existing storyboards unchanged.
- Two renders of the same inputs that are the same video, frame for frame.

## What kinesmith is not

- **Not a video editor.** There is no timeline to drag; the storyboard is the script.
- **Not a recorder.** Recording belongs to other programs; kinesmith reads what they write.
- **Not a media generator.** Speech comes from a configured provider and music is made
  elsewhere; kinesmith places and mixes them.
- **Not tied to any one source.** kinesmith knows nothing of Naomi or any other system that
  feeds it.
- **Not a publisher.** It writes the files; people upload them.

See `kinesmith-spec.md` for formats, the pipeline and outputs, and for what is left out of v1.
