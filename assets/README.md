# Assets

`rui-mark.svg`: the RUI mark, an R of 43 rounded cells on a 9 by 9 grid.
It draws in `currentColor`; the edge cells use `fill-opacity` for the
anti-aliased steps, so it works on any background. `rui-mark-light.svg`
(ink `#1f2124`, for light backgrounds) and `rui-mark-dark.svg` (ink `#e9eaed`,
for dark backgrounds) are the same mark with a fixed ink, for places where
`currentColor` cannot reach (an `img` tag, a README). `favicon.svg` switches
between the two inks with the system color scheme.

The mark follows CUI's: a letter built from rounded cells on the same grid, so
the two sit together. It is the only image in this repository that is not
drawn by the library.

`screenshots/` holds frames drawn by RUI. The example binaries write them and
nobody edits them by hand, so a visual change in the library shows up as a
changed PNG:

| File | Written by |
|---|---|
| `rui-snapshot.png` | `cargo run -p rui-examples --bin snapshot` |
| `rui-layout.png` | `cargo run -p rui-examples --bin layout` |
| `rui-canvas.png` | `cargo run -p rui-examples --bin canvas` |
| `rui-more.png` | `cargo run -p rui-examples --bin more` |
| `rui-charts.png` | `cargo run -p rui-examples --bin charts` |
| `rui-content.png` | `cargo run -p rui-examples --bin content` |
| `rui-chrome.png` | `cargo run -p rui-examples --bin chrome` |
| `rui-viz.png` | `cargo run -p rui-examples --bin viz` |

Run them from the repository root: the paths are relative to it.
