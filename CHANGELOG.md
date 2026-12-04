# Changelog

All notable changes to Ryuko. The format follows Keep a Changelog; versions use
semantic versioning.

## 0.3.0 - 2026-12-04

### Added

- The file layer: `path_bar` and `path_bar_menu`, `file_browser`, `file_picker`,
  `dropzone`, `avatar_upload`, the free `fs_list`, `path_has_extension`, and the
  emoji set (`emoji`, `emoji_supported`, `emoji_picker`, the two font loaders).
- The creative layer: the instruments (`knob`, `fader`, `level_meter`,
  `readout`, `dot_display`, `radial_gauge`), curves and gradients, the signature
  pad, and the canvas chrome (event track, format bar, canvas controls, selection
  ring and bar).
- The reporting plots: `waffle`, `split_bar`, `candlestick`, `dot_chart`,
  `time_histogram` and `uptime`.
- The chat and agent views: messages, the composer, reasoning, tool calls, the
  plan, the context meter, the model picker and prompt suggestions.
- `Canvas::text_font` draws text in any font role.
- `FontRole::MonoOpen`, the sixth embedded role.

### Tools and tests

- `tools/build_fonts.py`, `tools/gen_emoji.py`, `tools/gen_bidi.py`,
  `tools/gen_joining.py`, `tools/check_shape_size.py` and `tools/check_site.py`.
- `golden`, `fuzz`, `soak`, `bench` and `rtl` test suites.
- Six whole apps in `examples`: `dashboard`, `todo`, `notes`, `settings`,
  `mail` and `finance`.

### Changed

- CUI is vendored at `a86276d`, which embeds OpenMono as a sixth font.
- The docs grew a guide per family: forms, layout, data, charts, dev tools,
  chat, creative, files, theming, integration and migration.

## 0.2.0 - 2026-12-03

### Added

- Chat, agent, creative and instrument widgets, and the calendar views.
- Gallery demos for every component, each rendered light and dark for the site.

## 0.1.0 - 2026-12-02

### Added

- `ryuko` and `ryuko-sys`: a safe Rust API over CUI 1.5.0.
- The frame model: `App` for a window, `Context` for headless tests.
- The first 300 components: forms, navigation, data, dev tools and charts, each
  with an option struct mirroring its C `*_opts`.
