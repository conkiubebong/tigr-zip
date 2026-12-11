# tigr-zip

Read and write ZIP archives in Tigr: sans-IO writer (stored and DEFLATE, ZIP64, data descriptors), file-backed reader with streaming extraction and zip-slip protection, and an in-memory reader. Works on Windows and Linux.

## Install

```
daomai install tigr-zip
```

## Quick start

```tigr
import zip_file
import zip_reader
import zip_writer

# List entries in an in-memory archive
entries: list[zip_reader.ZipEntry] = zip_reader.list_entries(archive_bytes)
for e in entries:
    print(e.name)

# Open a ZIP file on disk and extract it
zf: zip_file.ZipFile = zip_file.ZipFile()
zf.open("archive.zip")
ex: zip_file.Extractor = zip_file.Extractor(zf, "output/")
ex.extract_all()

# Open a ZIP from bytes in memory
zf2: zip_file.ZipFile = zip_file.open_bytes(archive_bytes)

# Create a ZIP archive in memory
w: zip_writer.ZipWriter = zip_writer.ZipWriter()
out: list[int] = w.add("hello.txt", zip_writer.METHOD_STORED, 0, file_bytes)
out = out + w.finish()
```

## API

### `list_entries(data: list[int]) -> list[ZipEntry]`
Read all central directory entries from an in-memory archive without strict validation.

### `find_entry_index(entries: list[ZipEntry], name: str) -> int`
Return the index of the first entry whose name matches, or `-1`.

### `extract_raw(data: list[int], local_offset: int, comp_size: int) -> list[int]`
Copy a raw (compressed) entry payload by its local header offset.

### `find_eocd(data: list[int]) -> int`
Find the end-of-central-directory record offset, or `-1`.

### `ZipEntry`
Central directory record fields: `name`, `method`, `comp_size`, `uncomp_size`, `crc32`, `local_offset`, `flags`.

### `ZipFile`
File-backed reader: never loads the whole archive. Call `open(path)`, then iterate `entries` for `ZipFileEntry` objects. Use `open_bytes(data)` to open an in-memory archive.

### `open_bytes(data: list[int]) -> ZipFile`
Open an in-memory archive as a `ZipFile`.

### `extract_zip(path: str, dest: str) -> None`
Extract all entries of the archive at `path` into the directory `dest`.

### `ZipFileEntry`
One central directory record from a `ZipFile`, with extended ZIP64 and Unix metadata.

### `EntryReader`
Streaming decompressor for a single `ZipFileEntry`. Decompresses in pieces and verifies CRC-32 and sizes at the end.

### `Extractor`
Writes entries from a `ZipFile` below a destination folder, refusing names that would escape it (zip-slip protection).

### `ZipWriter`
Sans-IO ZIP writer. All methods return the bytes to append to the archive.

- `add(name: str, method: int, unix_time: int, data: list[int]) -> list[int]` — write a complete entry.
- `begin_file(name: str, method: int, unix_time: int, large: bool) -> list[int]` — start a streaming entry.
- `write(data: list[int]) -> list[int]` — feed data to the current streaming entry.
- `end_file() -> list[int]` — finalise the current streaming entry with a data descriptor.
- `finish() -> list[int]` — write the central directory and end record.

### `ZipFileWriter`
File-backed `ZipWriter` that writes directly to a file.

### `dos_datetime(unix: int) -> list[int]`
Convert a Unix timestamp to MS-DOS `[time, date]` format (2-second resolution).

### `unix_from_dos(dos_time: int, dos_date: int) -> int`
Convert an MS-DOS date/time pair to a Unix timestamp (UTC).

### Constants
`METHOD_STORED` (0), `METHOD_DEFLATE` (8).

## Platforms

The file-backed reader (`ZipFile`, `Extractor`) needs the `zip_sys` layer. On Linux, place a one-line `zip_sys.tg` with `from zip_sys_linux import *` next to your sources.

| Platform | Status |
|----------|--------|
| Windows x64 | ✅ |
| Linux x64 | ✅ |
| Android ARM64 | ❌ |

## License
MIT or Apache-2.0 — see LICENSE files.
