use std::collections::BTreeSet;
use xiks_sdk::{Context, SdkError, SdkResult, XiksPlugin, export_plugin};
use xiks_types::{
    ArgSpec, Capability, CapabilitySet, CommandInvocation, CommandSpec, FlagSpec, ListEntry,
    LocalizedText, ModuleManifest, ModuleSourceKind, PagedListView, RichBuilder, SecurityLevel,
    SecurityRule, UiView,
};

#[derive(Default)]
pub struct BusyBoxPlugin;

impl BusyBoxPlugin {
    fn applets() -> Vec<CommandSpec> {
        vec![
            CommandSpec::new(
                "busybox",
                LocalizedText::new("List BusyBox UNIX stream utilities")
                    .with("ru", "Список утилит BusyBox для текстовых потоков и пайпов"),
            )
            .with_aliases(["bb"]),
            CommandSpec::new(
                "echo",
                LocalizedText::new("Write arguments or stdin to stdout")
                    .with("ru", "Вывести текст или stdin в виртуальный stdout"),
            )
            .with_aliases(["print"])
            .with_usage("[-e] [text...]")
            .with_args([ArgSpec::optional(
                "text",
                LocalizedText::new("Text to emit").with("ru", "Текст для вывода"),
            )])
            .with_flags([FlagSpec::switch(
                "escape",
                Some('e'),
                LocalizedText::new("Interpret \\n and \\t escapes")
                    .with("ru", "Обрабатывать \\n и \\t"),
            )]),
            CommandSpec::new(
                "cat",
                LocalizedText::new("Forward stdin or arguments to stdout (optionally numbered)")
                    .with(
                        "ru",
                        "Передать stdin/аргументы в stdout (с опциональной нумерацией)",
                    ),
            )
            .with_aliases(["nl"])
            .with_usage("[-n] [text...]")
            .with_args([ArgSpec::optional(
                "text",
                LocalizedText::new("Optional text if not piped")
                    .with("ru", "Текст (если нет stdin)"),
            )])
            .with_flags([FlagSpec::switch(
                "number",
                Some('n'),
                LocalizedText::new("Number all output lines")
                    .with("ru", "Пронумеровать все строки"),
            )]),
            CommandSpec::new(
                "grep",
                LocalizedText::new("Filter lines from stdin matching a pattern")
                    .with("ru", "Фильтровать строки из stdin по подстроке"),
            )
            .with_aliases(["filter", "find"])
            .with_usage("[-i] [-v] [-c] [-n] <pattern>")
            .with_args([ArgSpec::required(
                "pattern",
                LocalizedText::new("Substring to search").with("ru", "Искомая подстрока"),
            )])
            .with_flags([
                FlagSpec::switch(
                    "ignore-case",
                    Some('i'),
                    LocalizedText::new("Case-insensitive match")
                        .with("ru", "Поиск без учёта регистра"),
                ),
                FlagSpec::switch(
                    "invert-match",
                    Some('v'),
                    LocalizedText::new("Select non-matching lines")
                        .with("ru", "Вывести строки БЕЗ совпадения"),
                ),
                FlagSpec::switch(
                    "count",
                    Some('c'),
                    LocalizedText::new("Print only matching line count")
                        .with("ru", "Вывести только количество совпадений"),
                ),
                FlagSpec::switch(
                    "line-number",
                    Some('n'),
                    LocalizedText::new("Prefix each match with its 1-based line number")
                        .with("ru", "Добавлять номер строки к совпадениям"),
                ),
            ]),
            CommandSpec::new(
                "head",
                LocalizedText::new("Keep the first N lines from stdin")
                    .with("ru", "Оставить первые N строк из stdin"),
            )
            .with_aliases(["first"])
            .with_usage("[-n count] [count]")
            .with_args([ArgSpec::optional(
                "count",
                LocalizedText::new("Line count (default 10)")
                    .with("ru", "Количество строк (по умолчанию 10)"),
            )])
            .with_flags([FlagSpec::option(
                "lines",
                Some('n'),
                LocalizedText::new("Number of leading lines to keep")
                    .with("ru", "Сколько первых строк оставить"),
            )]),
            CommandSpec::new(
                "tail",
                LocalizedText::new("Keep the last N lines from stdin")
                    .with("ru", "Оставить последние N строк из stdin"),
            )
            .with_aliases(["last"])
            .with_usage("[-n count] [count]")
            .with_args([ArgSpec::optional(
                "count",
                LocalizedText::new("Line count (default 10)")
                    .with("ru", "Количество строк (по умолчанию 10)"),
            )])
            .with_flags([FlagSpec::option(
                "lines",
                Some('n'),
                LocalizedText::new("Number of trailing lines to keep")
                    .with("ru", "Сколько последних строк оставить"),
            )]),
            CommandSpec::new(
                "sort",
                LocalizedText::new("Sort lines from stdin")
                    .with("ru", "Отсортировать строки из stdin"),
            )
            .with_usage("[-r] [-u]")
            .with_flags([
                FlagSpec::switch(
                    "reverse",
                    Some('r'),
                    LocalizedText::new("Reverse sort order")
                        .with("ru", "Сортировать в обратном порядке"),
                ),
                FlagSpec::switch(
                    "unique",
                    Some('u'),
                    LocalizedText::new("Keep unique lines only").with("ru", "Удалить дубликаты"),
                ),
            ]),
            CommandSpec::new(
                "uniq",
                LocalizedText::new("Filter adjacent duplicate lines from stdin")
                    .with("ru", "Убрать соседние дубликаты строк из stdin"),
            )
            .with_usage("[-c] [-i]")
            .with_flags([
                FlagSpec::switch(
                    "count",
                    Some('c'),
                    LocalizedText::new("Prefix lines with occurrence count")
                        .with("ru", "Показывать счётчик повторений"),
                ),
                FlagSpec::switch(
                    "ignore-case",
                    Some('i'),
                    LocalizedText::new("Compare lines case-insensitively")
                        .with("ru", "Сравнивать без учёта регистра"),
                ),
            ]),
            CommandSpec::new(
                "wc",
                LocalizedText::new("Count lines, words, and characters")
                    .with("ru", "Подсчитать строки, слова и символы"),
            )
            .with_aliases(["lines", "count"])
            .with_usage("[-l] [-w] [-c]")
            .with_flags([
                FlagSpec::switch(
                    "lines",
                    Some('l'),
                    LocalizedText::new("Print line count").with("ru", "Только строки"),
                ),
                FlagSpec::switch(
                    "words",
                    Some('w'),
                    LocalizedText::new("Print word count").with("ru", "Только слова"),
                ),
                FlagSpec::switch(
                    "chars",
                    Some('c'),
                    LocalizedText::new("Print character count").with("ru", "Только символы"),
                ),
            ]),
            CommandSpec::new(
                "upper",
                LocalizedText::new("Convert text to UPPERCASE")
                    .with("ru", "Перевести текст в ВЕРХНИЙ РЕГИСТР"),
            )
            .with_usage("[text...]"),
            CommandSpec::new(
                "lower",
                LocalizedText::new("Convert text to lowercase")
                    .with("ru", "Перевести текст в нижний регистр"),
            )
            .with_usage("[text...]"),
            CommandSpec::new(
                "rev",
                LocalizedText::new("Reverse characters per line or reverse line order (-l)")
                    .with("ru", "Развернуть символы в строках или порядок строк (-l)"),
            )
            .with_usage("[-l] [text...]")
            .with_flags([FlagSpec::switch(
                "lines",
                Some('l'),
                LocalizedText::new("Reverse line order instead of characters")
                    .with("ru", "Развернуть порядок строк"),
            )]),
            CommandSpec::new(
                "tr",
                LocalizedText::new("Replace or delete characters/substrings from stdin")
                    .with("ru", "Заменить или удалить подстроку во входном потоке"),
            )
            .with_usage("[-d] <from> [to]")
            .with_args([
                ArgSpec::required(
                    "from",
                    LocalizedText::new("Substring to find").with("ru", "Что заменить/удалить"),
                ),
                ArgSpec::optional(
                    "to",
                    LocalizedText::new("Replacement string").with("ru", "На что заменить"),
                ),
            ])
            .with_flags([FlagSpec::switch(
                "delete",
                Some('d'),
                LocalizedText::new("Delete occurrences of <from>")
                    .with("ru", "Удалить все вхождения <from>"),
            )]),
        ]
    }

