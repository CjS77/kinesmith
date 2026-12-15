// Built twice: `typst compile report.typ` for the first version, and
// `typst compile --input photos=yes report.typ` for the second, with the pilot's photos.
#import "template.typ": standard, accent

#let photos = sys.inputs.at("photos", default: "no") == "yes"
#let photo(path, caption) = if photos {
  figure(image(path, width: 80%), caption: caption)
}

#show: standard.with(title: "The harbour café pilot", subtitle: "Six weeks of the trial, October to November 2026")

= Summary
The café on the harbour front opened as a six-week pilot on 5 October. It served 4,180 customers, 31% more than the
plan assumed, and covered its running costs from the fourth week. We recommend keeping it open through the winter
on shorter hours.

= What we tried
The pilot tested three ideas: a short menu built on the morning's catch, card-only payment, and seating that moves
outdoors when the weather allows. Staff were drawn from the main restaurant on a rota, so no one was hired for the trial.

#photo("photos/terrace.jpg", [The terrace in the third week.])

= What we learned
Mornings were busier than expected and evenings quieter. The short menu cut waste by about a fifth, and card-only
payment caused no complaints after the first weekend.

#pagebreak()

= Costs
Fitting out the space cost €18,400, under the budget of €20,000. Weekly running costs settled at €2,900 once the rota
was fixed. From the fourth week, takings exceeded running costs every week.

#photo("photos/counter.jpg", [The counter, with the day's menu.])

= Recommendation
Keep the café open from December to March, Thursday to Sunday, 8:00 to 16:00. Review the numbers again at the end of
March before deciding on the summer.
