// Claude Code의 Ctrl+G로 열리는 작은 글쓰기 창.
//   code [-g] <파일[:줄[:칸]]>             창을 닫을 때까지 기다렸다가 끝난다.
//   code --root <폴더> [--files <목록>] …  WSL 스크립트가 쓴다.
//   code --live <폴더> <터미널>            live.rs가 쓴다.
//   code --setup <settings.json> <편집기>  Claude Code 설정에 등록한다.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod files;
#[cfg(target_os = "macos")]
mod live;
mod setup;
#[cfg(target_os = "macos")]
mod tty;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_window_state::StateFlags;

struct Pad {
    file: PathBuf,
    original: String,
    root: PathBuf,
    list: Option<PathBuf>,
    indexed: bool,
    /// 화면에 글이 채워졌는지. 그 전에는 저장할 것이 없으니 바로 닫아도 된다.
    loaded: AtomicBool,
    #[cfg(target_os = "macos")]
    live: Option<live::Live>,
    #[cfg(target_os = "macos")]
    previous_app: Option<objc2::rc::Retained<objc2_app_kit::NSRunningApplication>>,
}

impl Pad {
    fn save(&self, text: &str) -> Result<(), String> {
        #[cfg(target_os = "macos")]
        if let Some(live) = &self.live {
            return live.deliver(text);
        }
        std::fs::write(&self.file, text)
            .map_err(|e| format!("저장하지 못했습니다. ({e})"))
    }
}

/// 뒷정리를 하고 끝낸다.
fn quit(app: &AppHandle) {
    #[cfg(target_os = "macos")]
    {
        if let Some(live) = &app.state::<Pad>().live {
            live.clean();
        }
        tty::restore();
    }
    app.exit(0);
}

#[derive(serde::Serialize)]
struct Loaded {
    text: String,
    indexed: bool,
}

#[tauri::command]
fn load(pad: State<Pad>) -> Loaded {
    Loaded { text: pad.original.clone(), indexed: pad.indexed }
}

#[tauri::command]
fn ready(pad: State<Pad>) {
    pad.loaded.store(true, Ordering::SeqCst);
}

#[tauri::command(async)]
fn project_files(pad: State<Pad>) -> Vec<String> {
    match &pad.list {
        Some(list) => files::read_list(list),
        None => files::walk(&pad.root),
    }
}

#[tauri::command(async)]
fn list_dir(pad: State<Pad>, dir: String) -> Vec<String> {
    files::list_dir(&pad.root, &dir)
}

/// 저장에 실패하면 창을 닫지 않아 글이 사라지지 않는다.
#[tauri::command(async)]
fn finish(app: AppHandle, pad: State<Pad>, text: String) -> Result<(), String> {
    if text != pad.original {
        pad.save(&text)?;
    }
    leave(&app, &pad);
    Ok(())
}

/// 저장할 곳이 없어졌을 때. 글을 클립보드에 남기고 닫는다.
#[tauri::command(async)]
fn abandon(app: AppHandle, pad: State<Pad>, text: String) -> Result<(), String> {
    copy(text).map_err(|e| format!("클립보드에 복사하지 못했습니다. 글을 직접 복사해 두세요. ({e})"))?;
    leave(&app, &pad);
    Ok(())
}

fn copy(text: String) -> Result<(), String> {
    // 시험이 쓰던 클립보드를 지우지 않게 한다.
    #[cfg(feature = "selftest")]
    if let Ok(file) = std::env::var("PROMPT_PAD_TEST_CLIPBOARD") {
        return std::fs::write(file, text).map_err(|e| e.to_string());
    }
    arboard::Clipboard::new().and_then(|mut c| c.set_text(text)).map_err(|e| e.to_string())
}

