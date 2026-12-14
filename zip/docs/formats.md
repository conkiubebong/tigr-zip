# Formats and limits

## Read by `zip_file`

- Single-disk archives, methods 0 (stored) and 8 (DEFLATE).
- ZIP64: end record, locator and entry extra field.
- UTF-8 names (flag bit 11, or bytes that are valid UTF-8), otherwise Latin-1.
- Data descriptors (sizes and CRC are taken from the central directory).
- Extended timestamp (0x5455) and Unix modes (made-by host 3).
- Data in front of the archive (self-extractors).
- Archive and entry comments.
- The central directory is limited to 64 MiB.

Refused with `ValueError`: encryption, other compression methods, multi-disk archives.

## Not supported

- Encryption; BZIP2, LZMA, Zstandard and other methods; multi-disk archives.
- The Unicode path extra field (0x7075).
- Updating an existing archive in place.
- Restoring file mode, owner or time on extraction.

The [in-memory reader](in-memory.md) additionally does not read ZIP64.

## Not exercised

No real file of 4 GiB or more was made, so offsets and sizes above that limit have not been run. Forced ZIP64 entries, the ZIP64 end record and 70000 entries are covered by the [tests](development.md).