    fn build_applets_view(inv: &CommandInvocation, lang: &str) -> UiView {
        let prefix = &inv.prefix_used;
        let is_ru = lang.starts_with("ru");
        let entries = Self::applets()
            .into_iter()
            .filter(|cmd| cmd.name != "busybox")
            .map(|cmd| {
                let usage = cmd
                    .usage
                    .as_deref()
                    .map(|u| format!(" {u}"))
                    .unwrap_or_default();
                ListEntry {
                    title: format!("{prefix}{}{usage}", cmd.name),
                    subtitle: Some(cmd.summary.resolve(lang).to_string()),
                    badge: Some("🔧".into()),
                    button: None,
                }
            })
            .collect();

        let header = RichBuilder::new()
            .text(if is_ru { "Пайпы: " } else { "Pipes: " })
            .code(&format!(
                "{prefix}mods | {prefix}grep ... | {prefix}head -n 5"
            ))
            .build();

        UiView::PagedList(PagedListView {
            title: if is_ru {
                "🧰 BusyBox • Текстовые утилиты".into()
            } else {
                "🧰 BusyBox • Stream Utilities".into()
            },
            header: Some(header),
            items: entries,
            page: 0,
            per_page: 10,
            extra_rows: Vec::new(),
            columns: 1,
        })
    }
}

