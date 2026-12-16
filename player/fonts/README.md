# Fonts

The player draws with Inter, and only with the files in this folder, so every machine renders the same frames.

| File | What it is |
|------|------------|
| `InterVariable.woff2` | Inter, roman, variable weight 100 to 900 |
| `InterVariable-Italic.woff2` | Inter, italic, variable weight 100 to 900 |
| `OFL.txt` | The SIL Open Font License 1.1 the fonts are released under (`LICENSE.txt` in the release) |

- **Version:** Inter 4.1
- **Source:** <https://github.com/rsms/inter/releases/download/v4.1/Inter-4.1.zip>, files from its `web/` folder
- **SHA-256 of the zip:** `9883fdd4a49d4fb66bd8177ba6625ef9a64aa45899767dde3d36aa425756b11e`

`src/look.css` loads them with `@font-face`.
