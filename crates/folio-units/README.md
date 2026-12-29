# evocaslab-folio-units

The translation-unit format of [folio](https://github.com/evocaslab/folio), imported as `folio_units`: read a unit file
(`i18n/<lang>/<doc>.yaml`, a list of `{id, src, text, state}`) and tell which translations are stale against their
English text. It is pure: it takes text and touches no file system. To use folio, install
[`evocaslab-folio`](https://crates.io/crates/evocaslab-folio).

```rust
let units = folio_units::parse_units("- {id: title, src: 185f8db32271, text: Привіт}\n")?;
assert!(units[0].is_current("Hello"));
```

Dual licensed under MIT or Apache-2.0, at your option.
