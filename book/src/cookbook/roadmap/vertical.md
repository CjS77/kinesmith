# A vertical print

A vertical print will be a 9:16 print of the same chronicle, for a phone held upright: its own storyboard, with
`layout = "9:16"`, drawn for that shape rather than cropped from a 16:9 print.

It isn't built. kinesmith v1.0 reads `layout = "9:16"`, and `check` refuses it:

```text
vertical.storyboard.toml: layout: "9:16": not drawn yet in this version
```

Until it is, make a second 16:9 print instead; see [A second print from the same chronicle](../second-print.md).
