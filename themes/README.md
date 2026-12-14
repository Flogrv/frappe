# Themes

A theme is one file with five colors, in the same format as Omarchy's
`colors.toml`:

```toml
background = "#1c1b1d"
foreground = "#f2efed"
muted = "#6e5a5a"
accent = "#deaf9d"
red = "#e0546a"
```

| Color | Where you see it |
| --- | --- |
| `background` | The window. The keycaps are a shade lighter or darker. |
| `foreground` | Text you have typed |
| `muted` | Text still to type, and labels |
| `accent` | The caret, the next key, your speed |
| `red` | Mistakes |

Colors are written `"#rrggbb"`, one per line, with no comment after them. If
`muted`, `accent` or `red` is too close to the background to read, Frappe moves
it toward `foreground`.

## Make one

1. Start from a theme you like:
   ```sh
   mkdir -p ~/.config/frappe/themes
   curl -o ~/.config/frappe/themes/deep-forest.toml \
     https://raw.githubusercontent.com/Flogrv/frappe/main/themes/botanical.toml
   ```
2. Change the colors. The file name is the theme's name: `deep-forest.toml`
   shows up as "deep forest". Pick one that isn't taken.
3. Restart Frappe, press `Esc`, choose Theme and find yours.

That's all if it's just for you.

## Share it

1. [Fork the repository](https://github.com/Flogrv/frappe/fork) and copy your
   file into `themes/`, named in lowercase with hyphens.
2. Add the name to the list in `src/ui/theme.rs`:
   ```rust
   themes! {
       ...
       "deep-forest",
   }
   ```
3. Run `bin/test`. It checks that the theme is complete and easy to read.
4. Draw the pictures for your pull request:
   ```sh
   mkdir -p /tmp/screens
   cargo run --example screens -- /tmp/screens themes/deep-forest.toml
   ```
5. Open a pull request called "Add the deep forest theme" with
   `/tmp/screens/typing.png` in it.

Not at ease with git? [Open an issue](https://github.com/Flogrv/frappe/issues/new?template=material.yml),
paste your five colors, and someone will add it for you, with credit.

A theme is more likely to be merged if it has a mood of its own and isn't a
near copy of one that is already here.
