# SigmaOS-pkgfile-speedup

SigmaOS pkgfile-speedup component - pacman package file lookup speedup service.

## Features

- Package file indexing and caching
- File pattern search across packages
- Reverse lookup: find packages that own a file
- Cache management (add, remove, update, clear)
- JSON persistence at `$XDG_STATE_HOME/sigmaos/pkgfile-speedup.json`
- Configurable cache max age and entries

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## CLI Usage

```sh
sigmaos-pkgfile-speedup add <package> <version> [files...]
sigmaos-pkgfile-speedup remove <package>
sigmaos-pkgfile-speedup search <pattern>
sigmaos-pkgfile-speedup find <file>
sigmaos-pkgfile-speedup update
sigmaos-pkgfile-speedup clear
sigmaos-pkgfile-speedup list
sigmaos-pkgfile-speedup save
sigmaos-pkgfile-speedup load
```

## License

GPL-3.0-or-later
