# Origin

Written from the PKWARE ZIP APPNOTE 6.3.10 (<https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT>). Behaviour and edge cases were cross-checked against, and archives exchanged with:

- Go `archive/zip` (<https://github.com/golang/go>), Go 1.27.4, BSD-3-Clause.
- Rust `zip` crate, zip2 (<https://github.com/zip-rs/zip2>), version 9.9.0, MIT.

No source code was copied. Both notices are in [LICENSE-UPSTREAM](../LICENSE-UPSTREAM). The reading rules (base offset for prefixed archives, the order of ZIP64 fields, `enclosed_name`) follow those two references.

This module is licensed MIT ([LICENSE-MIT](../LICENSE-MIT)) or Apache-2.0 ([LICENSE-APACHE](../LICENSE-APACHE)).
