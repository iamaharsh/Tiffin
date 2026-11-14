//! Finding the old Desktop and Start-menu shortcuts and repointing them at the desktop exe.

use std::path::{Path, PathBuf};

pub const SHORTCUT_NAME: &str = if cfg!(windows) { "Recipe Box.lnk" } else { "recipe-box.desktop" };

/// Run a PowerShell script. Values (paths, names) travel only as environment variables, read in
/// the script as `$env:NAME`, never pasted into the script text, so no quote in a path can end a string.
#[cfg(windows)]
fn powershell(script: &str, env: &[(&str, &str)]) -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    let script = format!("[Console]::OutputEncoding=[Text.Encoding]::UTF8; {script}");
    let out = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .envs(env.iter().copied())
        .creation_flags(0x0800_0000)
        .output()
        .map_err(|e| format!("Couldn't run PowerShell: {}", e))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}').to_string())
}

/// The real desktop folder (follows OneDrive or other redirection).
pub fn desktop_dir() -> PathBuf {
    #[cfg(windows)]
    if let Ok(p) = powershell("[Environment]::GetFolderPath('Desktop')", &[]) {
        if !p.is_empty() {
            return PathBuf::from(p);
        }
    }
    let home = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")).unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join("Desktop")
}

/// Start menu folder for this user.
pub fn start_menu_dir() -> Option<PathBuf> {
    std::env::var("APPDATA").ok().map(|a| PathBuf::from(a).join("Microsoft").join("Windows").join("Start Menu").join("Programs"))
}

/// Where each shortcut lives: (label, full path of the shortcut file).
pub fn shortcut_places() -> Vec<(&'static str, PathBuf)> {
    let mut v = vec![("Desktop", desktop_dir().join(SHORTCUT_NAME))];
    if cfg!(windows) {
        if let Some(s) = start_menu_dir() {
            v.push(("Start menu", s.join(SHORTCUT_NAME)));
        }
    }
    v.push(("Spare copy (Recipe Box's own folder)", crate::storage::data_dir().join(SHORTCUT_NAME)));
    v
}

/// True when a shortcut target is the old classic window's program (`recipe_box.exe`, any folder).
#[cfg_attr(not(windows), allow(dead_code))]
fn is_classic_exe(target: &str) -> bool {
    target.rsplit(['\\', '/']).next().is_some_and(|n| n.eq_ignore_ascii_case("recipe_box.exe"))
}

/// Point the shortcut `lnk` at `exe` when it launches the old classic program; any other shortcut is
/// left exactly as it is. Returns whether it changed the shortcut.
pub fn repoint_if_classic(lnk: &Path, exe: &Path) -> Result<bool, String> {
    #[cfg(windows)]
    {
        let (l, e) = (lnk.display().to_string(), exe.display().to_string());
        let target = powershell("$s=(New-Object -ComObject WScript.Shell).CreateShortcut($env:RB_LNK); $s.TargetPath", &[("RB_LNK", &l)])?;
        if !is_classic_exe(&target) {
            return Ok(false);
        }
        let dir = exe.parent().map(|p| p.display().to_string()).unwrap_or_default();
        let script = "$s=(New-Object -ComObject WScript.Shell).CreateShortcut($env:RB_LNK); $s.TargetPath=$env:RB_EXE; \
             $s.WorkingDirectory=$env:RB_DIR; $s.IconLocation=$env:RB_EXE + ',0'; $s.Save()";
        powershell(script, &[("RB_LNK", &l), ("RB_EXE", &e), ("RB_DIR", &dir)])?;
        Ok(true)
    }
    #[cfg(not(windows))]
    {
        let _ = (lnk, exe);
        Ok(false)
    }
}

/// Repoint the Desktop, Start-menu and spare "Recipe Box" shortcuts that still launch the classic
/// program, so the old shortcut keeps working after it is gone. Returns the ones it changed.
pub fn repoint_old_shortcuts(exe: &Path) -> Vec<PathBuf> {
    if !cfg!(windows) {
        return vec![];
    }
    shortcut_places().into_iter().map(|(_, p)| p).filter(|p| p.exists() && repoint_if_classic(p, exe).unwrap_or(false)).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn classic_exe_is_recognised() {
        for yes in [r"C:\x\app\target\debug\recipe_box.exe", "C:/x/RECIPE_BOX.EXE"] {
            assert!(super::is_classic_exe(yes), "{yes}");
        }
        for no in [r"C:\x\recipe-box-desktop.exe", r"C:\Program Files\Other\app.exe", ""] {
            assert!(!super::is_classic_exe(no), "{no}");
        }
    }

    #[cfg(windows)]
    #[test]
    fn powershell_values_never_become_script() {
        let value = "a b 'c' \u{2019}d\u{2019} $env:USERNAME; \"e\" `f` $(1+1) caf\u{e9}";
        assert_eq!(super::powershell("[Console]::Out.Write($env:RB_TEST)", &[("RB_TEST", value)]).unwrap(), value);
    }

    #[cfg(windows)]
    #[test]
    fn only_classic_shortcuts_are_repointed() {
        use std::path::Path;
        let d = std::env::temp_dir().join(format!("rb shortcut \u{2019}test {}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let make = |name: &str, target: &str| {
            let lnk = d.join(name);
            let l = lnk.display().to_string();
            super::powershell("$s=(New-Object -ComObject WScript.Shell).CreateShortcut($env:RB_LNK); $s.TargetPath=$env:RB_T; $s.Save()", &[("RB_LNK", &l), ("RB_T", target)]).unwrap();
            lnk
        };
        let read = |lnk: &Path| super::powershell("(New-Object -ComObject WScript.Shell).CreateShortcut($env:RB_LNK).TargetPath", &[("RB_LNK", &lnk.display().to_string())]).unwrap();
        let classic = make("classic.lnk", r"C:\nowhere\recipe_box.exe");
        let other = make("other.lnk", r"C:\nowhere\other.exe");
        let fake = Path::new(r"C:\nowhere\new\recipe-box-desktop.exe");
        assert_eq!(super::repoint_if_classic(&classic, fake), Ok(true));
        assert_eq!(super::repoint_if_classic(&other, fake), Ok(false));
        assert_eq!(read(&classic), fake.display().to_string());
        assert_eq!(read(&other), r"C:\nowhere\other.exe");
        let _ = std::fs::remove_dir_all(&d);
    }
}
