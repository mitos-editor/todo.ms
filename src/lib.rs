use mitos_plugin::{PickerAction, PickerItem, Plugin};

fn setup(editor: &mut Plugin) {
    editor.command(
        "list",
        "Find TODO, FIXME and HACK in tracked files",
        |ctx, _| {
            let root = ctx.workspace_root()?;
            let output = ctx.process().run(&[
                "git",
                "-C",
                &root,
                "grep",
                "--no-color",
                "-n",
                "-z",
                "-I",
                "-w",
                "-E",
                "TODO|FIXME|HACK",
                "--",
                ".",
            ])?;
            match output.exit_code {
                Some(1) => return ctx.ui().message("No TODO, FIXME or HACK markers found"),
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
            let rows: Vec<_> = output
                .stdout
                .lines()
                .filter_map(|row| {
                    let (path, rest) = row.split_once('\0')?;
                    let (line, text) = rest.split_once('\0')?;
                    if path.contains(char::is_control) || path.len() > 256 {
                        return None;
                    }
                    let line = line.parse().ok()?;
                    let location = format!("{path}:{line}");
                    let label: String = text
                        .trim()
                        .chars()
                        .filter(|c| !c.is_control())
                        .take(120)
                        .collect();
                    Some((
                        PickerItem::new(&location, format!("{label}  {location}"))
                            .location(path, Some(line)),
                        PickerAction::open_file(path, Some(line)),
                    ))
                })
                .take(201)
                .collect();
            if rows.is_empty() {
                return Err("No readable matches in Git output".into());
            }
            let title = if rows.len() > 200 {
                "Tasks (first 200)"
            } else {
                "Tasks"
            };
            ctx.ui().pick(title, rows.into_iter().take(200))
        },
    );
}
mitos_plugin::export!(setup);
