// Golden helper for tigr_zip: writes archives with the Rust zip crate and lists archives.
//
//   zip_golden write SPEC OUTDIR   writes rust-std.zip, rust-zip64.zip and rust-many.zip (+ .expected listings)
//   zip_golden list ARCHIVE OUT    writes the canonical listing of a .zip
//
// Listing line: kind(f d l) name size method perm(octal) mtime crc32, tab separated, LF.
use std::fs::File;
use std::io::{Read, Write};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, System, ZipArchive, ZipWriter};

struct Row {
    writers: String,
    kind: String,
    name: String,
    extra: String,
    perm: u32,
    mtime: i64,
    method: u16,
    length: usize,
    seed: i64,
}

fn read_spec(path: &str) -> Vec<Row> {
    let text = std::fs::read_to_string(path).unwrap();
    let mut rows = Vec::new();
    for line in text.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let p: Vec<&str> = line.split('\t').collect();
        let mut r = Row {
            writers: p[0].to_string(),
            kind: p[1].to_string(),
            name: p[2].to_string(),
            extra: String::new(),
            perm: u32::from_str_radix(p[3], 8).unwrap(),
            mtime: p[4].parse().unwrap(),
            method: p[5].parse().unwrap(),
            length: 0,
            seed: 0,
        };
        if r.kind == "l" {
            r.extra = p[7].to_string();
        } else {
            r.length = p[7].parse().unwrap();
            r.seed = p[8].parse().unwrap();
        }
        rows.push(r);
    }
    rows
}

// must stay identical in the Tigr, Go and Rust helpers
fn body(length: usize, seed: i64) -> Vec<u8> {
    let mut b = vec![0u8; length];
    if seed >= 100 {
        let mut x = seed as u32;
        for v in b.iter_mut() {
            x = x.wrapping_mul(1103515245).wrapping_add(12345);
            *v = (x >> 16) as u8;
        }
        return b;
    }
    for i in 0..length as i64 {
        b[i as usize] = ((seed * 131 + i * 7 + (i >> 8) * 13) & 255) as u8;
    }
    b
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn civil_from_unix(t: i64) -> (u16, u8, u8, u8, u8, u8) {
    let days = t.div_euclid(86400);
    let rest = t.rem_euclid(86400);
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mut y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    if m <= 2 {
        y += 1;
    }
    (y as u16, m as u8, d as u8, (rest / 3600) as u8, ((rest % 3600) / 60) as u8, (rest % 60) as u8)
}

fn line(kind: &str, name: &str, size: u64, method: u16, perm: u32, mtime: i64, crc: u32) -> String {
    format!("{}\t{}\t{}\t{}\t{:o}\t{}\t{:08x}\n", kind, name, size, method, perm, mtime, crc)
}

fn method_code(m: CompressionMethod) -> u16 {
    if m == CompressionMethod::Stored {
        0
    } else if m == CompressionMethod::Deflated {
        8
    } else {
        999
    }
}

fn list_file(path: &str) -> String {
    let mut za = ZipArchive::new(File::open(path).unwrap()).unwrap();
    let mut out = String::new();
    for i in 0..za.len() {
        let mut f = za.by_index(i).unwrap();
        let name = f.name().unwrap().to_string();
        let mode = f.unix_mode().unwrap_or(0);
        let kind = if f.is_dir() {
            "d"
        } else if f.is_symlink() {
            "l"
        } else {
            "f"
        };
        let mut hasher = crc32fast::Hasher::new();
        let mut buf = Vec::new();
        f.read_to_end(&mut buf).unwrap();
        hasher.update(&buf);
        let dt = f.last_modified().unwrap();
        let mtime = days_from_civil(dt.year() as i64, dt.month() as i64, dt.day() as i64) * 86400
            + dt.hour() as i64 * 3600
            + dt.minute() as i64 * 60
            + dt.second() as i64;
        out.push_str(&line(kind, &name, f.size(), method_code(f.compression()), mode & 0o777, mtime, hasher.finalize()));
    }
    out
}

fn options(r: &Row, large: bool) -> SimpleFileOptions {
    let (y, mo, d, h, mi, s) = civil_from_unix(r.mtime);
    let m = if r.method == 8 { CompressionMethod::Deflated } else { CompressionMethod::Stored };
    SimpleFileOptions::default()
        .compression_method(m)
        .system(System::Unix)
        .unix_permissions(r.perm)
        .large_file(large)
        .last_modified_time(DateTime::from_date_and_time(y, mo, d, h, mi, s).unwrap())
}

fn write_std(rows: &[Row], path: &str, large: bool) {
    let mut zw = ZipWriter::new(File::create(path).unwrap());
    let mut expected = String::new();
    for r in rows.iter().filter(|r| r.writers.contains('r')) {
        let opts = options(r, large);
        match r.kind.as_str() {
            "d" => {
                zw.add_directory(r.name.as_str(), opts.compression_method(CompressionMethod::Stored)).unwrap();
                expected.push_str(&line("d", &r.name, 0, 0, r.perm, r.mtime, 0));
            }
            "l" => {
                zw.add_symlink(r.name.as_str(), r.extra.as_str(), opts.compression_method(CompressionMethod::Stored)).unwrap();
                expected.push_str(&line("l", &r.name, r.extra.len() as u64, 0, r.perm, r.mtime, crc32fast::hash(r.extra.as_bytes())));
            }
            _ => {
                let data = body(r.length, r.seed);
                zw.start_file(r.name.as_str(), opts).unwrap();
                zw.write_all(&data).unwrap();
                expected.push_str(&line("f", &r.name, data.len() as u64, r.method, r.perm, r.mtime, crc32fast::hash(&data)));
            }
        }
    }
    zw.finish().unwrap();
    std::fs::write(format!("{}.expected", path), expected).unwrap();
}

fn write_many(path: &str) {
    let mut zw = ZipWriter::new(File::create(path).unwrap());
    let mut expected = String::new();
    let (y, mo, d, h, mi, s) = civil_from_unix(1700000000);
    for i in 0..70000 {
        let name = format!("m/{:05}", i);
        let opts = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Stored)
            .system(System::Unix)
            .unix_permissions(0o644)
            .last_modified_time(DateTime::from_date_and_time(y, mo, d, h, mi, s).unwrap());
        zw.start_file(name.as_str(), opts).unwrap();
        expected.push_str(&line("f", &name, 0, 0, 0o644, 1700000000, 0));
    }
    zw.finish().unwrap();
    std::fs::write(format!("{}.expected", path), expected).unwrap();
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 4 {
        eprintln!("usage: zip_golden write SPEC OUTDIR | list ARCHIVE OUT");
        std::process::exit(2);
    }
    match a[1].as_str() {
        "write" => {
            let rows = read_spec(&a[2]);
            write_std(&rows, &format!("{}/rust-std.zip", a[3]), false);
            write_std(&rows, &format!("{}/rust-zip64.zip", a[3]), true);
            write_many(&format!("{}/rust-many.zip", a[3]));
        }
        "list" => std::fs::write(&a[3], list_file(&a[2])).unwrap(),
        _ => {
            eprintln!("unknown command");
            std::process::exit(2);
        }
    }
}
