# Xiks BusyBox

Отдельный **WASM Component Model (`wasm32-wasip2`)** модуль-набор UNIX-подобных потоковых утилит для **Xiks** (`xiks-sdk` + `xiks-types`).

## Команды

| Команда | Алиасы | Флаги / Аргументы | Описание |
|---|---|---|---|
| `busybox` | `bb` | `--simple` | Интерактивный список всех утилит |
| `echo` | `print` | `[-e] [text...]` | Вывод текста или `stdin` (с `-e` для `\n`/`\t`) |
| `cat` | `nl` | `[-n] [text...]` | Проброс `stdin`/текста с опциональной нумерацией строк |
| `grep` | `filter`, `find` | `[-i] [-v] [-c] [-n] <pattern>` | Фильтрация строк по подстроке |
| `head` | `first` | `[-n count] [count]` | Первые `N` строк из `stdin` (по умолчанию 10) |
| `tail` | `last` | `[-n count] [count]` | Последние `N` строк из `stdin` (по умолчанию 10) |
| `sort` | — | `[-r] [-u]` | Сортировка строк (`-r` реверс, `-u` уникальные) |
| `uniq` | — | `[-c] [-i]` | Удаление соседних дубликатов (`-c` счётчик, `-i` без регистра) |
| `wc` | `lines`, `count` | `[-l] [-w] [-c]` | Подсчёт строк, слов и символов |
| `upper` | — | `[text...]` | Перевод текста в верхний регистр |
| `lower` | — | `[text...]` | Перевод текста в нижний регистр |
| `rev` | — | `[-l] [text...]` | Разворот символов в строках или порядка строк (`-l`) |
| `tr` | — | `[-d] <from> [to]` | Замена или удаление подстроки из `stdin` |

## Примеры пайпов в Xiks

```text
>mods | >grep core | >sort -u
>echo -e "b\na\na\nc" | >sort | >uniq -c | >head -n 3
>cat привет мир | >upper | >rev
```

## Сборка

```powershell
rustup target add wasm32-wasip2
cargo build --target wasm32-wasip2 --release
```

Готовый компонент: `target/wasm32-wasip2/release/busybox.wasm`.
Загрузка в Xiks: `.loadmod target/wasm32-wasip2/release/busybox.wasm` (или через URL Git-репозитория: `.loadmod https://github.com/...`).

## Лицензия

`MIT OR Apache-2.0`
