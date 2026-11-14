#![cfg_attr(not(test), windows_subsystem = "windows")]

mod cooking;
mod groceries;
mod health;
mod importer;
mod inbox;
mod labels;
mod instance;
mod ingredients;
mod model;
mod nutrition;
mod rules;
mod selftest;
mod shortcut;
mod storage;
mod ui;

fn usage() -> &'static str {
    "Recipe Box\n\
     \n\
     recipe_box                         start normally\n\
     recipe_box --import <file|link>    send a recipe to the app's inbox (for Claude and other apps)\n\
     recipe_box --self-test             run release checks; exit code 1 if any fail\n\
     recipe_box --screenshot <out.png>  draw ~120 frames, save the window as PNG and exit\n\
     \x20          [--view recipes|dark|detail|settings-sync|settings-backup|settings-history|settings-updates|settings-trackers|settings-rollback|menus-delete|pantry-item|pantry-undo|groceries-clear|groceries|pantry|meals|menus|browser|review|cook]\n\
     recipe_box --data-dir <folder>     use another library folder\n\
     recipe_box --create-shortcut       put a Recipe Box shortcut on the desktop\n"
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut screenshot = None;
    let mut view = None;
    let mut data_dir = None;
    let mut positional: Vec<String> = vec![];
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--screenshot" if i + 1 < args.len() => {
                screenshot = Some(args[i + 1].clone());
                i += 1;
            }
            "--view" if i + 1 < args.len() => {
                view = Some(args[i + 1].clone());
                i += 1;
            }
            "--data-dir" if i + 1 < args.len() => {
                data_dir = Some(args[i + 1].clone());
                i += 1;
            }
            "--import" if i + 1 < args.len() => {
                match inbox::send_to_inbox(&args[i + 1]) {
                    Ok(p) => println!("Sent to the Recipe Box inbox: {}", p.display()),
                    Err(e) => {
                        eprintln!("Couldn't send: {}", e);
                        std::process::exit(1);
                    }
                }
                return;
            }
            "--create-shortcut" => {
                match shortcut::create_desktop_shortcut() {
                    Ok(p) => println!("Created {}", p.display()),
                    Err(e) => {
                        eprintln!("Couldn't create the shortcut: {}", e);
                        std::process::exit(1);
                    }
                }
                return;
            }
            "--self-test" => {
                let lib = model::sample_library(model::today());
                let results = selftest::run_all(&lib);
                let failed = results.iter().filter(|r| !r.passed).count();
                for r in &results {
                    println!("[{}] {} / {} {}", if r.passed { "PASS" } else { "FAIL" }, r.group, r.name, r.detail);
                }
                println!("{} of {} checks passed", results.len() - failed, results.len());
                std::process::exit(if failed == 0 { 0 } else { 1 });
            }
            "--help" | "-h" => {
                println!("{}", usage());
                return;
            }
            a if !a.starts_with("--") => positional.push(a.to_string()),
            _ => {}
        }
        i += 1;
    }

    // One Recipe Box per user (original: Main 0x06000bd5). Checks and screenshots run separately.
    let mut instance_rx = None;
    if screenshot.is_none() && data_dir.is_none() {
        if instance::signal_running(&positional) {
            return; // the open window came to the front and took the arguments
        }
        instance_rx = instance::listen();
        // Started with exactly one recipe file or link (original 0x06000bd8 opens when there is one).
        if positional.len() == 1 {
            let _ = inbox::send_to_inbox(&positional[0]);
        }
    }

    let (size, pos) = start_window_rect();
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("Recipe Box")
        .with_inner_size(size);
    if let Some(p) = pos {
        viewport = viewport.with_position(p);
    }
    let options = eframe::NativeOptions {
        viewport: viewport
            .with_min_inner_size([560.0, 420.0])
            .with_icon(std::sync::Arc::new(eframe::egui::IconData { rgba: shortcut::icon_rgba(64), width: 64, height: 64 })),
        ..Default::default()
    };
    ingredients::init_decimal_separator();
    let opts = ui::Options { screenshot, view, data_dir, instance_rx };
    if let Err(e) = eframe::run_native("Recipe Box", options, Box::new(move |cc| Ok(Box::new(ui::App::new(cc, opts))))) {
        eprintln!("Recipe Box couldn't start: {}", e);
        std::process::exit(1);
    }
}

/// Start-up window size and top-left corner: a little smaller than before and centred in the
/// screen area the taskbar leaves free, so no part of the window starts off-screen.
fn start_window_rect() -> ([f32; 2], Option<[f32; 2]>) {
    const WANT: [f32; 2] = [980.0, 700.0];
    const TITLE_BAR: f32 = 32.0;
    #[cfg(windows)]
    {
        #[repr(C)]
        struct RectI { left: i32, top: i32, right: i32, bottom: i32 }
        #[link(name = "user32")]
        extern "system" {
            fn SystemParametersInfoW(action: u32, param: u32, out: *mut RectI, ini: u32) -> i32;
        }
        let mut r = RectI { left: 0, top: 0, right: 0, bottom: 0 };
        // SPI_GETWORKAREA. The process isn't DPI-aware yet (winit sets that later), so Windows
        // reports this in 96-DPI units, which are the same as egui points.
        if unsafe { SystemParametersInfoW(0x30, 0, &mut r, 0) } != 0 && r.right > r.left && r.bottom > r.top {
            let (w, h) = ((r.right - r.left) as f32, (r.bottom - r.top) as f32);
            let size = [WANT[0].min(w * 0.9), WANT[1].min(h * 0.9 - TITLE_BAR)];
            let x = r.left as f32 + (w - size[0]) / 2.0;
            let y = r.top as f32 + (h - size[1] - TITLE_BAR) / 2.0;
            return (size, Some([x, y]));
        }
    }
    (WANT, None)
}
