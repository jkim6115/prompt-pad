# 윈도우 PowerShell용 설치 스크립트.
& {
  $ErrorActionPreference = 'Stop'
  $ProgressPreference = 'SilentlyContinue'
  [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

  $base = if ($env:PROMPT_PAD_BASE) { $env:PROMPT_PAD_BASE } else { 'https://github.com/jkim6115/prompt-pad/releases/latest/download' }
  $dir = Join-Path $env:LOCALAPPDATA 'prompt-pad'
  $exe = Join-Path $dir 'code.exe'
  $config = if ($env:CLAUDE_CONFIG_DIR) { $env:CLAUDE_CONFIG_DIR } else { Join-Path $env:USERPROFILE '.claude' }
  $settings = Join-Path $config 'settings.json'

  New-Item -ItemType Directory -Force $dir | Out-Null
  Invoke-WebRequest -UseBasicParsing "$base/code-windows-x64.exe" -OutFile "$exe.new"
  try { Move-Item -Force "$exe.new" $exe }
  catch { throw '열려 있는 PromptPad 창이 있으면 닫고 다시 실행하세요.' }

  # 편집기 경로에 공백이 있으면 Claude Code가 열지 못할 수 있어 짧은 경로를 쓴다.
  $editor = $exe
  if ($editor -match '\s') { $editor = (New-Object -ComObject Scripting.FileSystemObject).GetFile($exe).ShortPath }
  if ($editor -match '\s') { Write-Warning "경로에 공백이 있어 열리지 않을 수 있습니다: $editor" }
  # 짧은 경로는 파일 이름이 대문자일 수 있다. Claude Code는 code라는 이름을 본다.
  $editor = (Join-Path (Split-Path $editor) 'code.exe') -replace '\\', '/'

  $p = Start-Process $exe -ArgumentList '--setup', "`"$settings`"", "`"$editor`"" -Wait -PassThru
  switch ($p.ExitCode) {
    0 { Write-Host '설치했습니다. Claude Code를 다시 시작하고 Ctrl+G를 눌러 보세요.' }
    3 { Write-Host "프로그램은 설치했지만 $settings 에 이미 다른 편집기가 있어 설정은 바꾸지 않았습니다.`n쓰려면 env의 EDITOR를 $editor 로 바꾸세요." }
    default { throw "설정을 바꾸지 못했습니다. $settings 의 env에 EDITOR를 $editor 로 넣어 주세요." }
  }
  if ($env:VISUAL) { Write-Warning "VISUAL=$env:VISUAL 이 있어 그 편집기가 먼저 열릴 수 있습니다." }
}
