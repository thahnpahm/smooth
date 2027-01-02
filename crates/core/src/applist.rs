//! All apps in Start: under letters, in the folders the Start menu of Windows has them in, and which letters there are.
use crate::search::fold;
use std::collections::{BTreeSet, HashMap};

#[derive(Clone, Debug, PartialEq)]
pub enum Row {
    Letter(char),
    Folder {
        name: String,
        count: usize,
        open: bool,
    },
    /// The place in the list that was given, and whether it is shown inside a folder.
    App {
        at: usize,
        inside: bool,
    },
}

/// `#` in front for digits and signs, `…` at the end for writing without letters of its own, such as Chinese.
fn letter(name: &str) -> (u8, char) {
    match name.trim_start().chars().next().map(fold) {
        Some(c) if c.is_alphabetic() && (c as u32) < 0x2E80 => (1, c.to_uppercase().next().unwrap_or(c)),
        Some(c) if c.is_alphabetic() => (2, '…'),
        _ => (0, '#'),
    }
}
fn key(name: &str) -> String {
    name.trim_start().chars().map(fold).collect()
}

/// `apps` are names and folders. A folder with a single app would only be in the way of it.
pub fn rows(apps: &[(&str, &str)], open: &BTreeSet<String>) -> Vec<Row> {
    // Search and sorting ignore accents, but distinct Windows folder names do not.
    let folder_key = |name: &str| name.to_lowercase();
    let mut folders: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, (_, f)) in apps.iter().enumerate().filter(|a| !a.1 .1.is_empty()) {
        folders.entry(folder_key(f)).or_default().push(i);
    }
    folders.retain(|_, v| v.len() > 1);
    let alone = (0..apps.len()).filter(|&i| !folders.contains_key(&folder_key(apps[i].1))).map(|i| (apps[i].0, vec![i], false));
    let mut top: Vec<(&str, Vec<usize>, bool)> = alone.collect();
    top.extend(folders.into_values().map(|v| (apps[v[0]].1, v, true)));
    top.sort_by_cached_key(|(name, v, _)| (letter(name).0, key(name), v[0]));
    let (mut out, mut last) = (vec![], None);
    for (name, mut v, folder) in top {
        let l = letter(name).1;
        if last != Some(l) {
            last = Some(l);
            out.push(Row::Letter(l));
        }
        if folder {
            let open = open.contains(name);
            out.push(Row::Folder { name: name.into(), count: v.len(), open });
            if !open {
                continue;
            }
            v.sort_by_cached_key(|&i| (key(apps[i].0), i));
        }
        out.extend(v.into_iter().map(|at| Row::App { at, inside: folder }));
    }
    out
}

/// The letters names begin with, each once and with the place of its first name.
pub fn letters<'a>(names: impl Iterator<Item = &'a str>) -> Vec<(char, usize)> {
    let mut out: Vec<(char, usize)> = vec![];
    for (i, n) in names.enumerate() {
        let l = letter(n).1;
        if !out.iter().any(|o| o.0 == l) {
            out.push((l, i));
        }
    }
    out
}

/// Programs of Windows that are mostly there to start something else.
const HOSTS: [&str; 8] = ["cmd", "powershell", "wscript", "cscript", "mshta", "rundll32", "msiexec", "explorer"];

/// Whether a shortcut in the app list of Windows is for something nobody would call an app: a folder, an installer or
/// uninstaller, a manual, or one of the tools Windows itself keeps out of its own list, in "Windows Tools" and "Accessibility".
/// `windows` is the folder of Windows. Names are only English here; what an uninstaller is called on the disk always is.
pub fn aside(name: &str, target: &str, args: &str, windows: &str) -> bool {
    let (target, args) = (target.to_lowercase(), args.to_lowercase());
    let file = target.rsplit('\\').next().unwrap_or_default();
    let (stem, kind) = file.rsplit_once('.').unwrap_or((file, ""));
    let on_disk = target.get(1..3) == Some(":\\") || target.starts_with("\\\\");
    let first = name.split_whitespace().next().unwrap_or_default().to_lowercase();
    let removes = stem.starts_with("unins") || stem == "msiexec" && args.contains("/x");
    let of_windows = target.strip_prefix(&windows.to_lowercase()).is_some_and(|t| t.starts_with('\\'));
    on_disk && kind.is_empty()
        || removes
        || matches!(first.as_str(), "install" | "uninstall")
        || args.contains("pydoc")
        || stem == "platform_experiences_helper"
        || of_windows && (args.is_empty() || !HOSTS.contains(&stem))
}
/// The shell can include the shortcut extension in the display name.
pub fn shortcut_name(name: &str) -> &str {
    name.rsplit_once('.').filter(|(stem, ext)| !stem.is_empty() && ext.eq_ignore_ascii_case("lnk")).map_or(name, |(stem, _)| stem)
}

