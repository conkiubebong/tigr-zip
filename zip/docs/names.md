# Names and text

## `zip_safe`

Lexical rules for entry names and link targets. They behave the same on every host, and both `/` and `\` count as separators.

```tigr
from zip_safe import enclosed_name, safe_join, clean_components, link_is_safe

def main() -> None:
    print(enclosed_name("a/./b//c"))              # a/b/c
    print(enclosed_name("../x") == "")            # True
    print(safe_join("out", "a/../b"))             # out/b
    print(clean_components("a/b"))                # [a, b]
    print(link_is_safe("a/l", "../../x", False))  # False

main()
```

| Call | Returns |
|---|---|
| `clean_components(name)` | path parts; empty list when unsafe; `["."]` for the root itself |
| `enclosed_name(name)` | the cleaned relative name, or `""` when it would escape |
| `safe_join(base, name)` | `base` plus the enclosed name, or `""` |
| `link_is_safe(entry_name, linkname, hard)` | the link target stays inside the root |

## `zip_text`

```tigr
from zip_text import utf8_encode, utf8_decode, is_valid_utf8, is_ascii, latin1_decode

def main() -> None:
    raw: list[int] = utf8_encode("h" + chr(233))
    print(raw)                                    # [104, 195, 169]
    print(utf8_decode(raw, 0, len(raw)))
    print(is_valid_utf8(raw, 0, len(raw)), is_ascii(raw))    # True False
    print(latin1_decode([233], 0, 1))

main()
```

`utf8_decode` replaces invalid bytes with U+FFFD. `is_valid_utf8` rejects overlong forms, surrogates and values above U+10FFFF.