/// 쓰던 앱으로 돌아가며 끝낸다.
fn leave(app: &AppHandle, #[allow(unused)] pad: &Pad) {
    #[cfg(target_os = "macos")]
    if let Some(previous) = &pad.previous_app {
        previous.activateWithOptions(objc2_app_kit::NSApplicationActivationOptions::empty());
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    quit(app);
}

/// Claude Code는 VS Code 형식(파일:줄[:칸])으로 넘긴다.
fn strip_position(arg: &str) -> PathBuf {
    let mut path = arg;
    for _ in 0..2 {
        if Path::new(path).exists() {
            break;
        }
        match path.rsplit_once(':') {
            Some((rest, n)) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => path = rest,
            _ => break,
        }
    }
    path.into()
}

/// macOS 입력기가 stderr에 남기는 기록이 Claude Code 화면을 어지럽히지 않게 한다.
#[cfg(target_os = "macos")]
fn silence_system_logs() {
    use std::os::fd::AsRawFd;
    if let Ok(null) = std::fs::File::options().write(true).open("/dev/null") {
        unsafe { libc::dup2(null.as_raw_fd(), libc::STDERR_FILENO) };
    }
}

fn fail(message: &str) -> ! {
    eprintln!("prompt-pad: {message}");
    std::process::exit(1)
}

fn main() {
    let (mut file, mut root, mut list) = (None, None, None);
    #[cfg(target_os = "macos")]
    let mut live = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--setup" => {
                let (Some(settings), Some(editor)) = (args.next(), args.next()) else {
                    fail("--setup <settings.json> <편집기>")
                };
                std::process::exit(setup::run(Path::new(&settings), &editor));
            }
            #[cfg(target_os = "macos")]
            "--live" => {
                let (Some(dir), Some(id)) = (args.next(), args.next()) else {
                    fail("--live <폴더> <터미널>")
                };
                let Some(opened) = live::Live::open(dir.into(), id) else { return };
                file = Some(opened.draft().to_string_lossy().into_owned());
                live = Some(opened);
            }
            "--root" => root = args.next().map(PathBuf::from),
            "--files" => list = args.next().map(PathBuf::from),
            a if a.starts_with('-') => {}
            _ => file = Some(arg),
        }
    }
    let Some(file) = file.map(|f| strip_position(&f)) else {
        fail("열 파일이 없습니다")
    };
    #[cfg(target_os = "macos")]
    if live.is_none() && live::handle(&file) {
        return;
    }
    let original = match std::fs::read_to_string(&file) {
        Ok(text) => text.replace("\r\n", "\n"),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => fail(&format!("{}: {e}", file.display())),
    };
    // --root만 있으면 WSL 스크립트가 홈 폴더라고 판단한 것이다.
    let from_wsl = root.is_some();
    let root = root.or_else(|| std::env::current_dir().ok()).unwrap_or_default();
    let indexed = list.is_some() || (!from_wsl && files::is_project(&root));

    let pad = Pad {
        file,
        original,
        root,
        list,
        indexed,
        loaded: AtomicBool::new(false),
        #[cfg(target_os = "macos")]
        live,
        #[cfg(target_os = "macos")]
        previous_app: objc2_app_kit::NSWorkspace::sharedWorkspace().frontmostApplication(),
    };

    #[cfg(target_os = "macos")]
    {
        if pad.live.is_none() {
            tty::quiet();
        }
        silence_system_logs();
    }

    tauri::Builder::default()
        .plugin(
            tauri_plugin_window_state::Builder::new()
                .with_state_flags(StateFlags::SIZE | StateFlags::POSITION)
                .build(),
        )
        .manage(pad)
        .invoke_handler(tauri::generate_handler![
            load, ready, project_files, list_dir, finish, abandon
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            {
                app.set_activation_policy(tauri::ActivationPolicy::Accessory);
                app.set_menu(mac_menu(app.handle())?)?;
                app.on_menu_event(|app, event| {
                    if event.id() == "finish" || event.id() == "quit" {
                        request_finish(app);
                    }
                });
            }
            let key = if cfg!(target_os = "macos") { "⌘Enter" } else { "Ctrl+Enter" };
            let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title(format!("Claude에게 쓰기  ·  {key} 완료"))
                .inner_size(640.0, 360.0)
                .min_inner_size(320.0, 160.0)
                .center()
                .always_on_top(true)
                .focused(true)
                .build()?;
            #[cfg(target_os = "macos")]
            {
                // 전체 화면 터미널 위에도 뜨게 한다.
                use objc2_app_kit::{NSWindow, NSWindowCollectionBehavior as Behavior};
                let ns_window = unsafe { &*window.ns_window()?.cast::<NSWindow>() };
                ns_window.setCollectionBehavior(
                    Behavior::MoveToActiveSpace | Behavior::FullScreenAuxiliary,
                );
            }
            window.set_focus()?;
            #[cfg(target_os = "macos")]
            if let Some(dir) = app.state::<Pad>().live.as_ref().map(|l| l.dir().to_owned()) {
                // 창이 있는데 Ctrl+G를 또 누르면 앞으로 가져온다.
                let window = window.clone();
                std::thread::spawn(move || loop {
                    if live::Live::wants_focus(&dir) {
                        let _ = window.set_focus();
                    }
                    std::thread::sleep(std::time::Duration::from_millis(200));
                });
            }
            #[cfg(feature = "selftest")]
            if let Ok(js) = std::env::var("PROMPT_PAD_TEST_JS") {
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(3));
                    let _ = window.eval(js);
                });
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                request_finish(window.app_handle());
            }
        })
        .run(tauri::generate_context!())
        .unwrap_or_else(|e| fail(&e.to_string()));
}

/// 글은 화면 쪽에 있으므로 저장하고 닫아 달라고 알린다.
fn request_finish(app: &AppHandle) {
    if app.state::<Pad>().loaded.load(Ordering::SeqCst) {
        let _ = app.emit("finish", ());
    } else {
        quit(app);
    }
}

#[cfg(target_os = "macos")]
fn mac_menu(app: &AppHandle) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    use tauri::menu::{MenuBuilder, MenuItemBuilder, SubmenuBuilder};
    let item = |id: &str, text: &str, key: &str| {
        MenuItemBuilder::with_id(id, text).accelerator(key).build(app)
    };
    let pad = SubmenuBuilder::new(app, "PromptPad")
        .item(&item("finish", "완료", "Cmd+W")?)
        .item(&item("quit", "종료", "Cmd+Q")?)
        .build()?;
    let edit = SubmenuBuilder::new(app, "편집")
        .undo()
        .redo()
        .separator()
        .cut()
        .copy()
        .paste()
        .select_all()
        .build()?;
    MenuBuilder::new(app).items(&[&pad, &edit]).build()
}

#[cfg(test)]
mod tests {
    use super::strip_position;
    use std::path::Path;

    #[test]
    fn strips_line_and_column() {
        assert_eq!(strip_position("/no/a.md:1"), Path::new("/no/a.md"));
        assert_eq!(strip_position("/no/a.md:1:2"), Path::new("/no/a.md"));
        assert_eq!(strip_position(r"C:\no\a.md:1"), Path::new(r"C:\no\a.md"));
        assert_eq!(strip_position("/no/a.md"), Path::new("/no/a.md"));
    }
}
