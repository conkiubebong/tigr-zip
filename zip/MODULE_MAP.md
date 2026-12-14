# Module map

## Capabilities

Install `tigr-zip` with `daomai install tigr-zip`. See the [documentation](docs/README.md).

| Capability | API | Module | Verified targets |
| --- | --- | --- | --- |
| Sans-IO ZIP writer (stored, DEFLATE, descriptors, UTF-8, ZIP64) | `ZipWriter`, `build_zip`, `dos_datetime` | `zip_writer` | Windows x64, Linux x64 |
| File-backed and in-memory reader, ZIP64, streaming | `ZipFile`, `ZipFileEntry`, `EntryReader`, `open_bytes` | `zip_file` (implementation in `zip/_file.tg`) | Windows x64, Linux x64 |
| Extraction with zip-slip protection and caps | `Extractor`, `extract_zip`, `make_dirs` | `zip_file` | Windows x64, Linux x64 |
| Archive writer on disk | `ZipFileWriter` | `zip_file` | Windows x64, Linux x64 |
| Name safety, UTF-8 | `enclosed_name`, `safe_join`, `clean_components`, `link_is_safe`, `utf8_encode`, `utf8_decode`, `is_valid_utf8` | `zip_safe`, `zip_text` | Windows x64, Linux x64 |
| File layer | `sys_open_read`, `sys_create`, `sys_size`, `sys_read_at`, `sys_write`, `sys_mkdir`, `sys_is_dir`, `sys_close` | `zip_sys` (Windows), `zip_sys_linux` | one each |
| 0.1 in-memory reader | `list_entries`, `extract_entry_checked`, `extract_entry`, `verify_stored_crc`, ... | `zip_reader` | Windows x64, glibc Linux x64 |
| Portable re-export | the public names of `zip_reader`, `zip_writer`, `zip_safe`, `zip_text` | `zip` | Windows x64, Linux x64 |

- Distribution/import identifiers: `zip_reader`, `zip_writer`, `zip_file`, `zip_safe`, `zip_text`, `zip_sys`, `zip_sys_linux`; `zip` is added to `update.json` at the next release.

## Source ownership

- `zip/__init__.tg` (re-exports)
- `zip_reader.tg` (0.1 API, unchanged)
- `zip_writer.tg`, `zip_file.tg` (re-export), `zip/_file.tg`, `zip_safe.tg`, `zip_text.tg`
- `zip_sys.tg`, `zip_sys_linux.tg`

## Dependencies

- `zip_reader.tg` -> `crc32` (tigr-checksums), `deflate` (tigr-deflate), `hexcodec` (tigr-bytesutil)
- `zip_writer.tg` -> `crc32`, `deflate_encoder` (tigr-deflate), `zip_text`
- `zip/_file.tg` -> `crc32`, `deflate`, `zip_safe`, `zip_text`, `zip_writer`, `zip_sys`
