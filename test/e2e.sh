#!/bin/bash
# 실제 창을 띄워 시험한다. 먼저: cargo build --features selftest (src-tauri에서)
set -euo pipefail
cd "$(dirname "$0")/.."
exe=$PWD/src-tauri/target/debug/code
[[ -e $exe.exe ]] && exe=$exe.exe
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/project/src"
echo x >"$tmp/project/src/hello world.txt"; echo x >"$tmp/project/src/main.rs"
echo x >"$tmp/project/skip.log"; echo '*.log' >"$tmp/project/.gitignore"

js='(async () => {
  const wait = (ms) => new Promise((r) => setTimeout(r, ms));
  const key = (k, code, extra) => document.dispatchEvent(
    new KeyboardEvent("keydown", { key: k, code, bubbles: true, cancelable: true, ...extra }));
  const type = (t) => document.execCommand("insertText", false, t);
  type("\n둘째 줄\n@skip"); await wait(1500);
  const ignored = document.getElementById("files").hidden;
  type(" "+(ignored ? "숨김" : "보임")+" @main"); await wait(500); key("Enter", "Enter");
  type("@hello"); await wait(500); key("Tab", "Tab");
  key("Escape", "Escape");
  key("Enter", "Enter", { ctrlKey: true });
})()'

run() { # 인자… : 40초 안에 스스로 닫혀야 한다
  ( cd "$tmp/project" && PROMPT_PAD_TEST_JS=$js exec "$exe" "$@" ) & local pid=$!
  for _ in $(seq 80); do kill -0 $pid 2>/dev/null || { wait $pid; return; }; sleep 0.5; done
  kill $pid; echo "창이 닫히지 않았습니다" >&2; return 1
}
file=$tmp/prompt.md
native=$file; command -v cygpath >/dev/null && native=$(cygpath -w "$file")
printf '첫 줄' >"$file"
run -g "$native:1"
want=$'첫 줄\n둘째 줄\n@skip 숨김 @src/main.rs @"src/hello world.txt" '
got=$(cat "$file"; printf .)
[[ $got == "$want." ]] || { printf '다릅니다:\n%s\n' "$got" >&2; exit 1; }
echo "e2e 통과"
