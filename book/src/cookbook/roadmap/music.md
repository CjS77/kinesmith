# Music cues and ducking

A music cue will lay a sound file under the print, from its start or a chapter to its end or another chapter, and
ffmpeg will duck it: make the music quieter while the narration speaks. Each cue carries a `direction`, a note in
words on how the track should sit in the mix; kinesmith doesn't read it.

It isn't built. kinesmith v1.0 reads `[[music]]` cues, and `kinesmith check` refuses each with
`music cue 1: not drawn yet in this version`. The music itself is made elsewhere; kinesmith will only mix it.

See [Storyboard: the top level](../../reference/storyboard.md#the-top-level).
