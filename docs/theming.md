# Theming

Ryuko has no CSS and no theme file. CUI carries a light and a dark palette plus
eight accents, and every widget reads semantic tokens from the frame. Changing
the theme changes everything drawn in that frame, including your own canvas.

## Light, dark and accent

```rust
use ryuko::{Accent, ThemeMode};

fn paint(ui: &mut ryuko::Ui) {
    ui.set_theme(ThemeMode::Dark);
    ui.set_accent(Accent::Violet);
}
```

The change lands on the next frame.

`theme_mode()` and `accent()` read the current values. `Accent::ALL` is the list
the site and the gallery use to build a swatch row.

For a control the user can press, use `theme_toggle()` for a light/dark switch,
or `theme_switcher(&mut choice, true)` for the three-way Light / Dark / System
control. `ThemeChoice::System` follows the host and leaves the mode alone.

## Tokens

A token is a colour role, not a value:

```rust
use ryuko::{Color, Token};

let edge = ui.token_color(Token::Border);
let paint = Color::token(Token::Accent);
```

`Color::token(..)` is the lazy form: the widget resolves it inside the frame, so
it is correct after a theme change. `ui.token_color(..)` resolves now, which is
what a `Canvas` closure needs.

The tokens are `Background`, `Surface`, `SurfaceRaised`, `SurfaceMuted`,
`Foreground`, `TextSecondary`, `TextMuted`, `Border`, `Accent`, `AccentStrong`,
`Success`, `Warning`, `Danger` and `Info`.

## Rules

- Style with tokens, never with literal greys. A hardcoded `#888` breaks the
  dark theme.
- Use `Accent` for the one thing on screen that matters. Everything else is a
  surface or a border.
- If you need a shade in between, mix two resolved colours with
  `Color::mix(other, t)`; it blends in OKLab, so the result stays even.
- Test both modes. The gallery renders every demo twice for exactly this reason.

Next: [Integration](integration) for the window, the renderer and the frame
loop.