impl XiksPlugin for BusyBoxPlugin {
    fn manifest(&self) -> ModuleManifest {
        let mut m = ModuleManifest::new("xiks.busybox", "BusyBox", env!("CARGO_PKG_VERSION"));
        m.author = "Xiks Team".into();
        m.category = "utilities".into();
        m.source_kind = ModuleSourceKind::Wasm;
        m.icon = Some("🧰".into());
        m.description = LocalizedText::new(
            "UNIX-inspired modular BusyBox toolkit for Xiks shell pipelines",
        )
        .with(
            "ru",
            "Отдельный WASM-модуль BusyBox с UNIX-утилитами (grep, head, tail, sort, wc...)",
        );
        m.capabilities = CapabilitySet::from_caps([
            Capability::InlineUi,
            Capability::TelegramSend,
            Capability::TelegramMutate,
        ]);
        m.commands = Self::applets()
            .into_iter()
            .map(|c| {
                c.with_security(SecurityRule {
                    level: SecurityLevel::Public,
                    ..Default::default()
                })
            })
            .collect();
        m
    }

    fn on_command(&self, ctx: &Context, inv: CommandInvocation) -> SdkResult<()> {
        match inv.command.as_str() {
            "busybox" => {
                let lang = ctx.core_info().language;
                let view = Self::build_applets_view(&inv, &lang);
                ctx.emit_view(&inv, &view)?;
            }
            "echo" => {
                let raw = if inv.args.is_empty() {
                    inv.stdin_text().unwrap_or_default().to_string()
                } else {
                    inv.args.join(" ")
                };
                let output = if inv.has_flag("escape") || inv.has_flag("e") {
                    raw.replace("\\n", "\n").replace("\\t", "\t")
                } else {
                    raw
                };
                ctx.stdout(&output);
            }
            "cat" => {
                let input = inv.input_or_raw_args();
                let numbered = inv.has_flag("number") || inv.has_flag("n");
                if numbered {
                    let out = input
                        .lines()
                        .enumerate()
                        .map(|(i, line)| format!("{:>3} │ {line}", i + 1))
                        .collect::<Vec<_>>()
                        .join("\n");
                    ctx.stdout(&out);
                } else {
                    ctx.stdout(input);
                }
            }
            "grep" => {
                let pattern = inv.args.first().ok_or_else(|| {
                    SdkError::message("usage: grep [-i] [-v] [-c] [-n] <pattern>")
                })?;
                let input = if inv.args.len() > 1 {
                    inv.args[1..].join("\n")
                } else {
                    inv.stdin_text().unwrap_or_default().to_string()
                };
                let out = run_grep(
                    &input,
                    pattern,
                    inv.has_flag("ignore-case") || inv.has_flag("i"),
                    inv.has_flag("invert-match") || inv.has_flag("v"),
                    inv.has_flag("count") || inv.has_flag("c"),
                    inv.has_flag("line-number") || inv.has_flag("n"),
                );
                ctx.stdout(&out);
            }
            "head" => {
                let n = parse_line_count(&inv, 10)?;
                let input = inv.stdin_text().unwrap_or_default();
                let out: Vec<&str> = input.lines().take(n).collect();
                ctx.stdout(&out.join("\n"));
            }
            "tail" => {
                let n = parse_line_count(&inv, 10)?;
                let input = inv.stdin_text().unwrap_or_default();
                let all: Vec<&str> = input.lines().collect();
                let start = all.len().saturating_sub(n);
                ctx.stdout(&all[start..].join("\n"));
            }
            "sort" => {
                let out = run_sort(
                    inv.input_or_raw_args(),
                    inv.has_flag("reverse") || inv.has_flag("r"),
                    inv.has_flag("unique") || inv.has_flag("u"),
                );
                ctx.stdout(&out);
            }
            "uniq" => {
                let out = run_uniq(
                    inv.input_or_raw_args(),
                    inv.has_flag("count") || inv.has_flag("c"),
                    inv.has_flag("ignore-case") || inv.has_flag("i"),
                );
                ctx.stdout(&out);
            }
            "wc" => {
                let input = inv.input_or_raw_args();
                let lines = input.lines().count();
                let words = input.split_whitespace().count();
                let chars = input.chars().count();
                let out = if inv.has_flag("lines") || inv.has_flag("l") {
                    lines.to_string()
                } else if inv.has_flag("words") || inv.has_flag("w") {
                    words.to_string()
                } else if inv.has_flag("chars") || inv.has_flag("c") {
                    chars.to_string()
                } else {
                    format!("lines: {lines}, words: {words}, chars: {chars}")
                };
                ctx.stdout(&out);
            }
            "upper" => {
                ctx.stdout(&inv.input_or_raw_args().to_uppercase());
            }
            "lower" => {
                ctx.stdout(&inv.input_or_raw_args().to_lowercase());
            }
            "rev" => {
                let input = inv.input_or_raw_args();
                let out = if inv.has_flag("lines") || inv.has_flag("l") {
                    input.lines().rev().collect::<Vec<_>>().join("\n")
                } else {
                    input
                        .lines()
                        .map(|line| line.chars().rev().collect::<String>())
                        .collect::<Vec<_>>()
                        .join("\n")
                };
                ctx.stdout(&out);
            }
            "tr" => {
                let from = inv
                    .args
                    .first()
                    .ok_or_else(|| SdkError::message("usage: tr [-d] <from> [to]"))?;
                let delete = inv.has_flag("delete") || inv.has_flag("d");
                let to = if delete {
                    ""
                } else {
                    inv.args.get(1).map(String::as_str).unwrap_or("")
                };
                let input = inv.stdin_text().unwrap_or_default();
                ctx.stdout(&input.replace(from.as_str(), to));
            }
            other => {
                return Err(SdkError::message(format!(
                    "unknown busybox applet: {other}"
                )));
            }
        }
        Ok(())
    }
}

