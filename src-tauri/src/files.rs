//! @파일 자동완성에 쓸 파일 목록.
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const MAX_FILES: usize = 50_000;

/// 홈 폴더나 그 위에서는 전체를 훑지 않는다. 느리고, macOS가 접근 권한을 물을 수 있다.
pub fn is_project(root: &Path) -> bool {
    match std::env::home_dir() {
        Some(home) => !home.starts_with(root),
        None => root.parent().is_some(),
    }
}

/// .gitignore를 지키며 프로젝트 파일을 모은다.
pub fn walk(root: &Path) -> Vec<String> {
    let deadline = Instant::now() + Duration::from_secs(3);
    ignore::WalkBuilder::new(root)
        .hidden(false)
        .require_git(false)
        .filter_entry(|e| e.file_name() != ".git")
        .build()
        .take_while(|_| Instant::now() < deadline)
        .flatten()
        .filter(|e| e.file_type().is_some_and(|t| t.is_file()))
        .filter_map(|e| Some(slashes(e.path().strip_prefix(root).ok()?)))
        .take(MAX_FILES)
        .collect()
}

/// WSL 스크립트가 만든 목록을 읽는다. 스크립트는 다 쓴 뒤에 이 이름으로 옮긴다.
pub fn read_list(list: &Path) -> Vec<String> {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Ok(bytes) = std::fs::read(list) {
            return String::from_utf8_lossy(&bytes)
                .split('\0')
                .filter(|s| !s.is_empty())
                .take(MAX_FILES)
                .map(str::to_owned)
                .collect();
        }
        if Instant::now() > deadline {
            return Vec::new();
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// 폴더 하나의 내용. 하위 폴더는 끝에 /를 붙인다.
pub fn list_dir(root: &Path, dir: &str) -> Vec<String> {
    let path: PathBuf = root.join(dir);
    let Ok(entries) = std::fs::read_dir(path) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .map(|e| {
            let is_dir = e.path().is_dir();
            let name = e.file_name().to_string_lossy().into_owned();
            format!("{dir}{name}{}", if is_dir { "/" } else { "" })
        })
        .collect();
    names.sort();
    names
}

fn slashes(path: &Path) -> String {
    let s = path.to_string_lossy();
    if cfg!(windows) { s.replace('\\', "/") } else { s.into_owned() }
}
