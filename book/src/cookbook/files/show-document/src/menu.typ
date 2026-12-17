// The lighthouse café's menu. Compile with `--input version=1` for the first version, `--input version=2` for the revision.
#let revised = sys.inputs.at("version", default: "2") == "2"
#set page(paper: "a5", margin: 1.5cm, fill: rgb("#fbf8f2"))
#set text(font: "DejaVu Sans", size: 12pt)
#align(center)[#text(size: 20pt, weight: "bold")[The Lighthouse Café]]
#v(0.3cm)
#align(center)[Lunch, 12:00 to 15:00]
#v(0.8cm)
#table(columns: (1fr, auto), stroke: none, inset: 7pt,
  [Fish soup], [€8.50],
  [Grilled sardines], if revised [€12.00] else [€11.00],
  [Bean stew], [€10.00],
  ..if revised { ([Octopus salad], [€13.50]) } else { () },
  [Custard tart], [€2.50],
)
