# Tools

Python 3 scripts, standard library only. Run them from anywhere; they find the
repository root themselves.

| Script | What it does |
|---|---|
| `screenshots.py` | Runs every example that writes a PNG, then checks the files in `assets/screenshots`. `--check` only checks. |
| `icons.py` | Regenerates `ryuko/src/icons.rs` from CUI's `cui_icons.h`. `--check` fails if it is out of date. |
| `coverage.py` | Counts the `CUI_API` functions in `cui.h` against the ones `ryuko` reaches. `--missing` lists them. |
| `docs.py` | Builds `docs/reference.md` from the doc comments on public methods. `--check` fails if it is out of date. |

```sh
python tools/screenshots.py
python tools/icons.py --check
python tools/coverage.py --missing
python tools/docs.py
```

The `--check` flags are what a CI job would run: they change nothing and fail
when a generated file or a screenshot is stale.
