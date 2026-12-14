# Contributing to frappe

Thanks for being here. Small contributions are the best kind: a few snippets,
a fixed typo in a word list, a layout you use every day.

- **Something broken?** [Open a bug report](https://github.com/Flogrv/frappe/issues/new?template=bug.yml).
- **An idea?** [Open a request](https://github.com/Flogrv/frappe/issues/new?template=idea.yml)
  before writing a large change, so nobody works for nothing.
- **A recipe below?** No need to ask. Send the pull request.

## Get it running

You need Rust (stable) and, on Arch, `base-devel`, `alsa-lib` and `pipewire-alsa`.

```sh
git clone https://github.com/Flogrv/frappe
cd frappe
cargo run          # try it
bin/test           # formatting, lints and tests, the same as on GitHub
```

To see every screen without clicking through the app:

```sh
mkdir -p /tmp/screens
cargo run --example screens -- /tmp/screens
```

## Recipes

### Add a programming language

1. Create `src/typing/material/code/<id>.txt` with about a dozen short snippets
   and an empty line between them.
2. Add a line to `SUBJECTS` in `src/typing/material/mod.rs`:
   ```rust
   code("zig", "Zig", include_str!("code/zig.txt")),
   ```
3. Run `bin/test`.

Good snippets are valid, idiomatic, 1 to 12 lines of at most 60 characters,
indented by 4 spaces, in plain ASCII. Write them yourself: don't paste code
from projects with another license.

### Add a language

1. Create `src/typing/material/words/<id>.txt` with at least 400 words, the
   most common first, separated by spaces.
2. Add a line to `SUBJECTS`, with the alphabet in the order lessons teach it,
   the most common letters first:
   ```rust
   words("nl", "Nederlands", include_str!("words/nl.txt"), "enatirodslghvkmubpwjzcfxyq"),
   ```
3. Run `bin/test`.

Don't copy a word list from a project whose license isn't compatible with MIT.

### Add a keyboard layout

1. Print it from your system's xkb data, here Norwegian:
   ```sh
   python3 tools/layout.py no
   python3 tools/layout.py us workman    # with a variant
   ```
2. Check it, name it, and add it to `src/keyboard/layouts.json`.
3. If Hyprland should pick it up by itself, add the name that
   `hyprctl devices` shows to `LAYOUT_NAMES` in `src/system/desktop.rs`.
4. Run `bin/test`.

### Add a theme

See [themes/README.md](themes/README.md): a theme is one file with five colors,
and you can try it without building anything.

### Translate the app

The interface is in English and French. French is one file,
`src/system/i18n/fr.json`; fixes to it are welcome. For a new language, open a
request first, because the code only knows about two for now.

## The code

```text
src/
  app/        state, input, the life of a run
  typing/     what to type (material/), sessions, lessons, results
  keyboard/   layouts, fingers, dead keys
  system/     desktop, storage, sound, translations
  ui/         everything that is drawn
themes/       one file per theme
plugin/       the Omarchy bar widget
tests/        the real app, driven without a window
```

Simple beats clever. A few rules keep it that way, and `bin/test` checks the
first two:

- `cargo fmt` decides the formatting.
- A function has at most 25 lines. If it needs more, it does more than one thing.
- A file is about one thing, and says which in its first line.
- Names say what something is. Comments say why.
- A fix or a feature comes with a test.
- A new dependency needs a good reason.

To add a kind of text that is neither words nor code, implement the `Material`
trait; nothing else has to know.

## Pull requests

- One change per pull request, on a branch from `main`.
- A short title that says what it does: "Add Zig", "Keep the caret in view".
- A before and after picture if it changes what you see.
- `bin/test` passes.

By contributing you agree that your work is under the [MIT license](LICENSE),
and to follow the [code of conduct](CODE_OF_CONDUCT.md).

## Releasing

For the maintainer:

1. Set the version in `Cargo.toml`, `Cargo.lock`, `pkgbuild/PKGBUILD` and
   `manifest.json`, and describe it in `CHANGELOG.md`.
2. Push a tag: `git tag v1.2.3 && git push origin v1.2.3`. GitHub builds,
   attests and publishes the package.
3. Put the new version and the checksum from `SHA256SUMS` in the README.
