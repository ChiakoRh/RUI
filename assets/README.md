# Assets

`ryuko-mark.svg`: the Ryuko mark, an R of 43 rounded cells on a 9 by 9 grid.
It draws in `currentColor`; the edge cells use `fill-opacity` for the
anti-aliased steps, so it works on any background. `ryuko-mark-light.svg`
(ink `#1f2124`, for light backgrounds) and `ryuko-mark-dark.svg` (ink `#e9eaed`,
for dark backgrounds) are the same mark with a fixed ink, for places where
`currentColor` cannot reach (an `img` tag, a README). `favicon.svg` switches
between the two inks with the system color scheme.

The mark follows CUI's: a letter built from rounded cells on the same grid, so
the two sit together. It is the only image in this repository that is not
drawn by the library.

`screenshots/` holds frames drawn by Ryuko. The example binaries write them and
nobody edits them by hand, so a visual change in the library shows up as a
changed PNG:

| File | Written by |
|---|---|
| `ryuko-snapshot.png` | `cargo run -p ryuko-examples --bin snapshot` |
| `ryuko-layout.png` | `cargo run -p ryuko-examples --bin layout` |
| `ryuko-canvas.png` | `cargo run -p ryuko-examples --bin canvas` |
| `ryuko-more.png` | `cargo run -p ryuko-examples --bin more` |
| `ryuko-charts.png` | `cargo run -p ryuko-examples --bin charts` |
| `ryuko-content.png` | `cargo run -p ryuko-examples --bin content` |
| `ryuko-chrome.png` | `cargo run -p ryuko-examples --bin chrome` |
| `ryuko-viz.png` | `cargo run -p ryuko-examples --bin viz` |

Run them from the repository root: the paths are relative to it.
