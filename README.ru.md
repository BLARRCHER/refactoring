# analysis

*(English version: [README.md](README.md))*

Небольшая **библиотека + CLI**, которая парсит, фильтрует и печатает логи приложения
и системы. Строки логов разбираются крошечным самописным движком
**парсер-комбинаторов** (дальний родственник [`nom`](https://docs.rs/nom)) в строго
типизированную модель данных, после чего фильтруются по `request_id` и/или по виду.

```
System::Error NetworkError "network interface is down" requestid=1
App::Journal   CreateUser {"user_id": "Alice", "authorized_capital": 5000,} requestid=3
```

## Структура

| Путь | Что это |
|------|---------|
| [`src/parse.rs`](src/parse.rs) | Движок парсер-комбинаторов (трейты `Parser`/`Parsable`, комбинаторы) и модель данных логов |
| [`src/lib.rs`](src/lib.rs) | `ReadMode`, `LogIterator` и `read_log` - публичный API фильтрации |
| [`src/main.rs`](src/main.rs) | Точка входа CLI (бинарь `cli`) |
| [`example.log`](example.log) | Пример лога, те же данные, что и в тестах крейта |

## Сборка, тесты, запуск

```sh
# все тесты (-- --nocapture не прячет вывод println!)
cargo test -- --nocapture

# конкретный тест
cargo test test_all -- --nocapture

# запуск бинарника на файле логов
cargo run example.log
```

## Что было сделано (уменьшение технического долга)

Проект достался как черновой прототип. В таблице ниже - все правки.

| # | Проблема | Исправление |
|---|----------|-------------|
| 1 | Лишние `clone()` вместо ссылок | `Parser::parse` теперь принимает/возвращает `&str` (`fn parse<'a>(&self, &'a str) -> Result<(&'a str, …)>`) вместо `String`; убраны все `.to_string()`/`.clone()`/`.into()` в парсерах, `input.clone()` в `Alt`/`Permutation`, а также `args[1].clone()`/`file.clone()`/`refcell.clone()` |
| 2 | `Rc<RefCell<T>>` там, где хватает ссылок | `read_log` принимает `R: Read` по значению; `Rc`, `RefCell` и `RefMutWrapper` удалены |
| 3 | Циклы вместо итераторов | `for`-цикл в `read_log` и внутренний поиск по `request_id` стали `.filter().filter().collect()` + `slice::contains` |
| 4 | Ненужный `unsafe` | `unsafe { transmute }` (и вся обвязка с ручным заимствованием) удалён - `BufReader` владеет `R` напрямую |
| 5 | Синглтон, без которого можно обойтись | убраны `static LOG_LINE_PARSER` + `OnceLock`; `LogLineParser` - обычное значение, собираемое один раз на итератор |
| 6 | Валидация вместо tight-типов | `U32`→`NonZeroU32`, `I32`→`NonZeroI32`; проверки `if value == 0 { Err }` заменены на `NonZeroU32::new(v).ok_or(())?`, tight-типы протянуты в модель (`count`, `authorized_capital`, `liquidity`, `request_id`) |
| 7 | Дублирование вместо дженериков | шесть обёрток `just_parse_*` свёрнуты в одну `just_parse::<T: Parsable>` |
| 8 | Трейт-объекты там, где хватает дженериков | `Box<dyn MyReader>` → дженерик `R: Read`; трейт `MyReader` удалён |
| 9 | Цепочка `if` вместо одного `match` | константы `READ_MODE_*: u8` стали `enum ReadMode`, а цепочка `if/else if` - `match mode` |
| 10 | Enum с вариантом в килобайты на стэке | `AppLogTraceKind::Connect(AuthData)` → `Connect(Box<AuthData>)` - `[u8; 1024]` уехал в кучу |
| 11 | Паника вместо возврата ошибки | `panic!("unknown mode")` исчез: исчерпывающий `match` по `ReadMode` делает невалидное состояние непредставимым |
| 12 | `WithdrawCash` парсился как `DepositCash` (copy-paste баг) | парсер журнала теперь строит `WithdrawCash`; покрыто новым кейсом в `test_log_kind` |
| 13 | `AuthData` молча забивался нулями при неверной длине | новый fallible-комбинатор `map_res` возвращает ошибку парсинга вместо `try_into().unwrap_or([0; 1024])`; покрыто `test_map_res` + `test_authdata` |
| 14 | CLI паниковал на плохом вводе (нет `args[1]`, нет файла) | `main` возвращает `Result` и падает аккуратно с сообщением об использовании/ошибке; покрыто [`tests/cli.rs`](tests/cli.rs) |

* Чтобы `just_parse` стал публичным дженериком, трейты `Parser`/`Parsable` и комбинаторы
  парсеров вынесены в `pub`.

## Проверка

* `cargo test` → **17 unit-тестов + 1 интеграционный тест CLI проходят** (тест-кейсы
  поправлены на новые типы `NonZero*`/`Box`)
* `cargo run example.log` → вывод распарсенных логов идентичен версии до рефакторинга
  (проверено `diff`; отличается лишь печатаемый путь рабочего каталога)
* Непокрытые тестами режимы `Errors`/`Exchanges` и фильтр по `request_ids` отдельно
  проверены на вменяемость (`exchanges` = ровно 6 журнальных операций, фильтр по
  `requestid=2` = 4 строки).
