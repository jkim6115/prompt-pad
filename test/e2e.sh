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

[[ $(uname -s) == Darwin ]] || exit 0
# 허더 안: Ctrl+G는 바로 끝나고, 다 쓰면 가짜 hc가 Ctrl+G를 다시 눌러 새 파일로 글이 온다.
mkdir "$tmp/bin"
cat >"$tmp/bin/hc" <<'HC'
#!/bin/bash
case $1 in
  get) echo "{\"state\":\"live\",\"status\":\"$(cat "$FAKE/status")\"}" ;;
  keys) echo "$*" >>"$FAKE/keys"; printf old >"$FAKE/claude-prompt-2.md"; "$FAKE_EXE" -g "$FAKE/claude-prompt-2.md:1" ;;
esac
HC
chmod +x "$tmp/bin/hc"
export FAKE=$tmp FAKE_EXE=$exe HC_TERMINAL_ID=e2e$$ PATH=$tmp/bin:$PATH
state=${TMPDIR%/}/prompt-pad/$HC_TERMINAL_ID
trap 'rm -rf "$tmp" "$state"' EXIT
echo blocked >"$tmp/status"
printf '첫 줄' >"$tmp/claude-prompt-1.md"
js='(async () => {
  const wait = (ms) => new Promise((r) => setTimeout(r, ms));
  const save = () => document.dispatchEvent(
    new KeyboardEvent("keydown", { key: "s", code: "KeyS", metaKey: true, cancelable: true }));
  document.execCommand("insertText", false, "\n둘째 줄"); save(); await wait(3000);
  if (!document.getElementById("error").hidden) document.execCommand("insertText", false, " 재시도");
  save();
})()'
start=$SECONDS
PROMPT_PAD_TEST_JS=$js "$exe" -g "$tmp/claude-prompt-1.md:1"
(( SECONDS - start < 3 )) || { echo "바로 끝나지 않았습니다" >&2; exit 1; }
sleep 4.5
[[ ! -e $tmp/keys ]] || { echo "막힌 상태에서 키를 눌렀습니다" >&2; exit 1; }
echo idle >"$tmp/status"
for _ in $(seq 40); do [[ -e $state/draft ]] || break; sleep 0.5; done
[[ $(cat "$tmp/claude-prompt-2.md") == $'첫 줄\n둘째 줄 재시도' ]] || { cat "$tmp/claude-prompt-2.md" >&2; exit 1; }
echo "허더 e2e 통과"
