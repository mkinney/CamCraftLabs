# cl-check and offset-check read CamCraft's packed move cache (#533)

Date: 2026-12-13. Critical: a data format others depend on, and a new dependency.

- CamCraft writes a move cache of more than 5,000 moves as `operation.cache_gz` (the cache JSON, gzip, base64) in place of `operation.cache` (CamCraft #5574, `crates/app/src/project/cache_codec.rs`, main `04b481e25`). `cl-check` and `offset-check` read both, through one small crate, `camproj-cache`.
- A packed cache that cannot be read whole is an error: bad base64, bad gzip, bad JSON, more than 64 MiB unpacked (CamCraft's own cap), or both forms on one operation. It is never read as an empty path, which would pass an unchecked toolpath.
- New dependency of `camproj-cache`: `flate2` 1 (MIT OR Apache-2.0, pure-Rust back end by default), for gzip (RFC 1952). CamCraft already uses it. Base64 (RFC 4648) is a few lines of our own.
- `camcraft-audit` still does not read `cache_gz`; its checks that need the moves stay off for such an operation, as before.
