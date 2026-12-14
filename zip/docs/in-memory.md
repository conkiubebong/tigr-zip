# In-memory reader

`zip_reader` works on a `list[int]` of bytes and calls no operating system function, so it also runs with `daomai run`. It does not read ZIP64; use `open_bytes` from [`zip_file`](reading.md) for that.

```tigr
from zip_reader import list_entries, extract_entry_checked, extract_entry
from zip_writer import build_zip

def main() -> None:
    data: list[int] = build_zip(["a.txt"], [[104, 105]], 8, 1700000000)
    entries = list_entries(data)
    for e in entries:
        print(e.name, e.method, e.uncomp_size)
    print(extract_entry_checked(data, "a.txt", 1024))    # [104, 105]
    print(extract_entry(data, entries, "missing"))       # []

main()
```

## Choosing a call

| Call | Checks | On a problem |
|---|---|---|
| `extract_entry_checked(data, name, max_output)` | whole directory, local header, data descriptor, size cap, CRC | `ValueError` |
| `extract_entry(data, entries, name)` | DEFLATE size and CRC; stored data is returned unchecked | missing or unsupported: empty list; damaged DEFLATE: `ValueError` |

Use `extract_entry_checked` for untrusted input. It refuses a byte outside 0 to 255, ZIP64 entries, encryption, methods other than 0 and 8, and flags other than the DEFLATE speed hints, data descriptor and UTF-8 bits.

## Other names

| Name | Purpose |
|---|---|
| `list_entries(data)` | central directory records without strict validation |
| `find_entry_index(entries, name)` | first index or -1 |
| `verify_stored_crc(data, entries, name)` | checks a stored entry against the directory |
| `extract_raw(data, local_offset, comp_size)` | the raw payload, empty for a bad range |
| `find_eocd(data)`, `parse_eocd(data, offset)` | end record offset (or -1) and its fields (`EocdInfo`) |
| `ZipEntry` | `name`, `method`, `comp_size`, `uncomp_size`, `crc32`, `local_offset`, `flags`, `data_limit` |
| `list_entries_hex(hex)`, `extract_entry_hex(hex, name)` | the same over hexadecimal text |
| `u16le`, `u32le`, `match_sig`, `bytes_to_ascii`, `ascii_str_to_bytes`, `compute_crc32` | small byte helpers |
| `wrap_as_gzip(raw, crc32, size)` | gzip envelope, kept for older callers |

Names are returned one character per byte (Latin-1). `zip_file` decodes UTF-8 instead.
