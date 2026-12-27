//! 허더(hc) 안에서 Claude Code를 멈추지 않고 글을 쓰는 방식.
//!
//! Claude Code는 편집기가 끝날 때까지 멈춰서 스크롤도 할 수 없다. 그래서 Ctrl+G를 받으면
//! 창만 따로 띄우고 바로 끝낸다. 다 쓰면 창이 글을 pending에 두고 hc로 Ctrl+G를 다시 누른다.
//! 그러면 다시 불린 이 프로그램이 pending의 글을 Claude Code가 준 파일에 옮긴다.
use std::fs::{self, File};
use std::os::unix::{fs::PermissionsExt, process::CommandExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub struct Live {
    dir: PathBuf,
    id: String,
    _lock: File,
}

/// Ctrl+G로 불렸을 때. 처리했으면 true, 기존 방식으로 열어야 하면 false.
pub fn handle(file: &Path) -> bool {
    // 계획이나 메모리 파일에 글을 잘못 넣지 않도록 입력창 파일만 다룬다.
    let is_prompt = file
        .file_name()
        .is_some_and(|n| n.to_string_lossy().starts_with("claude-prompt-"));
    let Ok(id) = std::env::var("HC_TERMINAL_ID") else { return false };
    if !is_prompt || !id.bytes().all(|b| b.is_ascii_alphanumeric()) || status(&id).is_none() {
        return false;
    }
    start(file, &id).unwrap_or(false)
}

fn start(file: &Path, id: &str) -> std::io::Result<bool> {
    let dir = std::env::temp_dir().join("prompt-pad").join(id);
    fs::create_dir_all(&dir)?;
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700))?;

    if File::create(dir.join("lock"))?.try_lock().is_err() {
        // 창이 이미 있다. 다 쓴 글이 있으면 옮기고, 없으면 그 창을 앞으로 부른다.
        let taken = dir.join("taken");
        if fs::rename(dir.join("pending"), &taken).is_ok() {
            let written = fs::read(&taken).and_then(|text| fs::write(file, text));
            fs::write(dir.join(if written.is_ok() { "delivered" } else { "failed" }), "")?;
        } else {
            fs::write(dir.join("focus"), "")?;
        }
        return Ok(true);
    }
    if fs::copy(file, dir.join("draft")).is_err() {
        fs::write(dir.join("draft"), "")?;
    }
    let mut child = Command::new(std::env::current_exe()?);
    child.arg("--live").arg(&dir).arg(id);
    child.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    // 터미널에서 떼어 내, Claude Code에서 누른 Ctrl+C에 창이 닫히지 않게 한다.
    unsafe {
        child.pre_exec(|| {
            libc::setsid();
            Ok(())
        })
    };
    child.spawn()?;
    Ok(true)
}

impl Live {
    /// 떼어 낸 창 쪽. 이미 다른 창이 있으면 그 창을 부르고 끝낸다.
    pub fn open(dir: PathBuf, id: String) -> Option<Self> {
        let lock = File::create(dir.join("lock")).ok()?;
        if lock.try_lock().is_err() {
            let _ = fs::write(dir.join("focus"), "");
            return None;
        }
        let live = Self { dir, id, _lock: lock };
        live.clear(&["focus", "pending", "taken", "delivered", "failed"]);
        Some(live)
    }

    pub fn draft(&self) -> PathBuf {
        self.dir.join("draft")
    }

    pub fn wants_focus(dir: &Path) -> bool {
        fs::remove_file(dir.join("focus")).is_ok()
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// 글을 Claude Code 입력창에 넣는다. 실패하면 창을 열어 둘 수 있게 이유를 돌려준다.
    pub fn deliver(&self, text: &str) -> Result<(), String> {
        const BUSY: &str = "Claude Code 입력창에 넣지 못했습니다. \
            권한 확인 창이나 기록 화면을 닫고 다시 눌러 주세요.";
        match status(&self.id) {
            None => return Err("이 창을 연 터미널을 찾을 수 없습니다. 글을 복사해 두세요.".into()),
            Some(s) if s == "blocked" => return Err(BUSY.into()),
            _ => {}
        }
        self.clear(&["taken", "delivered", "failed"]);
        let pending = self.dir.join("pending");
        fs::write(self.dir.join("part"), text)
            .and_then(|_| fs::rename(self.dir.join("part"), &pending))
            .map_err(|e| format!("저장하지 못했습니다. 글을 복사해 두세요. ({e})"))?;

        let pressed = hc(&["keys", &self.id, "ctrl+g"]).is_some();
        let deadline = Instant::now() + Duration::from_secs(if pressed { 4 } else { 0 });
        loop {
            if self.dir.join("delivered").exists() {
                return Ok(());
            }
            // 시간이 지나면 거둬들인다. 거둘 수 없으면 막 가져간 것이니 조금 더 기다린다.
            let late = Instant::now() > deadline;
            if self.dir.join("failed").exists() || (late && fs::remove_file(&pending).is_ok()) {
                return Err(BUSY.into());
            }
            if Instant::now() > deadline + Duration::from_secs(3) {
                return Err(BUSY.into());
            }
            std::thread::sleep(Duration::from_millis(30));
        }
    }

    pub fn clean(&self) {
        self.clear(&["draft", "focus", "pending", "taken", "delivered", "failed"]);
    }

    fn clear(&self, names: &[&str]) {
        for name in names {
            let _ = fs::remove_file(self.dir.join(name));
        }
    }
}

fn hc(args: &[&str]) -> Option<Vec<u8>> {
    let out = Command::new("hc").args(args).stdin(Stdio::null()).output().ok()?;
    out.status.success().then_some(out.stdout)
}

/// 터미널이 살아 있으면 상태(idle, working, blocked …)를 돌려준다.
fn status(id: &str) -> Option<String> {
    let info: serde_json::Value = serde_json::from_slice(&hc(&["get", id, "--json"])?).ok()?;
    (info["state"] == "live").then(|| info["status"].as_str().unwrap_or("").to_owned())
}
