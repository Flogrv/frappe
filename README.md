<div align="center">

<img src="pkgbuild/frappe.svg" width="112" alt="">

# frappe

**Learn to touch-type, calmly.**

Adaptive lessons, daily challenges, timed tests, code and real switch sounds,
in one small app that follows your Omarchy theme.

[![Tests](https://github.com/Flogrv/frappe/actions/workflows/test.yml/badge.svg)](https://github.com/Flogrv/frappe/actions/workflows/test.yml)
[![Release](https://img.shields.io/github/v/release/Flogrv/frappe?color=FFD60A)](https://github.com/Flogrv/frappe/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-FFD60A)](LICENSE)
[![Contributions welcome](https://img.shields.io/badge/contributions-welcome-FFD60A)](CONTRIBUTING.md)

[Install](#install) · [Bar widget](#bar-widget) · [Shortcuts](#shortcuts) · [Contribute](CONTRIBUTING.md)

<img src="preview.png" alt="A lesson in progress, with the next key lit on the keyboard">

</div>

## What it does

- **Lessons**, inspired by keybr, start with six letters and add the next one
  when every letter so far reaches your target speed. Each lesson leans on your
  weakest letter, and the keyboard shows the next key and the finger for it.
- **Tests**, inspired by Monkeytype, run for 15 to 120 seconds or 10 to 100
  words. Mix in numbers or punctuation, or turn on the keyboard guide.
- **Daily** gives you the same 40 words for the day on your chosen layout and
  language. Correct each mistake and try to beat your best time.
- **Survival** gives you three lives to finish 30 words. Each mistake costs
  a life and holds the cursor in place until you type the correct character.
  Only completed challenges count toward your records.
- **Code** comes in whole snippets, line by line, with the indentation done for
  you. Code lessons teach symbols instead of letters.
- **Stats** track your speed and key mastery. Filter your runs by mode, or
  watch your speed, accuracy and current streak of clean keystrokes as you type.
- **Sounds** are recordings of 13 switches, from Holy Panda to buckling spring.
  Game sounds mark mistakes, every 50 clean keystrokes, new letters and
  the end of a run. You can adjust their volume separately.
- **Themes** follow Omarchy live, or pick one of the 14 built in, or
  [make your own](themes/README.md) with five colors.

<img src="docs/code.png" alt="Typing Rust in a timed test">

<details>
<summary>Survival and results</summary>

<img src="docs/survival.png" alt="A French survival run with two lives left">
<img src="docs/result.png" alt="Speed, accuracy and longest streak after a timed test">

</details>

### Make it yours

Press Esc and type to search. Use the left and right arrows to switch
between categories. The typing options let you stop on errors in any mode.
Display options include text size, three cursor shapes, word highlighting,
live stats and animations. Use the up and down arrows to preview themes,
switch recordings and sound levels. Enter saves the selection and Esc
cancels the preview.

### What you can type

| | |
| --- | --- |
| **Languages** | English, French, Spanish, German, Italian, Portuguese |
| **Code** | C, C++, Rust, Go, Python, JavaScript, TypeScript, Java, Bash, SQL |
| **Layouts** | QWERTY (US, UK, ES, IT, PT), AZERTY, QWERTZ, Dvorak, Colemak, BÉPO |

You can practice a layout your system doesn't use: keys then type what the
keyboard on screen shows. Words your layout has no keys for are left out.

Yours is missing? [Adding one](CONTRIBUTING.md) takes a text file and a line.

## Install

For the latest changes shown above, build from source. The package below is the last tagged release.

On Omarchy or any Arch Linux (x86_64), download the package, check it, then
install it:

```sh
curl -fLO https://github.com/Flogrv/frappe/releases/download/v1.0.1/frappe-1.0.1-1-x86_64.pkg.tar.zst
echo "d2295d2f88b5c310621eb94d4f860871e2dfb71d81be702fc98a90d6bae896ea  frappe-1.0.1-1-x86_64.pkg.tar.zst" | sha256sum -c &&
  sudo pacman -U frappe-1.0.1-1-x86_64.pkg.tar.zst
```

Frappe is then in the app launcher.

<details>
<summary>Where the package comes from</summary>

GitHub builds it from the tagged source with
[this workflow](.github/workflows/release.yml) and signs an attestation that
ties it to that commit. Releases are immutable: neither the tag nor the files
can change once published. To check it yourself with the GitHub CLI:

```sh
gh attestation verify frappe-1.0.1-1-x86_64.pkg.tar.zst \
  --repo Flogrv/frappe --source-ref refs/tags/v1.0.1
```

</details>

To build it yourself, on x86_64 or ARM, you need Rust and `base-devel`:

```sh
git clone https://github.com/Flogrv/frappe
cd frappe
bin/install
```

To remove it: `sudo pacman -R frappe`. Your settings and progress stay in
`~/.config/frappe` and `~/.local/share/frappe` until you delete them.

## Bar widget

This repository is also an Omarchy shell plugin: a keyboard icon in the bar
that opens Frappe and shows your speed and streak on hover. Install the app
above first, then:

```sh
omarchy plugin add https://github.com/Flogrv/frappe.git --enable
```

To remove it: `omarchy plugin remove io.github.flogrv.frappe`.

The widget runs `frappe --summary` once a minute and changes none of your
configuration.

## Shortcuts

| Key | Action |
| --- | --- |
| `Tab` | Start a new run |
| `Ctrl R` | Retry the same text |
| `F5` | Choose a mode |
| `F6` | Mute or unmute all sounds |
| `Esc` | Menu: mode, theme, sound, volume, target speed… |
| `F4` | Language to type |
| `F3` | Keyboard layout |
| `F2` | Stats |
| `Ctrl Backspace` | Erase the word |
| `Enter` | Next line in code, or next test from a result |
| `F1` or `?` | Show the shortcuts |
| `Ctrl +` / `Ctrl -` | Larger or smaller |
| `Ctrl Q` | Quit |

## Privacy

Nothing leaves your machine. Frappe has no account, no telemetry and makes no
network requests.

## Contribute

Languages, snippets, layouts, themes, translations, fixes: all welcome, and
most need little or no Rust. [CONTRIBUTING.md](CONTRIBUTING.md) has a short
recipe for each.

## Credits

- Switch recordings from [kbsim](https://github.com/tplai/kbsim) by Thomas Lai (MIT)
- [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono) (OFL 1.1)
- Layout data from [xkeyboard-config](https://www.freedesktop.org/wiki/Software/XKeyboardConfig/)
- Inspired by [keybr](https://www.keybr.com) and [Monkeytype](https://monkeytype.com)

Frappe is under the [MIT license](LICENSE).
