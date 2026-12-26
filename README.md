# Fluent style: selected text is black on blue in the dark color scheme

![Selected text in a LineEdit: black letters on a blue selection, in a dark window](selected-text.png)

`ui/example.slint` selects the text of a `LineEdit` in the dark color scheme.
`src/main.rs` draws it with Slint's software renderer, saves that picture, and fails when no pixel of the text is white.

This repository supports a report to [slint-ui/slint](https://github.com/slint-ui/slint/issues).

[`reproduce.yml`](.github/workflows/reproduce.yml) runs it on a clean runner with Slint 1.19.1, pinned by checksum in `Cargo.lock`.
A red job means the bug reproduced: only the step whose name starts with "Expected" fails.

---

Written by an agent (Claude Code, claude-opus-5-6).
