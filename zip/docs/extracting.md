# Extracting

Import `zip_file`. On Linux see [Platforms](platforms.md).

`extract_zip(path, dest)` extracts everything in strict mode and returns the `Extractor` with its counters.

```tigr
from zip_file import Extractor, ZipFileWriter, extract_zip

def main() -> None:
    w: ZipFileWriter = ZipFileWriter("in.zip", False, -1)
    w.add_dir("src", 1700000000, 0)
    w.add_bytes("src/a.txt", [104, 105], 8, 1700000000, 0)
    w.close("")

    x: Extractor = extract_zip("in.zip", "unpacked")
    print(x.files, x.dirs, x.bytes_written)    # 1 1 2

main()
```

## `Extractor`

Use it directly to choose lenient mode or set limits.

```tigr
from zip_file import Extractor, ZipFile, ZipFileWriter

def main() -> None:
    w: ZipFileWriter = ZipFileWriter("in.zip", False, -1)
    w.add_bytes("../outside.txt", [1], 0, 1700000000, 0)
    w.add_bytes("inside.txt", [2], 0, 1700000000, 0)
    w.close("")

    x: Extractor = Extractor("unpacked", False)    # dest, strict
    x.max_total = 1048576
    x.max_entries = 100
    zf: ZipFile = ZipFile("in.zip")
    x.extract_all(zf)
    zf.close()
    print(x.files, x.skipped)                      # inside.txt is written, the other is listed

main()
```

| Member | Meaning |
|---|---|
| `Extractor(dest, strict)` | `dest` is created when missing |
| `extract_all(zf)` | every entry |
| `extract_one(zf, index)` | one entry |
| `max_total` | cap on the sum of declared uncompressed sizes (default 1 TiB) |
| `max_entries` | cap on the entry count (default 10000000) |
| `files`, `dirs`, `bytes_written` | counters |
| `skipped` | entries that were not written, with the reason |

`extract_all` checks both caps before writing anything. Existing files are overwritten. `make_dirs(path)` creates a folder and its parents and is also exported.

## Safety

- Names are normalised with both `/` and `\` as separators. Absolute names, drive letters, NUL and `..` that climbs above the destination are refused: `ValueError` when `strict`, listed in `skipped` otherwise. On Windows a name containing `:` is refused too.
- Only regular files and directories are created. Symbolic links and other special files are listed in `skipped`, so a link in the archive cannot redirect a later write.
- The check is on names. It cannot see a symbolic link that **already exists** inside `dest`; extract into a fresh folder.
- File modes and modification times are not restored.

The rules themselves are in [Names and text](names.md).
