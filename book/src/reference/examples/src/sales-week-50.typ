// Last week's sales as Naomi might have laid them out: the figures of assets/sales.csv on one A5 page.
// Rebuild from this folder: typst compile --ignore-system-fonts sales-week-50.typ ../assets/sales-week-50.pdf
#set page(paper: "a5", margin: 36pt)
#set text(font: "Libertinus Serif", size: 11pt)

#let days = (
  ("Mon 7", 61, "1,830.50"), ("Tue 8", 54, "1,611.00"), ("Wed 9", 58, "1,702.25"), ("Thu 10", 63, "1,899.75"),
  ("Fri 11", 71, "2,140.00"), ("Sat 12", 59, "1,755.50"), ("Sun 13", 46, "1,380.00"),
)

#text(size: 20pt)[Sales, week 50]
#v(-6pt)
#text(fill: luma(110))[7 to 13 December 2026]
#v(12pt)

#table(
  columns: (1fr, auto, auto),
  align: (left, right, right),
  stroke: (x, y) => if y == 0 { (bottom: 0.8pt) } else { (bottom: 0.3pt + luma(200)) },
  table.header[*Day*][*Sales*][*Revenue (EUR)*],
  ..days.map(((day, sales, revenue)) => (day, str(sales), revenue)).flatten(),
  [*Week*], [*412*], [*12,319.00*],
)

#v(12pt)
Friday was the best day of the week; Sunday the quietest.
