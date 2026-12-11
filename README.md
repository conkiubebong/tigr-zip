# tigr-zip

List and extract entries from in-memory ZIP archives.

## Install and import

```sh
daomai install tigr-base64-0.1.5
daomai install tigr-bytesutil-0.1.5
daomai install tigr-checksums-0.1.5
daomai install tigr-deflate-0.1.5
daomai install tigr-compression-0.1.5
daomai install tigr-zip
```

The distribution exposes `zip_reader.tg` as `zip_reader`. Pass archive contents as a byte list or as even-length lowercase hex. This example reads the central directory of an empty archive:

```tigr
from zip_reader import list_entries_hex, extract_entry_hex

entries = list_entries_hex("504b0506000000000000000000000000000000000000")
assert len(entries) == 0
assert extract_entry_hex("504b0506000000000000000000000000000000000000", "missing") == ""
```

Use trusted, complete archives. The reader does not perform full ZIP validation or cap decompressed output. It supports stored entries and deflated ASCII text. Deflated binary payloads and ZIP64 are outside the supported scope. Extraction returns data in memory and does not write files. Call `verify_stored_crc` separately to check the integrity of a stored entry.

## Licenses

- [LICENSE-MIT](LICENSE-MIT)
- [LICENSE-APACHE](LICENSE-APACHE)
## API reference

Import each symbol with `from zip_reader import <name>`.

| API | Behavior |
| --- | --- |
| `ZipEntry`, `EocdInfo` | Hold a central directory entry's name, method, sizes, CRC and local header offset, or the end record's directory offset, size and entry count. |
| `find_eocd(data)`, `parse_eocd(data, eocd_off)` | Locate the end record from the tail (`-1` if absent), then read a complete record at a known offset. |
| `list_entries(data)`, `list_entries_hex(archive_hex)` | Read the central directory. No end record yields an empty list. A bad directory signature can stop the scan after entries already read. |
| `find_entry_index(entries, name)` | Find the first exact entry name or return `-1`. |
| `extract_raw(data, local_offset, comp_size)` | Copy the stored or still-compressed payload from a known local header. |
| `extract_entry(data, entries, name)`, `extract_entry_hex(archive_hex, name)` | Read the named payload into a byte list or lowercase hex. An absent entry, unsupported method or empty payload can yield an empty result. |
| `verify_stored_crc(data, entries, name)`, `compute_crc32(data)` | Verify a named stored entry against its central directory CRC, or compute a CRC over bytes directly. |
| `wrap_as_gzip(raw, crc32_val, uncomp_size)` | Frame raw DEFLATE bytes for the gzip text decoder, with a supplied CRC and expanded size. |
| `u16le(data, i)`, `u32le(data, i)` | Read a 16-bit or 32-bit little-endian value at byte offset `i`. |
| `match_sig(data, i, s0, s1, s2, s3)` | Check the four signature bytes at offset `i`. |
| `bytes_to_ascii`, `ascii_str_to_bytes` | Convert a complete ASCII byte range to text or ASCII text to a byte list. |

### `zip_reader.tg`

- `def u16le(data: list[int], i: int) -> int:`
- `def u32le(data: list[int], i: int) -> int:`
- `def match_sig(data: list[int], i: int, s0: int, s1: int, s2: int, s3: int) -> bool:`
- `def bytes_to_ascii(data: list[int], start: int, length: int) -> str:`
- `def compute_crc32(data: list[int]) -> int:`
- `def find_eocd(data: list[int]) -> int:`
- `def parse_eocd(data: list[int], eocd_off: int) -> EocdInfo:`
- `def list_entries(data: list[int]) -> list[ZipEntry]:`
- `def find_entry_index(entries: list[ZipEntry], name: str) -> int:`
- `def extract_raw(data: list[int], local_offset: int, comp_size: int) -> list[int]:`
- `def wrap_as_gzip(raw: list[int], crc32_val: int, uncomp_size: int) -> list[int]:`
- `def ascii_str_to_bytes(s: str) -> list[int]:`
- `def extract_entry(data: list[int], entries: list[ZipEntry], name: str) -> list[int]:`
- `def verify_stored_crc(data: list[int], entries: list[ZipEntry], name: str) -> bool:`
- `def list_entries_hex(archive_hex: str) -> list[ZipEntry]:`
- `def extract_entry_hex(archive_hex: str, name: str) -> str:`


## Module map

See [MODULE_MAP.md](MODULE_MAP.md) for source ownership, public API signatures and import/dependency edges.

