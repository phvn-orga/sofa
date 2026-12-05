// Spike: validates the flow before any real design. Apps are hardcoded, the
// running app is killed rather than closed, errors are swallowed.
use std::process::{Child, Command};
use std::sync::Mutex;

use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_global_shortcut::{Code, Modifiers, ShortcutState};

const EDGE: &str = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe";
const ZEN: &str = r"C:\Program Files\Zen Browser\zen.exe";

// FIXME: fake, apps become configuration once the flow is validated.
enum Target {
    Edge(&'static str),
    Zen(&'static str),
    // Netflix inside the launcher's own WebView2, to see whether DRM plays there.
    Webview(&'static str),
}

fn target(id: &str) -> Option<Target> {
    Some(match id {
        "netflix" => Target::Edge("https://www.netflix.com"),
        "disney" => Target::Edge("https://www.disneyplus.com"),
        "crunchyroll" => Target::Edge("https://www.crunchyroll.com"),
        "hbomax" => Target::Edge("https://play.hbomax.com"),
        "youtube" => Target::Zen("https://www.youtube.com/tv"),
        "netflix-webview" => Target::Webview("https://www.netflix.com"),
        _ => return None,
    })
}

#[derive(Default)]
struct Running(Mutex<Option<Child>>);

fn profile(app: &AppHandle, name: &str) -> String {
    let dir = app.path().app_local_data_dir().unwrap().join(name);
    std::fs::create_dir_all(&dir).unwrap();
    dir.to_string_lossy().into_owned()
}

#[tauri::command]
fn launch(app: AppHandle, running: State<Running>, id: String) -> Result<(), String> {
    let target = target(&id).ok_or("unknown app")?;
    let child = match target {
        // A profile of its own keeps the sessions and keeps the kiosk out of
        // an Edge already open on the desktop.
        Target::Edge(url) => Command::new(EDGE)
            .args([
                "--kiosk",
                url,
                "--edge-kiosk-type=fullscreen",
                "--no-first-run",
                "--hide-crash-restore-bubble",
                &format!("--user-data-dir={}", profile(&app, "edge")),
            ])
            .spawn(),
        Target::Zen(url) => Command::new(ZEN)
            .args(["-no-remote", "-profile", &profile(&app, "zen"), "--kiosk", url])
            .spawn(),
        Target::Webview(url) => {
            WebviewWindowBuilder::new(&app, "player", WebviewUrl::External(url.parse().unwrap()))
                .fullscreen(true)
                .decorations(false)
                .build()
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
    }
    .map_err(|e| e.to_string())?;
    *running.0.lock().unwrap() = Some(child);
    Ok(())
}

// Back to the launcher: whatever runs is closed, the launcher comes forward.
fn home(app: &AppHandle) {
    if let Some(mut child) = app.state::<Running>().0.lock().unwrap().take() {
        let _ = child.kill();
    }
    if let Some(player) = app.get_webview_window("player") {
        let _ = player.close();
    }
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.show();
        let _ = main.unminimize();
        let _ = main.set_focus();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(Running::default())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                // F9: the key a remote button is mapped to in MagicRemoteService.
                .with_shortcuts(["F9"])
                .unwrap()
                .with_handler(|app, shortcut, event| {
                    if event.state == ShortcutState::Pressed && shortcut.matches(Modifiers::empty(), Code::F9) {
                        home(app);
                    }
                })
                .build(),
        )
        .invoke_handler(tauri::generate_handler![launch])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
