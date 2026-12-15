# Composite

A small page that includes two fragments sharing one font.

## 1. What it is

The fixture for folio's `include` block.

Why it inlines them: D-1.

## 2. What it checks

{.filter .sort}
| Check | Family | Severity | Limit |
| ----- | ------ | -------- | ----: |
| Missing anchor | links | High | 9 |
| Network address | links | High | 10 |
| Stale output | build | High | 1 |
| Font weight | brand | Low | 400 |
| Size budget | build | Low | 25 |
| Low contrast | brand | High | 4 |

{.filter .sort}
- Works from a file
- Prints in full
- Needs no network

Run it:

```bash
folio build --check fixtures/composite   # a long line to wrap on a phone, a long line to wrap on a phone
```
