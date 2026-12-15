// Golden helper for tigr_zip: writes archives with Go's archive/zip and lists archives.
//
//	zip_golden write SPEC OUTDIR   writes go-std.zip and go-many.zip (+ .expected listings)
//	zip_golden list ARCHIVE OUT    writes the canonical listing of a .zip
//
// Listing line: kind(f d l) name size method perm(octal) mtime crc32, tab separated, LF.
package main

import (
	"archive/zip"
	"bufio"
	"fmt"
	"hash/crc32"
	"io"
	"os"
	"strconv"
	"strings"
	"time"
)

type row struct {
	writers, kind, name, extra string
	perm, mtime, method, stream, length, seed int64
}

func check(err error) {
	if err != nil {
		fmt.Fprintln(os.Stderr, "error:", err)
		os.Exit(1)
	}
}

func readSpec(path string) []row {
	f, err := os.Open(path)
	check(err)
	defer f.Close()
	var rows []row
	sc := bufio.NewScanner(f)
	for sc.Scan() {
		line := sc.Text()
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		p := strings.Split(line, "\t")
		num := func(s string, base int) int64 {
			v, err := strconv.ParseInt(s, base, 64)
			check(err)
			return v
		}
		r := row{writers: p[0], kind: p[1], name: p[2], perm: num(p[3], 8), mtime: num(p[4], 10), method: num(p[5], 10), stream: num(p[6], 10)}
		if r.kind == "l" {
			r.extra = p[7] // link target
		} else {
			r.length = num(p[7], 10)
			r.seed = num(p[8], 10)
		}
		rows = append(rows, r)
	}
	return rows
}

// body must stay identical in the Tigr, Go and Rust helpers.
func body(length, seed int64) []byte {
	b := make([]byte, length)
	if seed >= 100 {
		x := uint32(seed)
		for i := range b {
			x = x*1103515245 + 12345
			b[i] = byte(x >> 16)
		}
		return b
	}
	for i := int64(0); i < length; i++ {
		b[i] = byte((seed*131 + i*7 + (i>>8)*13) & 255)
	}
	return b
}

func line(kind, name string, size uint64, method uint16, perm uint32, mtime int64, crc uint32) string {
	return fmt.Sprintf("%s\t%s\t%d\t%d\t%o\t%d\t%08x\n", kind, name, size, method, perm, mtime, crc)
}

func listFile(path string) string {
	zr, err := zip.OpenReader(path)
	check(err)
	defer zr.Close()
	var sb strings.Builder
	for _, f := range zr.File {
		h := crc32.NewIEEE()
		if !f.Mode().IsDir() {
			rc, err := f.Open()
			check(err)
			_, err = io.Copy(h, rc)
			check(err)
			check(rc.Close())
		}
		kind := "f"
		if f.Mode().IsDir() {
			kind = "d"
		} else if f.Mode()&os.ModeSymlink != 0 {
			kind = "l"
		}
		sb.WriteString(line(kind, f.Name, f.UncompressedSize64, f.Method, uint32(f.Mode().Perm()), f.Modified.Unix(), h.Sum32()))
	}
	return sb.String()
}

func writeStd(rows []row, path string) {
	out, err := os.Create(path)
	check(err)
	zw := zip.NewWriter(out)
	var expected strings.Builder
	for _, r := range rows {
		if !strings.Contains(r.writers, "g") {
			continue
		}
		fh := &zip.FileHeader{Name: r.name, Method: uint16(r.method), Modified: time.Unix(r.mtime, 0).UTC()}
		var data []byte
		kind := "f"
		switch r.kind {
		case "d":
			kind = "d"
			fh.Method = zip.Store
			fh.SetMode(os.ModeDir | os.FileMode(r.perm))
		case "l":
			kind = "l"
			fh.Method = zip.Store
			fh.SetMode(os.ModeSymlink | os.FileMode(r.perm))
			data = []byte(r.extra)
		default:
			fh.SetMode(os.FileMode(r.perm))
			data = body(r.length, r.seed)
		}
		w, err := zw.CreateHeader(fh)
		check(err)
		if len(data) > 0 {
			_, err = w.Write(data)
			check(err)
		}
		expected.WriteString(line(kind, r.name, uint64(len(data)), fh.Method, uint32(r.perm), r.mtime, crc32.ChecksumIEEE(data)))
	}
	check(zw.Close())
	check(out.Close())
	check(os.WriteFile(path+".expected", []byte(expected.String()), 0o644))
}

func writeMany(path string) {
	out, err := os.Create(path)
	check(err)
	zw := zip.NewWriter(out)
	var expected strings.Builder
	for i := 0; i < 70000; i++ {
		name := fmt.Sprintf("m/%05d", i)
		fh := &zip.FileHeader{Name: name, Method: zip.Store, Modified: time.Unix(1700000000, 0).UTC()}
		fh.SetMode(0o644)
		_, err := zw.CreateHeader(fh)
		check(err)
		expected.WriteString(line("f", name, 0, 0, 0o644, 1700000000, 0))
	}
	check(zw.Close())
	check(out.Close())
	check(os.WriteFile(path+".expected", []byte(expected.String()), 0o644))
}

func main() {
	if len(os.Args) < 4 {
		fmt.Fprintln(os.Stderr, "usage: zip_golden write SPEC OUTDIR | list ARCHIVE OUT")
		os.Exit(2)
	}
	switch os.Args[1] {
	case "write":
		rows := readSpec(os.Args[2])
		writeStd(rows, os.Args[3]+"/go-std.zip")
		writeMany(os.Args[3] + "/go-many.zip")
	case "list":
		check(os.WriteFile(os.Args[3], []byte(listFile(os.Args[2])), 0o644))
	default:
		fmt.Fprintln(os.Stderr, "unknown command")
		os.Exit(2)
	}
}
