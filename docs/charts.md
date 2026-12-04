# Charts

Charts in Ryuko take your data and a `ChartOpts`. There is no chart object to
keep: every frame draws from the slice you pass.

## A line chart

```rust
use ryuko::{ChartOpts, Series, Ui};

fn traffic(ui: &mut Ui, this_week: &[f32], last_week: &[f32]) {
    ui.line_chart(
        "traffic",
        &[
            Series::new(this_week).name("This week"),
            Series::new(last_week).name("Last week"),
        ],
        ChartOpts::new().height(180.0),
    );
}
```

`bar_chart` takes the same arguments, and `donut_chart` takes values plus labels.
`ChartOpts` switches the look without touching the data:

| Method | Effect |
| --- | --- |
| `area(true)` | fill under the line |
| `stacked(true)` | stack the series |
| `smooth(true)` | spline instead of straight segments |
| `no_grid(true)` / `no_legend(true)` | hide the chrome |
| `range(min, max)` | pin the value axis |
| `format("$%.2f")` | label format |
| `labels(&["Mon", ..])` | x labels |
| `annotations(&[..])` | markers on the plot |

## Small charts that sit in a cell

- `sparkline(values, width, height, color)` draws a line with no axes, for a
  metric or a table cell.
- `gauge(label, value, size)` is the one-number dial.
- `heatmap(id, cells, cols, rows, HeatmapOpts)` takes one flat `f32` slice.
- `funnel(id, stages, FunnelOpts)` returns the index the pointer is over, `-1`
  for none.
- `treemap` and `waffle` take `VizItem` slices: a label and a value each.
- `split_bar` shows shares of a whole in one bar; `dot_chart`, `time_histogram`
  and `uptime` cover reporting panels.

## Financial plots

`candlestick(id, &[Candle], CandlestickOpts)` draws OHLC bars. Overlays reuse
`Series`, so a moving average is another `Series` with a different colour.

## Axis units

`AxisUnits` says what the tick numbers mean: `Number`, or `Hours` for a time of
day where 12.25 is 12:15. Suffixes and prefixes belong in
`ChartOpts::format`.

## Colours

A chart with no colours uses the theme's series palette, so it stays readable in
light and dark. To colour a series, give it `Series::color(..)` with a resolved
colour; do not hardcode greys that break in the other theme.

Next: [Dev tools](devtools) for the panels a chart usually lives next to.
