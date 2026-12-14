# tigr-zip

ZIP archives for Tigr: a writer (stored and DEFLATE, data descriptors, UTF-8 names, ZIP64), a file-backed reader that never loads the whole archive, streaming extraction with zip-slip protection, and an in-memory reader. Tested on Windows x64 and Linux x64.

## Install

```sh
daomai install tigr-zip
```

Depends on tigr-deflate, tigr-checksums and tigr-bytesutil.

## Quick start

Save as `app.tg`, then `daomai build app.tg -o app.exe`.

```tigr
from zip_file import ZipFile, ZipFileWriter

def main() -> None:
    w: ZipFileWriter = ZipFileWriter("out.zip", False, -1)
    w.add_bytes("hello.txt", [104, 105], 8, 1700000000, 0)
    w.close("")

    zf: ZipFile = ZipFile("out.zip")
    print(zf.read(zf.find("hello.txt"), 1048576))    # [104, 105]
    zf.close()

main()
```

On Linux, add a one-line `zip_sys.tg` next to your program; see [Platforms](zip/docs/platforms.md).

## Imports

| Import | Gives | Page |
|---|---|---|
| `zip_file` | `ZipFile`, `EntryReader`, `Extractor`, `extract_zip`, `ZipFileWriter` | [Reading](zip/docs/reading.md), [Extracting](zip/docs/extracting.md), [Writing](zip/docs/writing.md) |
| `zip_writer` | `ZipWriter`, `build_zip` (no file access) | [Writing](zip/docs/writing.md) |
| `zip_reader` | list and extract from a byte list | [In-memory reader](zip/docs/in-memory.md) |
| `zip_safe`, `zip_text` | name safety rules, UTF-8 helpers | [Names and text](zip/docs/names.md) |
| `zip_sys`, `zip_sys_linux` | the file layer (Windows, Linux) | [Platforms](zip/docs/platforms.md) |
| `zip` | everything portable above (reader, writer, names, text); in the source tree, not yet in a release | [Documentation index](zip/docs/README.md) |

Full index: [zip/docs/README.md](zip/docs/README.md). Licence: MIT or Apache-2.0.
