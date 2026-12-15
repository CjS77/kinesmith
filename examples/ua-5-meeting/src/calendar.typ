// The screenshot the recorder saved of Rita's calendar after the move: Friday 18 December 2026.
#set page(width: 960pt, height: 600pt, margin: 0pt, fill: white)
#set text(font: "Libertinus Serif", size: 13pt)

#let blue = rgb("#1a73e8")
#let rule = luma(220)
#let hour-h = 56pt
#let first-hour = 8
#let gutter = 70pt
#let days = ("Mon 14", "Tue 15", "Wed 16", "Thu 17", "Fri 18")
#let col-w = (960pt - gutter - 24pt) / days.len()
#let top = 110pt

#let at-hour(h) = top + (h - first-hour) * hour-h

#place(dx: 24pt, dy: 24pt, text(size: 22pt)[December 2026])
#place(dx: 24pt, dy: 56pt, text(size: 12pt, fill: luma(110))[Rita · Week 51])

#for (i, d) in days.enumerate() {
  place(dx: gutter + i * col-w, dy: 82pt, box(width: col-w, align(center, text(fill: if i == 4 { blue } else { luma(80) }, d))))
  place(dx: gutter + i * col-w, dy: top, line(length: 9 * hour-h, angle: 90deg, stroke: rule))
}
#for h in range(first-hour, first-hour + 9) {
  place(dx: 24pt, dy: at-hour(h) - 7pt, text(size: 11pt, fill: luma(130))[#h:00])
  place(dx: gutter, dy: at-hour(h), line(length: 5 * col-w, stroke: rule))
}

#let event(day, start, end, title, fill) = place(dx: gutter + day * col-w + 4pt, dy: at-hour(start) + 2pt,
  rect(width: col-w - 8pt, height: (end - start) * hour-h - 4pt, fill: fill, radius: 4pt, inset: 6pt,
    text(fill: white, size: 12pt, weight: "bold", title)))

#event(0, 9.5, 10, [Stand-up], rgb("#7986cb"))
#event(2, 14, 15, [Supplier call], rgb("#33b679"))
#event(3, 9.5, 10, [Stand-up], rgb("#7986cb"))
#event(4, 11, 11.5, [Project review · 11:00–11:30], blue)
