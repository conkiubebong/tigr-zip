# Module map

## Capabilities

Install `tigr-zip` with `daomai install tigr-zip`. Public import `zip_reader` is implemented by `zip_reader.tg`. The source preview imports `crc32`, `deflate` and `hexcodec`. [README examples](README.md#install-and-import)

| Capability | API | Verified targets |
| --- | --- | --- |
| Locate the end record and list the central directory | `find_eocd`, `parse_eocd`, `list_entries`, `list_entries_hex` | Windows x64, glibc Linux x64 |
| Extract validated stored or DEFLATE bytes within a cap | `extract_entry_checked` | Windows x64, glibc Linux x64 |
| Extract payloads and check stored-entry CRC | `extract_raw`, `extract_entry`, `extract_entry_hex`, `verify_stored_crc` | Windows x64, glibc Linux x64 |

The generated snapshot below predates the checked API and the switch from gzip text conversion to raw DEFLATE.

- Distribution/import identifiers: `zip_reader`

## Source ownership

- `zip_reader.tg`

## Public API

- `zip_reader.tg` — `ZipEntry`, `EocdInfo`
- `zip_reader.tg` — `ascii_str_to_bytes(s: str)`
- `zip_reader.tg` — `bytes_to_ascii(data: list[int], start: int, length: int)`
- `zip_reader.tg` — `compute_crc32(data: list[int])`
- `zip_reader.tg` — `extract_entry_hex(archive_hex: str, name: str)`
- `zip_reader.tg` — `extract_entry(data: list[int], entries: list[ZipEntry], name: str)`
- `zip_reader.tg` — `extract_raw(data: list[int], local_offset: int, comp_size: int)`
- `zip_reader.tg` — `find_entry_index(entries: list[ZipEntry], name: str)`
- `zip_reader.tg` — `find_eocd(data: list[int])`
- `zip_reader.tg` — `list_entries_hex(archive_hex: str)`
- `zip_reader.tg` — `list_entries(data: list[int])`
- `zip_reader.tg` — `match_sig(data: list[int], i: int, s0: int, s1: int, s2: int, s3: int)`
- `zip_reader.tg` — `parse_eocd(data: list[int], eocd_off: int)`
- `zip_reader.tg` — `u16le(data: list[int], i: int)`
- `zip_reader.tg` — `u32le(data: list[int], i: int)`
- `zip_reader.tg` — `verify_stored_crc(data: list[int], entries: list[ZipEntry], name: str)`
- `zip_reader.tg` — `wrap_as_gzip(raw: list[int], crc32_val: int, uncomp_size: int)`

## Dependencies

- `zip_reader.tg` → `base64`
- `zip_reader.tg` → `compression`
- `zip_reader.tg` → `crc32`
- `zip_reader.tg` → `hexcodec`
