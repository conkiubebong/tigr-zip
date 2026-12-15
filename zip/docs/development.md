# Development

## Source

```mermaid
graph TD
    zip["zip (re-exports)"] --> reader[zip_reader]
    zip --> writer[zip_writer]
    zip --> safe[zip_safe]
    zip --> text[zip_text]
    file[zip_file] --> impl["zip/_file.tg"]
    impl --> writer
    impl --> safe
    impl --> text
    impl --> sys["zip_sys (Windows or Linux)"]
```

Design points:

- **Sans-IO writer.** `ZipWriter` returns bytes, so one core serves memory, disk and network. `ZipFileWriter` is a thin file adapter.
- **File-backed reader.** The in-memory reader needs the whole archive as one list of integers. `ZipFile` uses ranged reads instead. The idea comes from `core/update/dmv_zipfile.tg` of DaoMaiViewPhone-Tigr, built on a platform-neutral file layer.
- **Implementation in `zip/_file.tg`.** DaoMai looks for `zip_sys` next to the importing file first. Keeping the implementation in a folder without a `zip_sys.tg` lets a program supply its own.

File ownership and dependencies: [MODULE_MAP](../MODULE_MAP.md).

## Tests

```sh
powershell -NoProfile -ExecutionPolicy Bypass -File tests/run_tests.ps1 -Daomai <path to daomai> [-NoLinux] [-NoRust]
```

Needs sibling checkouts of `tigr_deflate`, `tigr_checksums` and `tigr_bytesutil`, Go and, for the Linux half, WSL. The Rust comparisons need Cargo (the Rust helper downloads the `zip` crate) and are skipped with a message without it.

The script runs:

1. `tests/test_zip.tg`: 95 checks (time conversion, round trips, streaming, UTF-8 names, ZIP64 with 70000 entries, damaged archives, size bombs, prefixed archives, zip-slip, extraction caps, file writer, ranged access).
2. `tests/test_package.tg`: the `zip` import.
3. Golden comparison with Go `archive/zip` and the Rust `zip` crate in both directions (`tests/golden/`).
4. The same on Linux x64 in WSL, including that the Linux build writes byte-identical archives.

Two tests are run by hand (add `--path` for the repository and the three dependencies):

```sh
daomai run tests/test_zip_reader.tg
python3 tests/reference_zip.py rows.txt
daomai run tests/checked_zip.tg rows.txt
```

## Benchmark

`tests/benchmarks/bench.tg` writes and reads 8 MB in memory and on disk and prints MB/s. Build it with `--release`; it creates `bench.zip` and `bench_out/` in the current folder.
