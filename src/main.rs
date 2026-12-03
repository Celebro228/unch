use std::{
    env::var,
    fs::{create_dir_all, write},
    path::Path,
};

use freedesktop_desktop_entry::{Iter, default_paths, get_languages_from_env};

fn main() {
    let unch_path = var("HOME")
        .map(|home| home + "/.local/share/unch/")
        .unwrap_or_else(|_| "/usr/share/unch/".to_string());

    let terminal = var("TERM").unwrap_or_else(|_| "xterm-256color".to_string());
    let locales = get_languages_from_env();

    let entries = Iter::new(default_paths())
        .entries(Some(&locales))
        .collect::<Vec<_>>();

    if !Path::new(&unch_path).is_dir() {
        create_dir_all(&unch_path).unwrap();
    }

    for entry in entries {
        if let Some(exec) = entry.exec() {
            let name = entry.name(&locales).unwrap().to_string();
            let exec = if entry.terminal() {
                format!("{} {} & disown", &terminal, exec)
            } else {
                format!("{} & disown", exec)
            };
            let path = unch_path.clone() + &name;
            write(path, exec).unwrap()
        }
    }
}
