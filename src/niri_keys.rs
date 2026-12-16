//! 只维护 binds 内有标记的两项。先让 niri 校验整份文件，再原子替换。
use crate::{compositor, desktop, shortcuts::Shortcuts};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};
const START: &str = "    // BEGIN Babry pin shortcuts\n";
const END: &str = "    // END Babry pin shortcuts\n";

fn patch(source: &str, keys: &Shortcuts, exe: &str) -> Result<String, String> {
    keys.validate()?;
    if exe.chars().any(char::is_control) {
        return Err("启动路径含控制字符".into());
    }
    let exe = exe.replace('\\', "\\\\").replace('"', "\\\"");
    let mut block = START.to_owned();
    for (key, flag) in [
        (&keys.pin, "--pin-next"),
        (&keys.close_pins, "--close-pins"),
    ] {
        if !key.is_empty() {
            block.push_str(&format!(
                "    {key} repeat=false {{ spawn \"{exe}\" \"{flag}\"; }}\n"
            ));
        }
    }
    block.push_str(END);
    match (source.split_once(START), source.matches(END).count()) {
        (Some((head, rest)), 1) if !rest.contains(START) => {
            let (old, tail) = rest.split_once(END).ok_or("niri 快捷键标记异常")?;
            if old.lines().any(|line| {
                !line.ends_with("\"--pin-next\"; }") && !line.ends_with("\"--close-pins\"; }")
            }) {
                return Err("Babry 快捷键区块含其他内容，已保留原配置".into());
            }
            Ok(format!("{head}{block}{tail}"))
        }
        (None, 0) if !source.contains("Babry pin shortcuts") => {
            let offset = match compositor::niri_binds_braces(source).as_slice() {
                [brace] => brace + 1,
                [] => return Err("未找到全局 binds，请手动绑定 --pin-next 和 --close-pins".into()),
                _ => return Err("存在多处全局 binds，未改动 niri 配置".into()),
            };
            let (head, tail) = source.split_at(offset);
            let mut result = format!("{head}\n{block}");
            result.push_str(tail.strip_prefix('\n').unwrap_or(tail));
            Ok(result)
        }
        _ => Err("niri 快捷键区块标记不完整，未修改".into()),
    }
}

fn path() -> Result<PathBuf, String> {
    let path = compositor::niri_config_path().ok_or("找不到 niri 配置")?;
    if path.starts_with("/etc") || path.is_symlink() {
        return Err("请在用户 niri 配置源文件中手动绑定贴图快捷键".into());
    }
    Ok(path)
}

pub fn installed() -> bool {
    path()
        .ok()
        .and_then(|p| fs::read_to_string(p).ok())
        .is_some_and(|s| s.contains(START) && s.contains(END))
}

fn replace(path: &Path, before: &str, after: &str) -> Result<(), String> {
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().ok_or("无效 niri 配置路径")?)
        .map_err(|e| e.to_string())?;
    tmp.write_all(after.as_bytes()).map_err(|e| e.to_string())?;
    let result = Command::new("niri")
        .args(["validate", "-c"])
        .arg(tmp.path())
        .output()
        .map_err(|e| format!("无法检查 niri 快捷键：{e}"))?;
    if !result.status.success() {
        eprintln!("{}", String::from_utf8_lossy(&result.stderr));
        return Err("niri 校验未通过，请检查快捷键冲突或配置语法".into());
    }
    if fs::read_to_string(path).map_err(|e| e.to_string())? != before {
        return Err("niri 配置已变化，请重试".into());
    }
    let permissions = fs::metadata(path).map_err(|e| e.to_string())?.permissions();
    tmp.as_file()
        .set_permissions(permissions)
        .map_err(|e| e.to_string())?;
    tmp.persist(path).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn sync(keys: &Shortcuts, save: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
    let path = path()?;
    let before = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let exe = desktop::resolve_launcher_exe()?;
    let after = patch(&before, keys, exe.to_str().ok_or("Babry 路径必须是 UTF-8")?)?;
    if before == after {
        return save();
    }
    replace(&path, &before, &after)?;
    if let Err(e) = save() {
        replace(&path, &after, &before)
            .map_err(|err| format!("{e}，还原 niri 快捷键失败：{err}"))?;
        return Err(e);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_global_binds_receive_shortcuts() {
        let prefix = "/* binds { */\n/-binds {}\nrecent-windows {\n    binds {\n    }\n}\n";
        let source = format!("{prefix}binds {{\n}}\n");
        let new = patch(&source, &Shortcuts::default(), "babry").unwrap();
        assert!(new.starts_with(&format!("{prefix}binds {{\n{START}")));
        assert!(patch(prefix, &Shortcuts::default(), "babry").is_err());
    }

    #[test]
    fn patch_only_owned_bindings() {
        let original = "// comment\nbinds {\n    Mod+1 { focus-workspace 1; }\n}\n";
        let mut keys = Shortcuts::default();
        let config = patch(original, &keys, "babry").unwrap();
        assert_eq!(patch(&config, &keys, "babry").unwrap(), config);
        keys.pin.clear();
        keys.close_pins = "Alt+F10".into();
        let new = patch(&config, &keys, "babry").unwrap();
        assert!(new.contains("Mod+1") && new.contains("Alt+F10") && !new.contains("--pin-next"));
        assert!(patch(&new.replace(END, ""), &keys, "babry").is_err());
    }
}