/// Which folder an app is in, from the shortcuts in the Start menu: their names, and their folders if they are in one.
/// A name that is found in more than one place belongs to none of them.
pub fn homes(shortcuts: Vec<(String, Option<String>)>) -> HashMap<String, String> {
    let mut out: HashMap<String, Option<String>> = HashMap::new();
    for (name, folder) in shortcuts {
        out.entry(name.to_lowercase()).and_modify(|f| *f = f.take().filter(|f| Some(f) == folder.as_ref())).or_insert(folder);
    }
    out.into_iter().filter_map(|(name, folder)| Some((name, folder?))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_last_shortcut_suffix_is_hidden() {
        for (name, shown) in [("foobar2000.lnk", "foobar2000"), ("程式.2.LNK", "程式.2"), ("A.lnk.bak", "A.lnk.bak"), (".lnk", ".lnk"), ("Notepad", "Notepad")] {
            assert_eq!(shortcut_name(name), shown);
        }
    }

    fn show(apps: &[(&str, &str)], open: &[&str]) -> Vec<String> {
        let open = open.iter().map(|s| s.to_string()).collect();
        let line = |r| match r {
            Row::Letter(c) => format!("[{c}]"),
            Row::Folder { name, count, open } => format!("{}{name} {count}", if open { "v " } else { "> " }),
            Row::App { at, inside } => format!("{}{}", if inside { "  " } else { "" }, apps[at].0),
        };
        rows(apps, &open).into_iter().map(line).collect()
    }

    #[test]
    fn letters_and_folders() {
        let apps = [("Word", ""), ("ÁNYK", ""), ("Android Studio", "Android Studio"), ("Debuggable Package Manager", "Visual Studio"), ("7-Zip", "7-Zip"), ("Blend", "Visual Studio")];
        let closed = ["[#]", "7-Zip", "[A]", "Android Studio", "ÁNYK", "[V]", "> Visual Studio 2", "[W]", "Word"];
        assert_eq!(show(&apps, &[]), closed);
        assert_eq!(show(&apps, &["Visual Studio"])[6..9], ["v Visual Studio 2", "  Blend", "  Debuggable Package Manager"]);
        assert!(show(&[], &[]).is_empty());
    }
    #[test]
    fn folder_identity_preserves_accents() {
        let apps = [("One", "Cafe"), ("Two", "CAFE"), ("Three", "Café"), ("Four", "CAFÉ")];
        assert_eq!(show(&apps, &[]), ["[C]", "> Cafe 2", "> Café 2"]);
        assert_eq!(show(&apps, &["Café"]), ["[C]", "> Cafe 2", "v Café 2", "  Four", "  Three"]);
        assert_eq!(show(&[("One", "Cafe"), ("Two", "Café")], &[]), ["[O]", "One", "[T]", "Two"]);
    }
    #[test]
    fn other_writing() {
        assert_eq!(show(&[("微信", ""), ("Яндекс", ""), ("Zoom", ""), ("메모장", "")], &[]), ["[Z]", "Zoom", "[Я]", "Яндекс", "[…]", "微信", "메모장"]);
    }
    #[test]
    fn every_app_is_there_once() {
        let apps = [("a", "X"), ("b", "x"), ("c", "Y"), ("a", ""), ("", ""), ("a", "X")];
        let open = ["X".to_string()].into();
        let mut at: Vec<usize> = rows(&apps, &open).iter().filter_map(|r| if let Row::App { at, .. } = r { Some(*at) } else { None }).collect();
        at.sort();
        assert_eq!(at, [0, 1, 2, 3, 4, 5]);
    }
    #[test]
    fn a_letter_leads_to_its_first_app() {
        assert_eq!(letters(["7-Zip", "9x", "Ägypten", "Audio", "Édith", "Яндекс", "微信", "메모장"].into_iter()), [('#', 0), ('A', 2), ('E', 4), ('Я', 5), ('…', 6)]);
    }
    #[test]
    fn what_is_not_an_app() {
        let aside = |name, target, args| aside(name, target, args, r"C:\Windows");
        for (name, target, args) in [
            ("Downloads", r"D:\Downloads", ""),
            ("Share", r"\\nas\films", ""),
            ("Uninstall Player", r"C:\P\unins000.exe", ""),
            ("Player entfernen", r"C:\P\Uninstall.exe", ""),
            ("Remove Node", r"C:\Windows\SysWOW64\msiexec.exe", "/x {89850E15}"),
            ("Install Additional Tools for Node.js", r"C:\Windows\System32\cmd.exe", r#"/c "C:\N\install_tools.bat""#),
            ("Python 3.12 Module Docs", r"C:\Py\python.exe", "-m pydoc -b"),
            ("PlatformExperiencesHelper", r"C:\Edge\platform_experiences_helper.exe", ""),
            ("Services", r"C:\Windows\system32\services.msc", ""),
            ("Event Viewer", r"C:\WINDOWS\system32\eventvwr.msc", "/s"),
            ("Registry Editor", r"C:\Windows\regedit.exe", ""),
            ("Command Prompt", r"C:\Windows\system32\cmd.exe", ""),
        ] {
            assert!(aside(name, target, args), "{name}");
        }
        for (name, target, args) in [
            ("Word", r"C:\Office\WINWORD.EXE", ""),
            ("Calculator", "", ""),
            ("A Game", "steam://rungameid/1", ""),
            ("Control Panel", "::{5399E694-6CE5-4D6C-8FCE-1D8870FDCBA0}", ""),
            ("Anaconda Prompt", r"C:\Windows\System32\cmd.exe", r"/K C:\A\activate.bat"),
            ("IDLE", r"C:\Py\pythonw.exe", r"C:\Py\idle.pyw"),
            ("Revo Uninstaller", r"C:\Revo\RevoUnin.exe", ""),
            ("Notes", r"C:\WindowsNotes\notes.exe", ""),
            ("", "", ""),
        ] {
            assert!(!aside(name, target, args), "{name}");
        }
    }
    #[test]
    fn homes_of_apps() {
        let s = |n: &str, f: Option<&str>| (n.to_string(), f.map(str::to_string));
        let h = homes(vec![s("Excel", None), s("Blend", Some("VS")), s("blend", Some("VS")), s("Help", Some("VS")), s("Help", Some("Git")), s("Help", Some("Git")), s("Excel", Some("Office"))]);
        assert_eq!(h, [("blend".to_string(), "VS".to_string())].into());
    }
}
