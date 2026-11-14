//! App icon (drawn in code, in the app's own colours) and the desktop shortcut.

use std::path::PathBuf;

/// RGBA pixels of the app icon: a blue rounded tile with a white plate and a warm dish.
pub fn icon_rgba(size: u32) -> Vec<u8> {
    let s = size as f32;
    let mut px = vec![0u8; (size * size * 4) as usize];
    let blue = [74.0, 144.0, 226.0];
    for y in 0..size {
        for x in 0..size {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            // rounded square tile
            let r = s * 0.2;
            let dx = (fx - s / 2.0).abs() - (s / 2.0 - r);
            let dy = (fy - s / 2.0).abs() - (s / 2.0 - r);
            let outside = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt() - r;
            let tile_a = (0.5 - outside).clamp(0.0, 1.0);
            if tile_a <= 0.0 {
                continue;
            }
            let mut c = blue;
            let d = ((fx - s * 0.5).powi(2) + (fy - s * 0.52).powi(2)).sqrt();
            let shade = |c: [f32; 3], k: f32| [c[0] * k, c[1] * k, c[2] * k];
            if d < s * 0.36 {
                c = [248.0, 248.0, 248.0]; // plate
                if d > s * 0.29 {
                    c = [232.0, 232.0, 236.0]; // rim
                }
                if d < s * 0.23 {
                    c = [232.0, 120.0, 40.0]; // dish
                    let g = ((fx - s * 0.44).powi(2) + (fy - s * 0.46).powi(2)).sqrt();
                    if g < s * 0.06 {
                        c = [250.0, 196.0, 90.0];
                    }
                    let h = ((fx - s * 0.58).powi(2) + (fy - s * 0.58).powi(2)).sqrt();
                    if h < s * 0.045 {
                        c = [70.0, 150.0, 60.0];
                    }
                }
            } else if d < s * 0.39 && fy > s * 0.52 {
                c = shade(blue, 0.8); // plate shadow
            }
            let i = ((y * size + x) * 4) as usize;
            px[i] = c[0] as u8;
            px[i + 1] = c[1] as u8;
            px[i + 2] = c[2] as u8;
            px[i + 3] = (tile_a * 255.0) as u8;
        }
    }
    px
}

/// Write the icon as a Windows .ico file with 16–256 px sizes (desktop, taskbar, Start).
pub fn write_icon(path: &std::path::Path) -> Result<(), String> {
    use image::codecs::ico::{IcoEncoder, IcoFrame};
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    let mut frames = vec![];
    for size in [16u32, 24, 32, 48, 64, 128, 256] {
        let px = icon_rgba(size);
        frames.push(IcoFrame::as_png(&px, size, size, image::ExtendedColorType::Rgba8).map_err(|e| e.to_string())?);
    }
    let f = std::fs::File::create(path).map_err(|e| e.to_string())?;
    IcoEncoder::new(f).encode_images(&frames).map_err(|e| e.to_string())
}

/// The icon as a PNG (for checking how it looks).
pub fn write_icon_png(path: &std::path::Path, size: u32) -> Result<(), String> {
    let img = image::RgbaImage::from_raw(size, size, icon_rgba(size)).ok_or("icon")?;
    img.save(path).map_err(|e| e.to_string())
}

pub const SHORTCUT_NAME: &str = if cfg!(windows) { "Recipe Box.lnk" } else { "recipe-box.desktop" };

#[cfg(windows)]
fn powershell(script: &str) -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    let out = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .creation_flags(0x0800_0000)
        .output()
        .map_err(|e| format!("Couldn't run PowerShell: {}", e))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// The real desktop folder (follows OneDrive or other redirection).
pub fn desktop_dir() -> PathBuf {
    #[cfg(windows)]
    if let Ok(p) = powershell("[Environment]::GetFolderPath('Desktop')") {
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

/// Write one shortcut file that starts this program.
fn make_shortcut(lnk: &std::path::Path) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let icon = crate::storage::data_dir().join("recipe-box.ico");
    if !icon.exists() {
        write_icon(&icon)?;
    }
    if let Some(p) = lnk.parent() {
        std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    #[cfg(windows)]
    {
        let workdir = exe.parent().map(|p| p.display().to_string()).unwrap_or_default();
        let q = |s: &str| s.replace('\'', "''");
        let script = format!(
            "$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{}'); $s.TargetPath='{}'; \
             $s.WorkingDirectory='{}'; $s.IconLocation='{},0'; $s.Description='Recipe Box'; $s.Save()",
            q(&lnk.display().to_string()),
            q(&exe.display().to_string()),
            q(&workdir),
            q(&icon.display().to_string())
        );
        powershell(&script).map(|_| ())
    }
    #[cfg(not(windows))]
    {
        let text = format!("[Desktop Entry]\nType=Application\nName=Recipe Box\nExec=\"{}\"\nIcon={}\n", exe.display(), icon.display());
        std::fs::write(lnk, text).map_err(|e| e.to_string())
    }
}

/// Create (or refresh) the shortcut on the desktop, in the Start menu and the spare copy.
/// Returns the desktop shortcut's path.
pub fn create_desktop_shortcut() -> Result<PathBuf, String> {
    let icon = crate::storage::data_dir().join("recipe-box.ico");
    write_icon(&icon)?;
    let places = shortcut_places();
    let mut first_err = None;
    for (_, p) in &places {
        if let Err(e) = make_shortcut(p) {
            first_err.get_or_insert(e);
        }
    }
    let desktop = places[0].1.clone();
    if desktop.exists() {
        Ok(desktop)
    } else {
        Err(first_err.unwrap_or_else(|| "The shortcut wasn't created".into()))
    }
}

/// Open the folder with the file selected.
pub fn show_in_folder(path: &std::path::Path) {
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("explorer").arg(format!("/select,{}", path.display())).spawn();
    }
    #[cfg(not(windows))]
    {
        if let Some(d) = path.parent() {
            crate::cooking::open_external(&d.to_string_lossy());
        }
    }
}

/// Put the shortcut file on the clipboard so it can be pasted (Ctrl+V) into any folder.
pub fn copy_file_to_clipboard(path: &std::path::Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        powershell(&format!("Set-Clipboard -LiteralPath '{}'", path.display().to_string().replace('\'', "''"))).map(|_| ())
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Err("Copying files isn't supported here; use Show in folder".into())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn icon_draws_and_saves() {
        let px = super::icon_rgba(64);
        assert_eq!(px.len(), 64 * 64 * 4);
        assert_eq!(px[3], 0, "corner is transparent");
        let mid = ((32 * 64 + 32) * 4) as usize;
        assert_eq!(px[mid + 3], 255);
        let p = std::env::temp_dir().join(format!("rb-icon-{}.ico", std::process::id()));
        super::write_icon(&p).unwrap();
        assert!(std::fs::metadata(&p).unwrap().len() > 1000);
        let _ = std::fs::remove_file(&p);
        if let Ok(out) = std::env::var("RB_ICON_PNG") {
            super::write_icon_png(std::path::Path::new(&out), 128).unwrap();
        }
    }
}
