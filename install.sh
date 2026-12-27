#!/bin/bash
# macOS(Apple Silicon)와 WSL용 설치 스크립트.
set -euo pipefail

base=${PROMPT_PAD_BASE:-https://github.com/jkim6115/prompt-pad/releases/latest/download}
dir=$HOME/.local/share/prompt-pad
settings=${CLAUDE_CONFIG_DIR:-$HOME/.claude}/settings.json
die() { echo "$*" >&2; exit 1; }
fetch() {
  curl -fL --progress-bar "$base/$1" -o "$2.new" || die "$1 을 내려받지 못했습니다."
  chmod +x "$2.new"
  mv -f "$2.new" "$2" || die "$2 을 바꾸지 못했습니다. 열려 있는 PromptPad 창을 닫고 다시 실행하세요."
}

mkdir -p "$dir"
code=0
if [[ $(uname -s) == Darwin ]]; then
  [[ $(uname -m) == arm64 ]] || die "Apple Silicon Mac만 지원합니다."
  fetch code-macos-arm64 "$dir/code"
  "$dir/code" --setup "$settings" "$dir/code" || code=$?
elif command -v wslpath >/dev/null && command -v powershell.exe >/dev/null; then
  appdata=$(cd /mnt/c && powershell.exe -NoProfile -Command \
    '[Console]::OutputEncoding=[Text.Encoding]::UTF8; [Console]::Write($env:LOCALAPPDATA)' </dev/null | tr -d '\r\n')
  [[ -n $appdata ]] || die "윈도우의 LOCALAPPDATA 폴더를 찾지 못했습니다."
  exe=$(wslpath -u "$appdata")/prompt-pad/code.exe
  mkdir -p "$(dirname "$exe")"
  fetch code-windows-x64.exe "$exe"
  fetch code-wsl "$dir/code"
  printf '%s\n' "$exe" >"$dir/exe-path"
  mkdir -p "$(dirname "$settings")"
  # 심볼릭 링크는 윈도우에서 못 따라갈 수 있어 실제 위치를 넘긴다.
  real=$(readlink -f "$settings")
  "$exe" --setup "$(wslpath -w "$(dirname "$real")")\\$(basename "$real")" "$dir/code" </dev/null || code=$?
else
  die "macOS와 WSL만 지원합니다. 윈도우 PowerShell에서는 install.ps1을 쓰세요."
fi

case $code in
  0) echo "설치했습니다. Claude Code를 다시 시작하고 Ctrl+G를 눌러 보세요." ;;
  3) echo "프로그램은 설치했지만 $settings 에 이미 다른 편집기가 있어 설정은 바꾸지 않았습니다."
     echo "쓰려면 env의 EDITOR를 $dir/code 로 바꾸세요." ;;
  *) die "설정을 바꾸지 못했습니다. $settings 의 env에 EDITOR를 $dir/code 로 넣어 주세요." ;;
esac
[[ -z ${VISUAL:-} ]] || echo "주의: 셸에 VISUAL=$VISUAL 이 있어 그 편집기가 먼저 열릴 수 있습니다."
