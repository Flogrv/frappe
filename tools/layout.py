"""Prints a keyboard layout from the system's xkb data, for layouts.json.

python3 tools/layout.py no
python3 tools/layout.py us workman
"""

import ctypes as c
import json
import sys

# Evdev key codes, row by row. ISO keyboards have one more key at the bottom.
TOP = [41, *range(2, 14)]
ISO = [TOP, [*range(16, 28)], [*range(30, 41), 43], [86, *range(44, 54)]]
ANSI = [TOP, [*range(16, 28), 43], [*range(30, 41)], [*range(44, 54)]]

# Dead keys become the combining characters that src/keyboard/accents.rs knows.
DEAD = {
    0xFE50: "̀",  # grave
    0xFE51: "́",  # acute
    0xFE52: "̂",  # circumflex
    0xFE53: "̃",  # tilde
    0xFE57: "̈",  # diaeresis
    0xFE5B: "̧",  # cedilla
}


class Names(c.Structure):
    _fields_ = [(n, c.c_char_p) for n in ("rules", "model", "layout", "variant", "options")]


def load_xkb():
    xkb = c.CDLL("libxkbcommon.so.0")
    xkb.xkb_context_new.restype = c.c_void_p
    xkb.xkb_keymap_new_from_names.restype = c.c_void_p
    xkb.xkb_keymap_new_from_names.argtypes = [c.c_void_p, c.POINTER(Names), c.c_int]
    symbols = c.POINTER(c.POINTER(c.c_uint32))
    by_level = xkb.xkb_keymap_key_get_syms_by_level
    by_level.argtypes = [c.c_void_p, c.c_uint32, c.c_uint32, c.c_uint32, symbols]
    xkb.xkb_keysym_to_utf32.argtypes = [c.c_uint32]
    xkb.xkb_keysym_to_utf32.restype = c.c_uint32
    return xkb


def character(xkb, keymap, code, level):
    """What a key types on a level, or a space for nothing."""
    symbols = c.POINTER(c.c_uint32)()
    # X key codes are evdev's plus 8.
    count = xkb.xkb_keymap_key_get_syms_by_level(keymap, code + 8, 0, level, c.byref(symbols))
    if count != 1:
        return " "
    if symbols[0] in DEAD:
        return DEAD[symbols[0]]
    ch = chr(xkb.xkb_keysym_to_utf32(symbols[0]))
    return ch if ch.isprintable() and ch != "\xa0" else " "


def main():
    if len(sys.argv) not in (2, 3):
        sys.exit(__doc__)
    layout, variant = sys.argv[1], (sys.argv[2:] or [""])[0]
    xkb = load_xkb()
    names = Names(b"evdev", b"pc105", layout.encode(), variant.encode(), b"")
    keymap = xkb.xkb_keymap_new_from_names(xkb.xkb_context_new(0), c.byref(names), 0)
    if not keymap:
        sys.exit(f"xkb doesn't know {layout} {variant}")
    iso = layout != "us"
    rows = [
        ["".join(character(xkb, keymap, code, level) for code in row) for level in range(4)]
        for row in (ISO if iso else ANSI)
    ]
    name = variant or layout
    entry = {"id": name, "name": name, "iso": iso, "language": None, "rows": rows}
    print(json.dumps(entry, ensure_ascii=False, indent=2))


main()
