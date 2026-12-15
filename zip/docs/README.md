# tigr_zip documentation

| Page | Contents |
|---|---|
| [Writing archives](writing.md) | `ZipWriter`, `build_zip`, `ZipFileWriter` |
| [Reading archives](reading.md) | `ZipFile`, `ZipFileEntry`, `EntryReader`, `open_bytes` |
| [Extracting](extracting.md) | `Extractor`, `extract_zip`, zip-slip protection, limits |
| [In-memory reader](in-memory.md) | `zip_reader`: the byte-list API |
| [Names and text](names.md) | `zip_safe`, `zip_text` |
| [Platforms](platforms.md) | Windows, Linux, the `zip_sys` layer |
| [Formats and limits](formats.md) | what is supported and refused |
| [Troubleshooting](troubleshooting.md) | error messages and their causes |
| [Development](development.md) | layout of the source, tests, benchmark |
| [Origin](origin.md) | references and licences |

## The `zip` import

`zip` re-exports the parts that do not call the operating system: everything in `zip_reader`, `zip_writer`, `zip_safe` and `zip_text`. The file-backed classes stay in `zip_file`. It is in the source tree (use `--path`) and is not yet part of a released version; the other imports are.

Use `from zip import ...`, so that the built-in `zip` function keeps its name.

```tigr
from zip import build_zip, extract_entry_checked, utf8_encode

def main() -> None:
    archive: list[int] = build_zip(["a.txt"], [utf8_encode("hello")], 8, 1700000000)
    print(extract_entry_checked(archive, "a.txt", 100) == utf8_encode("hello"))    # True

main()
```
