# PromptPad

Claude Code에서 `Ctrl+G`를 누르면 뜨는 작은 글쓰기 창입니다.
Enter는 그냥 줄바꿈이고, 글을 쓰는 동안 터미널의 대화가 그대로 보입니다.

| 환경 | 상태 |
|---|---|
| macOS (Apple Silicon) | 지원 |
| Windows PowerShell (x64) | 실제 PC의 Claude Code에서는 아직 미확인 |
| WSL | 아직 미확인. 윈도우용 창을 불러 씁니다 |

일반 리눅스 데스크톱, 인텔 Mac, ARM 윈도우는 지원하지 않습니다.

## 설치

macOS, WSL:

```bash
curl -fsSL https://raw.githubusercontent.com/jkim6115/prompt-pad/main/install.sh | bash
```

Windows PowerShell:

```powershell
irm https://raw.githubusercontent.com/jkim6115/prompt-pad/main/install.ps1 | iex
```

프로그램을 받고 Claude Code의 `settings.json`에 `EDITOR`를 추가합니다.
기존 설정은 `settings.json.prompt-pad-backup`에 백업하고, 이미 다른 편집기가 지정되어 있으면 바꾸지 않습니다.
설치한 뒤 Claude Code를 다시 시작하세요. 업데이트할 때도 같은 명령을 실행합니다.

## 사용법

| macOS | Windows, WSL | 동작 |
|---|---|---|
| `Ctrl+G` | `Ctrl+G` | Claude Code 입력창에서 글쓰기 창 열기 |
| `Enter` | `Enter` | 줄바꿈 |
| `@` | `@` | 파일 찾기. `Enter`나 `Tab`으로 고르고 `Esc`로 닫기 |
| `Cmd+Enter`, `Cmd+S` | `Ctrl+Enter`, `Ctrl+S` | 저장하고 입력창으로 돌아가기 |

창을 그냥 닫아도 저장됩니다. 돌아온 글은 입력창에서 Enter를 눌러 보냅니다.
저장하지 못하면 창이 닫히지 않습니다. 이때 창을 한 번 더 닫으면 글을 클립보드에 복사하고 닫습니다.

`.gitignore`에 있는 파일은 `@` 목록에 나오지 않습니다.
홈 폴더에서 Claude Code를 실행했다면 `@폴더/`처럼 한 단계씩 찾습니다.

### 허더 안에서 (macOS)

[허더](https://herdr.dev)의 `hc` 터미널에서는 글쓰기 창이 떠 있어도 Claude Code가 멈추지 않습니다.
대화를 스크롤하거나 답변이 나오는 것을 보면서 쓸 수 있습니다.

- 창을 띄워 둔 채 입력창에 직접 친 글은 글쓰기 창의 글로 바뀝니다.
- 권한 확인 창이 떠 있으면 글을 넣지 못합니다. 이때는 창이 닫히지 않으니, 확인 창을 닫고 다시 저장하세요.

다른 터미널에서는 글쓰기 창을 닫을 때까지 Claude Code가 멈춥니다.

## 제거

`settings.json`의 `env`에서 `EDITOR`를 지우고 설치 폴더를 삭제합니다.

- macOS, WSL: `~/.local/share/prompt-pad`
- Windows, WSL: `%LOCALAPPDATA%\prompt-pad`

## 실행 파일 이름이 `code`인 이유

Claude Code는 편집기 실행 파일 이름을 보고 별도 창 편집기인지 판단합니다.
다른 이름이면 편집기가 열린 동안 대화 화면이 가려집니다.
`code`이면 VS Code로 여겨 대화를 그대로 두고, 파일을 `-g 파일:줄` 형식으로 넘깁니다.

문서에 없는 동작이라 Claude Code가 업데이트되면 달라질 수 있습니다. (macOS 2.1.358에서 확인)

## 개발

Rust가 필요합니다. 화면은 `ui/`, 프로그램은 `src-tauri/`에 있습니다.

```bash
cd src-tauri
cargo build --release              # target/release/code
cargo test
cargo build --features selftest && ../test/e2e.sh   # 실제 창을 띄우는 시험
node --test ../test/complete.test.js
```

`v`로 시작하는 태그를 올리면 GitHub이 빌드해서 배포합니다.

## 라이선스

[MIT](LICENSE)
