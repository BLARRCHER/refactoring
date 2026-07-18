# analysis

*(Русская версия: [README.ru.md](README.ru.md))*

A small **library + CLI** that parses, filters and pretty-prints application/system
logs. Log lines are parsed with a tiny hand-written **parser-combinator** engine (a
distant relative of [`nom`](https://docs.rs/nom)) into a strongly-typed data model,
then filtered by request id and/or by kind.

```
System::Error NetworkError "network interface is down" requestid=1
App::Journal   CreateUser {"user_id": "Alice", "authorized_capital": 5000,} requestid=3
```

## Layout

| Path | What it is |
|------|------------|
| [`src/parse.rs`](src/parse.rs) | Parser-combinator engine (`Parser`/`Parsable` traits, combinators) and the log data model |
| [`src/lib.rs`](src/lib.rs) | `ReadMode`, the `LogIterator`, and `read_log` — the public filtering API |
| [`src/main.rs`](src/main.rs) | CLI entry point (`cli` binary) |
| [`example.log`](example.log) | Sample log, same data as the in-crate tests |

## Build, test, run

```sh
# run all tests (-- --nocapture keeps println! output visible)
cargo test -- --nocapture

# run a single test
cargo test test_all -- --nocapture

# run the binary against a log file
cargo run example.log
```

## What was done (technical-debt cleanup)

This project was inherited as a rough prototype. The refactoring targeted a fixed list
of anti-patterns; each was fixed while keeping the test cases and the program's output
intact (the CLI still prints exactly the same data — verified with a byte-for-byte diff).

| # | Problem | Fix |
|---|---------|-----|
| 1 | Needless `clone()` instead of references | `Parser::parse` now takes/returns `&str` (`fn parse<'a>(&self, &'a str) -> Result<(&'a str, …)>`) instead of `String`; dropped every `.to_string()`/`.clone()`/`.into()` in the parsers, the `input.clone()` in `Alt`/`Permutation`, plus `args[1].clone()`/`file.clone()`/`refcell.clone()` |
| 2 | `Rc<RefCell<T>>` where references suffice | `read_log` takes an owned `R: Read`; `Rc`, `RefCell` and the `RefMutWrapper` are gone |
| 3 | Loops instead of iterators | `read_log`'s `for` loop and the inner request-id search became `.filter().filter().collect()` + `slice::contains` |
| 4 | Unnecessary `unsafe` | the `unsafe { transmute }` (and its whole borrow-juggling scaffold) was removed — `BufReader` owns `R` directly |
| 5 | Avoidable singleton | the `static LOG_LINE_PARSER` + `OnceLock` were dropped; `LogLineParser` is a plain value built once per iterator |
| 6 | Validation instead of tight types | `U32`→`NonZeroU32`, `I32`→`NonZeroI32`; the `if value == 0 { Err }` checks became `NonZeroU32::new(v).ok_or(())?`, and the tight types flow through the model (`count`, `authorized_capital`, `liquidity`, `request_id`) |
| 7 | Duplication instead of generics | the six `just_parse_*` wrappers collapsed into one `just_parse::<T: Parsable>` |
| 8 | Trait objects where generics suffice | `Box<dyn MyReader>` → generic `R: Read`; the `MyReader` trait was deleted |
| 9 | `if` chain instead of a single `match` | the `READ_MODE_*: u8` consts became `enum ReadMode`, and the `if/else if` chain became `match mode` |
| 10 | Enum variant that is kilobytes on the stack | `AppLogTraceKind::Connect(AuthData)` → `Connect(Box<AuthData>)` — the `[u8; 1024]` moved to the heap |
| 11 | Panic instead of returning an error | the `panic!("unknown mode")` is gone: an exhaustive `match` over `ReadMode` makes the invalid state unrepresentable |

Side effects of the cleanup:

* To let `just_parse` be a public generic, the `Parser`/`Parsable` traits and the
  parser combinators were made `pub`.
* Comments across the source were translated from Russian to English. (The one
  Russian *string literal* in `main.rs` is intentionally left as-is, because it is
  printed and changing it would alter the program's output.)

Deliberately left untouched, per the task's ground rules: the previous developer's
comments/markers and the unfinished bits (`Either`, `Status`, `all3`/`all4`, `quote`,
and the `WithdrawCash` → `DepositCash` mix-up in the journal parser).

## Verification

* `cargo test` → **16 passed** (test cases were adjusted to the new `NonZero*`/`Box` types)
* `cargo run example.log` → output identical to the pre-refactor version (checked with `diff`)
* The untested `Errors`/`Exchanges` modes and the `request_ids` filter were sanity-checked
  separately (`exchanges` = exactly the 6 journal operations, filter-by-`requestid=2` = 4 lines).
