# PromptPad

Claude Code에서 `Ctrl+G`를 누르면 뜨는 작은 macOS 글쓰기 창입니다.
Enter는 그냥 줄바꿈이고, 글을 쓰는 동안 터미널의 대화가 그대로 보입니다.

## 설치

macOS와 Swift 컴파일러(`xcode-select --install`)가 필요합니다.

```bash
git clone https://github.com/jkim6115/prompt-pad.git ~/prompt-pad
~/prompt-pad/build.sh
```

`~/.claude/settings.json`에 추가합니다. 경로는 전체 경로로 적습니다.

```json
{
  "env": {
    "EDITOR": "/Users/<사용자>/prompt-pad/bin/code"
  }
}
```

Claude Code를 다시 시작합니다.

## 사용법

| 키 | 동작 |
|---|---|
| `Ctrl+G` | Claude Code 입력창에서 글쓰기 창 열기 |
| `Enter` | 줄바꿈 |
| `Cmd+Enter`, `Cmd+S`, 창 닫기 | 저장하고 입력창으로 돌아가기 |

돌아온 글은 입력창에서 Enter를 눌러 보냅니다.

## 실행 파일 이름이 `code`인 이유

Claude Code는 편집기 실행 파일 이름을 보고 별도 창 편집기인지 판단합니다.
다른 이름이면 편집기가 열린 동안 대화 화면이 가려집니다.
`code`이면 VS Code로 여겨 대화를 그대로 두고, 파일을 `-g 파일:줄` 형식으로 넘깁니다.

문서에 없는 동작이라 Claude Code가 업데이트되면 달라질 수 있습니다. (2.1.358에서 확인)

## 라이선스

[MIT](LICENSE)
