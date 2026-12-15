// The "standard template" Naomi is asked to use.
#let accent = rgb("#1f5f8b")

#let standard(title: "", subtitle: "", body) = {
  set page(paper: "a4", margin: (x: 2.2cm, top: 3cm, bottom: 2.2cm),
    header: context {
      block(width: 100%, fill: accent, inset: (x: 8pt, y: 6pt),
        text(fill: white, weight: "bold", size: 9pt)[Harbour & Co. #h(1fr) Internal report])
    },
    footer: context align(right, text(size: 8pt, fill: luma(110), counter(page).display("1 / 1", both: true))))
  set text(font: "Libertinus Serif", size: 11pt)
  set par(justify: true)
  show heading: set text(fill: accent)
  text(size: 22pt, weight: "bold", fill: accent, title)
  linebreak()
  text(size: 12pt, fill: luma(90), subtitle)
  v(1em)
  body
}
