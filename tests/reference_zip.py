"""Generate owned stored and DEFLATE ZIP fixtures using Python zipfile."""

import io
from pathlib import Path
import struct
import sys
import zipfile


class Unseekable(io.BytesIO):
    def seek(self, *args):
        raise io.UnsupportedOperation("stream")


def build(entries, stream=False):
    output = Unseekable() if stream else io.BytesIO()
    with zipfile.ZipFile(output, "w", allowZip64=False) as archive:
        for name, data, method in entries:
            info = zipfile.ZipInfo(name, (2026, 1, 1, 0, 0, 0))
            info.compress_type = method
            archive.writestr(info, data)
        archive.comment = b"owned ZIP fixture"
    return output.getvalue()


def rewrite(data, start, value):
    return data[:start] + value + data[start + len(value):]


def central(data):
    end = data.rindex(b"PK\x05\x06")
    return struct.unpack_from("<I", data, end + 16)[0]


def payload_start(data):
    name, extra = struct.unpack_from("<HH", data, 26)
    return 30 + name + extra


def main(path):
    binary = bytes(range(256)) * 4
    method0, method8 = zipfile.ZIP_STORED, zipfile.ZIP_DEFLATED
    common = build([("stored.bin", binary, method0), ("raw.bin", binary, method8),
                    ("empty.bin", b"", method8), ("utf8.txt", "Tigr 🐯".encode(), method8)])
    stream = build([("stream.bin", binary, method8)], stream=True)
    offset = central(stream)
    assert stream[offset - 16:offset - 12] == b"PK\x07\x08"
    unsigned = stream[:offset - 16] + stream[offset - 12:]
    adjusted_end = unsigned.rindex(b"PK\x05\x06")
    unsigned = rewrite(unsigned, adjusted_end + 16, struct.pack("<I", offset - 4))
    valid = [
        ("stored", common, "stored.bin"),
        ("binary", common, "raw.bin"),
        ("empty", common, "empty.bin"),
        ("unicode_payload", common, "utf8.txt"),
        ("descriptor", stream, "stream.bin"),
        ("unsigned_descriptor", unsigned, "stream.bin"),
    ]
    rows = []
    for label, data, name in valid:
        with zipfile.ZipFile(io.BytesIO(data)) as archive:
            rows.append((label, data.hex(), name, archive.read(name).hex()))

    stored = build([("stored.bin", binary, method0)])
    deflated = build([("raw.bin", binary, method8)])
    cd = central(deflated)
    tail = deflated[:cd] + b"\0" + deflated[cd:]
    tail_eocd = tail.rindex(b"PK\x05\x06")
    sized = struct.pack("<I", struct.unpack_from("<I", deflated, 18)[0] + 1)
    tail = rewrite(rewrite(rewrite(tail, 18, sized), cd + 21, sized), tail_eocd + 16, struct.pack("<I", cd + 1))
    required_rejections = [
        ("missing", stored, "missing.bin"),
        ("truncated_archive", stored[:-5], "stored.bin"),
        ("local_name", rewrite(stored, 30, b"x"), "stored.bin"),
        ("stored_crc", rewrite(stored, payload_start(stored), b"\xff"), "stored.bin"),
        ("bounds", rewrite(deflated, 18, b"\xff\xff\xff\x7f"), "raw.bin"),
        ("lying_size", rewrite(rewrite(deflated, 22, b"\x01\x00\x00\x00"),
                               cd + 24, b"\x01\x00\x00\x00"), "raw.bin"),
        ("trailing_deflate", tail, "raw.bin"),
        ("bad_descriptor", rewrite(stream, offset - 12, b"\0\0\0\0"), "stream.bin"),
        ("encrypted_flag", rewrite(rewrite(deflated, 6, b"\x01\x00"), cd + 8, b"\x01\x00"), "raw.bin"),
        ("directory_bounds", rewrite(stored, central(stored) + 28, b"\xff\xff"), "stored.bin"),
    ]
    for label, data, name in required_rejections:
        rows.append((label, data.hex(), name, "!"))
    path.write_text("".join("|".join(row) + "\n" for row in rows), encoding="ascii")
    print("Python zipfile verified 6 valid entries. Generated 10 separate rejection cases.")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
