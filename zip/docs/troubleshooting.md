# Troubleshooting

| Symptom | Cause and fix |
|---|---|
| `zip: cannot open <path>` | the file does not exist or cannot be opened |
| `zip: not a ZIP archive (too small)`, `zip: no end of central directory record` | not a ZIP file, or it was cut off |
| `zip: <name> is encrypted`, `uses unsupported method N` | see [Formats and limits](formats.md) |
| `zip: <name> has a bad checksum` / `has the wrong size` | the data is damaged or the directory lies |
| `zip: <name> is too large` | raise `max_size` in `ZipFile.read` if you trust the archive |
| `zip: unsafe path in archive: <name>` | strict extraction refused a name; see [Extracting](extracting.md) |
| `zip: the archive expands beyond the allowed total`, `zip: too many entries` | `Extractor.max_total` or `max_entries` |
| `zip: entry passed 4 GiB; declare it large when it is begun` | pass `large=True` to `begin_file` |
| `zip: an entry is still open`, `zip: the archive is finished` | writer calls out of order |
| `tigr_zip: ...` | raised by `extract_entry_checked` in the [in-memory reader](in-memory.md) |
| A Linux build tries to use `kernel32.dll` | add the one-line `zip_sys.tg`; see [Platforms](platforms.md) |
