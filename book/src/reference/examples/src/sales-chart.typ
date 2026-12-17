// The screenshot the recorder saved of the shop's dashboard: last week's sales by day.
// Rebuild from this folder: typst compile --ignore-system-fonts --format png --ppi 96 sales-chart.typ ../assets/sales-chart.png
#set page(width: 960pt, height: 540pt, margin: 0pt, fill: white)
#set text(font: "Libertinus Serif", size: 14pt)

#let days = (("Mon", 61), ("Tue", 54), ("Wed", 58), ("Thu", 63), ("Fri", 71), ("Sat", 59), ("Sun", 46))
#let base = 470pt
#let scale = 4.6pt
#let bar-w = 80pt
#let step = 120pt

#place(dx: 40pt, dy: 30pt, text(size: 26pt)[Sales by day])
#place(dx: 40pt, dy: 68pt, text(fill: luma(110))[Week 50 · 412 sales])
#place(dx: 40pt, dy: base, line(length: 880pt, stroke: luma(180)))
#for (i, (day, sales)) in days.enumerate() {
  let x = 60pt + i * step
  place(dx: x, dy: base - sales * scale, rect(width: bar-w, height: sales * scale, fill: rgb("#1a73e8"), radius: (top: 4pt)))
  place(dx: x, dy: base - sales * scale - 24pt, box(width: bar-w, align(center, str(sales))))
  place(dx: x, dy: base + 10pt, box(width: bar-w, align(center, text(fill: luma(90), day))))
}
