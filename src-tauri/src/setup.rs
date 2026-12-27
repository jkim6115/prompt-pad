//! code --setup: Claude Code의 settings.json에 EDITOR를 넣는다.
use serde_json::{json, Value};
use std::path::Path;

pub const OK: i32 = 0;
pub const FAILED: i32 = 1;
pub const OTHER_EDITOR: i32 = 3;

pub fn run(settings: &Path, editor: &str) -> i32 {
    match apply(settings, editor) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("{}: {e}", settings.display());
            FAILED
        }
    }
}

fn apply(settings: &Path, editor: &str) -> Result<i32, String> {
    let old = match std::fs::read_to_string(settings) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(e.to_string()),
    };
    let text = old.as_deref().unwrap_or("").trim_start_matches('\u{feff}');
    let mut root: Value = if text.trim().is_empty() {
        json!({})
    } else {
        serde_json::from_str(text).map_err(|e| e.to_string())?
    };
    let env = root
        .as_object_mut()
        .ok_or("JSON 객체가 아닙니다")?
        .entry("env")
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .ok_or("env가 JSON 객체가 아닙니다")?;

    // Claude Code는 VISUAL을 EDITOR보다 먼저 본다.
    for key in ["VISUAL", "EDITOR"] {
        match env.get(key).and_then(Value::as_str) {
            Some(current) if current == editor => return Ok(OK),
            Some(current) if !current.is_empty() => {
                eprintln!("이미 {key}={current} 로 지정되어 있습니다.");
                return Ok(OTHER_EDITOR);
            }
            _ => {}
        }
    }
    env.insert("EDITOR".into(), json!(editor));

    if let Some(old) = &old {
        let mut backup = settings.as_os_str().to_owned();
        backup.push(".prompt-pad-backup");
        std::fs::write(backup, old).map_err(|e| e.to_string())?;
    } else if let Some(dir) = settings.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let new = serde_json::to_string_pretty(&root).map_err(|e| e.to_string())? + "\n";
    std::fs::write(settings, new).map_err(|e| e.to_string())?;
    Ok(OK)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(name: &str, before: Option<&str>, code: i32) -> String {
        let dir = std::env::temp_dir().join(format!("prompt-pad-{}-{name}", std::process::id()));
        let file = dir.join("settings.json");
        if let Some(text) = before {
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(&file, text).unwrap();
        }
        assert_eq!(run(&file, "/x/code"), code);
        let after = std::fs::read_to_string(&file).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        after
    }

    #[test]
    fn creates_missing_file() {
        assert!(check("new", None, OK).contains("\"EDITOR\": \"/x/code\""));
    }

    #[test]
    fn keeps_other_settings_in_order() {
        let after = check("keep", Some("\u{feff}{\"z\":1,\"env\":{\"A\":\"b\"},\"a\":2}"), OK);
        let (z, env, a) = (after.find("\"z\""), after.find("\"A\""), after.find("\"a\""));
        assert!(z.is_some() && z < env && env < a && after.contains("/x/code"));
    }

    #[test]
    fn leaves_other_editor_and_broken_json_alone() {
        for (name, text, code) in [
            ("other", "{\"env\":{\"EDITOR\":\"vim\"}}", OTHER_EDITOR),
            ("visual", "{\"env\":{\"VISUAL\":\"vim\"}}", OTHER_EDITOR),
            ("broken", "{oops", FAILED),
        ] {
            assert_eq!(check(name, Some(text), code), text);
        }
    }
}
