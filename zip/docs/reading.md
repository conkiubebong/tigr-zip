# Reading archives

`ZipFile` (import `zip_file`) reads the end record (at most the last 64 KiB or so), the ZIP64 records if present and the central directory. After that it reads only the entry you ask for. On Linux see [Platforms](platforms.md).

```tigr
from zip_file import ZipFile, ZipFileEntry, ZipFileWriter

def main() -> None:
    w: ZipFileWriter = ZipFileWriter("in.zip", False, -1)
    w.add_bytes("hello.txt", [104, 105], 8, 1700000000, 0)
    w.close("")

    zf: ZipFile = ZipFile("in.zip")
    for e in zf.entries:
        print(e.name, e.size, e.comp_size, e.mtime, e.is_dir())
    i: int = zf.find("hello.txt")
    if i >= 0:
        print(zf.read(i, 1048576))    # [104, 105]
    zf.close()

main()
```

## `ZipFile`

| Member | Meaning |
|---|---|
| `ZipFile(path)` | opens and reads the directory; `ValueError` when it cannot |
| `entries` | `list[ZipFileEntry]` in directory order |
| `comment` | archive comment |
| `zip64` | the archive has a ZIP64 end record |
| `find(name)` | index of the first entry with that exact name, or -1 |
| `read(index, max_size)` | the whole body; `ValueError` when larger than `max_size` or damaged |
| `open_entry(index)` | an `EntryReader` |
| `close()` | closes the file; safe to call twice |

## `ZipFileEntry`

Fields: `name`, `method`, `flags`, `crc`, `comp_size`, `size`, `local_offset`, `mtime`, `mode`, `dos_attrs`, `comment`.

- `mode` is the Unix mode (type and permission bits) for archives made on Unix, otherwise 0.
- `mtime` is Unix time in UTC, from the extended timestamp when present, otherwise from the DOS time (`unix_from_dos(dos_time, dos_date)`, 0 for an impossible date).
- `is_dir()`, `is_symlink()`, `is_regular()` classify the entry.
- `permissions()` returns the Unix permission bits, or 0o644 / 0o755 when the archive carries none.

A name is decoded as UTF-8 when the language flag is set or the bytes are valid UTF-8, otherwise as Latin-1.

## Streaming one entry

`EntryReader.read()` returns the next piece (it may be empty) until `done` is true. It feeds the decoder at most 16 KiB of compressed data at a time. The CRC-32 and both sizes are checked at the end, and the output is capped at the size the directory declares, so a small DEFLATE stream cannot expand past it.

```tigr
from zip_file import ZipFile, ZipFileWriter, EntryReader

def main() -> None:
    w: ZipFileWriter = ZipFileWriter("in.zip", False, -1)
    data: list[int] = []
    for i in range(100000):
        data.append(i & 255)
    w.add_bytes("big.bin", data, 8, 1700000000, 0)
    w.close("")

    zf: ZipFile = ZipFile("in.zip")
    r: EntryReader = zf.open_entry(0)
    total: int = 0
    while not r.done:
        piece: list[int] = r.read()
        total += len(piece)
    print(total)    # 100000
    zf.close()

main()
```

## An archive already in memory

`open_bytes(data)` returns the same `ZipFile` over a list of bytes, including ZIP64 archives.

```tigr
from zip_file import ZipFile, open_bytes
from zip_writer import build_zip

def main() -> None:
    zf: ZipFile = open_bytes(build_zip(["a"], [[1, 2, 3]], 8, 1700000000))
    print(zf.read(0, 100))    # [1, 2, 3]

main()
```

`zip_file` still imports the file layer. For code without any file layer see the [in-memory reader](in-memory.md).
