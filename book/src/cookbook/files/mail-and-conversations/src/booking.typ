// The screenshot the recorder saved of the café's booking page: `typst compile --format png --ppi 72 booking.typ booking.png`.
#set page(width: 960pt, height: 600pt, margin: 0pt, fill: white)
#set text(font: "DejaVu Sans", size: 16pt)

#let blue = rgb("#1a5f7a")

#place(rect(width: 100%, height: 72pt, fill: blue))
#place(dx: 32pt, dy: 24pt, text(fill: white, size: 22pt, weight: "bold")[Lighthouse Café])
#place(dx: 760pt, dy: 28pt, text(fill: white)[Bookings])

#place(dx: 32pt, dy: 120pt, text(size: 26pt)[Your booking is confirmed])
#place(dx: 32pt, dy: 180pt, table(columns: (160pt, 400pt), stroke: none, inset: 10pt,
  text(fill: luma(110))[Name], [Bo],
  text(fill: luma(110))[Date], [Saturday 19 December 2026],
  text(fill: luma(110))[Time], [12:30],
  text(fill: luma(110))[Guests], [4],
  text(fill: luma(110))[Table], [Terrace],
))
#place(dx: 32pt, dy: 470pt, rect(fill: luma(240), radius: 6pt, inset: 14pt, width: 896pt,
  text(size: 14pt, fill: luma(80))[We hold the table for 15 minutes. To change it, reply to our mail.]))
