use mitos_plugin::{PickerItem, PickerTone, Plugin, SyntaxMatch};

const LIMIT: usize = 200;
const MAX_FILES: usize = 1024;
const COMMENTS: &[&str] = &[
    "comment",
    "line_comment",
    "block_comment",
    "doc_comment",
    "documentation_comment",
    "html_comment",
    "comment_block",
    "comment_line",
];

fn task(index: usize, hit: SyntaxMatch) -> Option<PickerItem> {
    let tone = match hit.matched.as_str() {
        "TODO" => PickerTone::Info,
        "FIXME" => PickerTone::Error,
        "HACK" => PickerTone::Warning,
        _ => return None,
    };
    let message = hit.suffix.trim();
    let message = ["*/", "-->", "*)", "-}"]
        .iter()
        .find_map(|end| message.strip_suffix(end))
        .unwrap_or(message)
        .trim_start_matches([':', '-'])
        .trim();
    let message: String = message
        .chars()
        .take(160)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let label = if message.trim().is_empty() {
        "—"
    } else {
        message.trim()
    };
    Some(
        PickerItem::new(index.to_string(), label)
            .detail(hit.matched, tone)
            .location(hit.path, Some(hit.line)),
    )
}

fn setup(editor: &mut Plugin) {
    editor.command(
        "list",
        "Find TODO, FIXME and HACK comments in tracked files",
        |ctx, _| {
            let root = ctx.workspace_root()?;
            // Git selects tracked files cheaply. Only the syntax tree decides which
            // matches are comments, including comments that began on an earlier line.
            let output = ctx.process().run(&[
                "git",
                "-C",
                &root,
                "grep",
                "--no-color",
                "-l",
                "-z",
                "-I",
                "-w",
                "-E",
                "TODO|FIXME|HACK",
                "--",
                ".",
            ])?;
            const EMPTY: &str = "No TODO, FIXME or HACK comments found";
            match output.exit_code {
                Some(1) => return ctx.ui().message(EMPTY),
                Some(0) => {}
                _ => {
                    return Err(format!(
                        "git grep: {}",
                        output
                            .stderr
                            .lines()
                            .next()
                            .unwrap_or("open a Git workspace")
                    ));
                }
            }
            let paths: Vec<_> = output
                .stdout
                .split_terminator('\0')
                .filter(|path| {
                    !path.is_empty() && path.len() <= 256 && !path.contains(char::is_control)
                })
                .take(MAX_FILES + 1)
                .map(str::to_owned)
                .collect();
            let hits = ctx.syntax().search_files(
                &paths[..paths.len().min(MAX_FILES)],
                COMMENTS,
                r"\b(TODO|FIXME|HACK)\b",
            )?;
            let title = if hits.len() > LIMIT {
                "Tasks (first 200)"
            } else if paths.len() > MAX_FILES {
                "Tasks (first 1024 files)"
            } else {
                "Tasks"
            };
            let items: Vec<_> = hits
                .into_iter()
                .take(LIMIT)
                .enumerate()
                .filter_map(|(i, hit)| task(i, hit))
                .collect();
            if items.is_empty() {
                return ctx.ui().message(if paths.len() > MAX_FILES {
                    "No matching comments in the first 1024 candidate files"
                } else {
                    EMPTY
                });
            }
            ctx.ui().open_locations(title, &items, Some("comment"))
        },
    );
}
mitos_plugin::export!(setup);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_the_kind_without_losing_the_comment_or_target() {
        for (marker, suffix, message, tone) in [
            ("TODO", ": fix #25\t@sam", "fix #25 @sam", PickerTone::Info),
            (
                "FIXME",
                "(ana): handle π */",
                "(ana): handle π",
                PickerTone::Error,
            ),
            (
                "HACK",
                " - workaround -->",
                "workaround",
                PickerTone::Warning,
            ),
            ("TODO", "", "—", PickerTone::Info),
            ("TODO", ": -->", "—", PickerTone::Info),
        ] {
            let item = task(
                3,
                SyntaxMatch {
                    path: "a b.rs".into(),
                    line: 42,
                    matched: marker.into(),
                    suffix: suffix.into(),
                },
            )
            .unwrap();
            assert_eq!(item.label, message);
            assert_eq!(item.details[0].text, marker);
            assert_eq!(item.details[0].tone, tone);
            let target = item.location.unwrap();
            assert_eq!(target.path, "a b.rs");
            assert_eq!(target.line, Some(42));
        }
    }
}
