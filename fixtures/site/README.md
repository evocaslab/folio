# Folio Site

A small docs site built from one README.

## Install

Build the tool once, then run it on a folder:

```bash
cargo install --path crates/folio
## a comment line, not a heading
folio --version
```

## Build

One command writes the whole site:

```bash
folio build docs --site public
```

Check it before you publish:

```bash
folio check docs --site public
```

## Options

| Option | Type | Default |
|:-------|:----:|--------:|
| `--site` | folder | none |
| `--check` | flag | off |
