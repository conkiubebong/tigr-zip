# tigr-zip

ZIP archives for Tigr: a writer (stored and DEFLATE, data descriptors, UTF-8 names, ZIP64), a file-backed reader that never loads the archive, streaming extraction with zip-slip protection, and the original in-memory reader.

Version 0.2.0. Windows x64 and Linux x64, native builds only (the file layer calls the operating system; `daomai run` cannot execute it, the sans-IO writer and the in-memory reader run in the interpreter too).

## Capabilities

| Task | API | Module |
| --- | --- | --- |
| Build an archive piece by piece (sans-IO: every call returns the bytes to append) | `ZipWriter.add`, `add_dir`, `begin_file` / `write` / `end_file`, `finish`, `build_zip` | `zip_writer` |
| Open an archive on disk without loading it; read one entry with ranged reads | `ZipFile(path)`, `entries`, `find`, `read`, `open_entry` | `zip_file` |
| Open an archive that is already in memory, same API (also reads ZIP64) | `open_bytes(data)` | `zip_file` |
| Decompress an entry in 16 KiB pieces with CRC and size checks | `EntryReader.read()` until `done` | `zip_file` |
| Extract below a folder, refusing names that escape it | `Extractor(dest, strict)`, `extract_all`, `extract_one`, `extract_zip(path, dest)` | `zip_file` |
| Write an archive to disk, adding files from disk without loading them | `ZipFileWriter(path, force_zip64, level)`, `add_path`, `add_bytes`, `add_dir`, `close` | `zip_file` |
| Name rules (the Rust crate's `enclosed_name`), UTF-8 helpers | `enclosed_name`, `safe_join`, `clean_components`, `link_is_safe`, `utf8_encode`, `utf8_decode` | `zip_safe`, `zip_text` |
| 0.1 API: list and extract from a byte list, stored and DEFLATE (plus `extract_entry_checked`) | `list_entries`, `extract_entry_checked`, ... | `zip_reader` |

```tigr
from zip_file import ZipFile, ZipFileWriter, extract_zip

w = ZipFileWriter("out.zip", False, -1)
w.add_dir("docs", 1700000000, 0)
w.add_path("docs/big.log", "big.log", 8, 1700000002, 0)   # streamed from disk, never held whole
w.add_bytes("hello.txt", [104, 105], 8, 1700000004, 0)
w.close("")

zf = ZipFile("out.zip")                                    # reads the end record and the directory only
data = zf.read(zf.find("hello.txt"), 1048576)              # ValueError if larger than the cap or damaged
zf.close()
extract_zip("out.zip", "unpacked")                         # ValueError on a name like ../x or C:\x
```

## Install and import

```sh
daomai install tigr-zip
```

Imports: `zip_writer`, `zip_file`, `zip_reader`, `zip_safe`, `zip_text`, `zip_sys`, `zip_sys_linux`. Dependencies: tigr-deflate (DEFLATE encoder and decoder), tigr-checksums (CRC-32), tigr-bytesutil.

## Platforms

`zip_sys.tg` is the Windows file layer (kernel32). The compiler cannot choose code by target, so on Linux the program puts a one-line file named `zip_sys.tg` next to its sources:

```python
from zip_sys_linux import *
```

then `daomai build app.tg --target=linux -o app`. `tests/select_linux/` is a working example (the test script passes it with `--path`). The layer has eight functions (`sys_open_read`, `sys_create`, `sys_size`, `sys_read_at`, `sys_write`, `sys_mkdir`, `sys_is_dir`, `sys_close`); the sans-IO `zip_writer` needs none of them. The Linux layer uses libc `calloc` because `mem.alloc` crashes at run time on the Linux back end of DaoMai 0.2.4.

## Design

- **Sans-IO writer.** `ZipWriter` is a state machine that returns bytes. The caller decides where they go (a list, a file, a socket), so the same core serves memory, disk and network. `ZipFileWriter` is the thin file adapter.
- **File-backed reader.** The old reader needs the whole archive as one list (a 70 MB update package is 560 MB of Tigr ints). `ZipFile` reads the end record (the last 64 KiB at most), the ZIP64 locator and record, the central directory (capped at 64 MiB), then one entry at a time. This is the idea of `core/update/dmv_zipfile.tg` of DaoMaiViewPhone-Tigr, built on a platform-neutral file layer instead of `tigr-win32` (which is Windows only), with ZIP64, UTF-8 names, data descriptors and a streaming decoder added.
- **Streaming and bombs.** `EntryReader` feeds the inflater 16 KiB of compressed data at a time and caps the output at the size the directory declares, so a tiny deflate stream cannot expand past it. CRC-32, uncompressed size and compressed size are checked at the end; any mismatch raises ValueError. `Extractor.max_total` and `max_entries` check the declared sizes before anything is written.
- **Zip-slip.** Names are normalised lexically with both `/` and `\`. Absolute names, drive letters, NUL, and `..` that climb above the root are refused (ValueError when `strict`, listed in `skipped` otherwise); on Windows a `:` in a name is refused too. Only regular files and directories are created: symbolic links and special files are skipped, so a link cannot redirect a later write. The check cannot see a symbolic link that already exists inside the destination folder; extract into a fresh folder.
- **Formats.** Single-disk archives, methods 0 and 8, ZIP64 (end record, locator, entry extra), data descriptors (read from the directory; written 4 or 8 bytes wide), UTF-8 flag, extended timestamp (0x5455), Unix modes (made-by host 3), archives with data in front, archive and entry comments. Refused with ValueError: encryption, other methods, multi-disk archives.
- **ZIP64 on write.** Used when the format needs it (a file or the archive beyond 4 GiB, 65535 entries or more) and everywhere with `force_zip64`. A streaming entry cannot switch to ZIP64 after its header is out, so declare `large=True` in `begin_file` when it may reach 4 GiB; a normal entry that crosses the limit raises ValueError (the Rust crate's `large_file` rule). `add_path` decides from the file size.
- **Time.** Written as UTC DOS time (2 second steps, clamped to 1980..2107) plus the extended timestamp with the exact second; read from the extended timestamp when present.
- **Names as text.** Entry names are `str`; the 0.1 reader returns Latin-1 text for the same bytes. A name that is not UTF-8 and has no language flag is read as Latin-1.

## Origin

Written from the PKWARE ZIP APPNOTE 6.3.10 (https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT). Behaviour and edge cases were cross-checked against, and archives exchanged with:

- Go `archive/zip`, https://github.com/golang/go, Go 1.27.4, BSD-3-Clause.
- Rust `zip` crate (zip2), https://github.com/zip-rs/zip2, version 9.9.0, MIT.

No source code was copied; both notices are in `LICENSE-UPSTREAM`. `rc-zip` was not read. The reading rules (base offset for prefixed archives, ZIP64 fields in order, `enclosed_name`) follow those two references. This module is licensed MIT or Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).

## Tests

```sh
powershell -NoProfile -ExecutionPolicy Bypass -File tests/run_tests.ps1 -Daomai <path to daomai> [-NoLinux] [-NoRust]
```

Needs sibling checkouts of `tigr-deflate`, `tigr-checksums`, `tigr-bytesutil` (or installed copies), Go, Cargo (the Rust helper downloads the `zip` crate) and, for the Linux half, WSL Debian. It runs:

1. `tests/test_zip.tg`: 95 checks (time conversion, round trips in memory and on disk, streaming entries, UTF-8 names, ZIP64 with 70000 entries, corrupted and truncated archives, bad CRC, declared-size bombs, encryption, prefixed archives, zip-slip, extraction caps, file writer, ranged access).
2. Golden comparison with Go and Rust in both directions (`tests/golden/`): from one spec of 15 entries (stored and deflated, streamed and not, empty, random data, UTF-8 names, directory, symlink, 1 MB file) plus an archive of 70000 entries, Tigr writes a normal archive, a forced ZIP64 archive and the 70000-entry archive; Go and Rust list them (name, size, method, permissions, mtime, CRC-32 of the content read through their decoders) and the listing must equal Tigr's. Go and Rust write the same archives and Tigr's listing must equal theirs. 11 comparisons.
3. The same on Linux x64 (WSL Debian): 95 checks, the archives written by the Linux build are byte-identical to the Windows ones, and the Linux build reads the Go and Rust archives identically (11 more comparisons).

Result: `ALL PASSED (22 golden comparisons)`. Targets really run: windows-x64 and linux-x64 (native builds; the Rust helper ran on Windows). `tests/test_zip_reader.tg` (embedded fixtures, runs with `daomai run`) passes against the 0.1 reader; `tests/checked_zip.tg` needs a REFERENCE.txt from `tests/reference_zip.py` (Python) and was not run.

## Performance

Windows x64, `--release`, 8 MB of data, `tests/bench.tg` (MB/s of uncompressed data): in memory stored write 30, read 54; DEFLATE level 6 write 35 (text), read 17; on disk stored write 55, read 45, extract 69. Linux: not measured (the benchmark needs `time.monotonic`, which returns a float, and the Linux back end rejects floats).

## Breaking changes

None. `zip_reader` keeps every exported name of 0.1.2 and adds `extract_entry_checked` (bounded, validated extraction, the owner's work that was committed but not yet released). New in 0.2: `zip_writer`, `zip_file`, `zip_safe`, `zip_text`, `zip_sys`, `zip_sys_linux`. The dependency list changed: `tigr-base64` and `tigr-compression` are no longer needed, `tigr-deflate` is now 0.2.0 (it provides the encoder). The 0.1 reader still does not read ZIP64; use `open_bytes` from `zip_file` for that.

## Limits

No encryption, no BZIP2, LZMA, Zstandard or other methods, no multi-disk archives, no Unicode path extra field (0x7075), no sparse or in-place update of an existing archive, no file mode, owner or time restore on extraction. A ZIP64 offset at or above 4 GiB is written and read correctly by construction but was not exercised with a real 4 GiB file (no such file was made); forced ZIP64 entries, the ZIP64 end record and the 70000-entry count were tested with Go and Rust.