fn parse_line_count(inv: &CommandInvocation, default: usize) -> SdkResult<usize> {
    if let Some(raw) = inv.flag_value("lines").or_else(|| inv.flag_value("n")) {
        return raw
            .parse::<usize>()
            .map_err(|_| SdkError::message(format!("invalid line count: {raw}")));
    }
    if let Some(first) = inv.args.first() {
        return first
            .parse::<usize>()
            .map_err(|_| SdkError::message(format!("invalid line count: {first}")));
    }
    Ok(default)
}

fn run_grep(
    input: &str,
    pattern: &str,
    ignore_case: bool,
    invert: bool,
    count_only: bool,
    line_numbers: bool,
) -> String {
    let needle = if ignore_case {
        pattern.to_lowercase()
    } else {
        pattern.to_string()
    };

    let matched: Vec<(usize, &str)> = input
        .lines()
        .enumerate()
        .filter(|(_, line)| {
            let hay = if ignore_case {
                line.to_lowercase()
            } else {
                (*line).to_string()
            };
            let found = hay.contains(&needle);
            if invert { !found } else { found }
        })
        .collect();

    if count_only {
        return matched.len().to_string();
    }

    matched
        .into_iter()
        .map(|(idx, line)| {
            if line_numbers {
                format!("{}: {line}", idx + 1)
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn run_sort(input: &str, reverse: bool, unique: bool) -> String {
    let mut lines: Vec<String> = input.lines().map(str::to_string).collect();
    if unique {
        let set: BTreeSet<String> = lines.into_iter().collect();
        lines = set.into_iter().collect();
    } else {
        lines.sort();
    }
    if reverse {
        lines.reverse();
    }
    lines.join("\n")
}

fn run_uniq(input: &str, with_count: bool, ignore_case: bool) -> String {
    let normalize = |s: &str| {
        if ignore_case {
            s.to_lowercase()
        } else {
            s.to_string()
        }
    };

    let mut groups: Vec<(String, usize)> = Vec::new();
    let mut last_key: Option<String> = None;

    for line in input.lines() {
        let key = normalize(line);
        if last_key.as_ref() == Some(&key)
            && let Some((_, count)) = groups.last_mut()
        {
            *count += 1;
        } else {
            last_key = Some(key);
            groups.push((line.to_string(), 1));
        }
    }

    groups
        .into_iter()
        .map(|(line, count)| {
            if with_count {
                format!("{count:>3} {line}")
            } else {
                line
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

export_plugin!(BusyBoxPlugin);
