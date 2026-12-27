// PromptPad: Claude Code의 Ctrl+G로 열리는 작은 글쓰기 창.
// 사용: promptpad <파일>   창을 닫을 때까지 기다렸다가 끝난다.
// Enter = 줄바꿈, Cmd+Enter / Cmd+S / 창 닫기 = 저장하고 돌아가기.
import AppKit

final class PadTextView: NSTextView {
    // 메뉴 단축키보다 먼저 받아서, 한글 조합 중인 글자도 확정한 뒤 닫는다.
    override func performKeyEquivalent(with event: NSEvent) -> Bool {
        let mods = event.modifierFlags.intersection([.command, .shift, .option, .control])
        if mods == .command, event.keyCode == 36 || event.keyCode == 76 {
            window?.performClose(nil)
            return true
        }
        return super.performKeyEquivalent(with: event)
    }
}

final class App: NSObject, NSApplicationDelegate, NSWindowDelegate {
    let url: URL
    let original: String
    let previousApp = NSWorkspace.shared.frontmostApplication
    var window: NSWindow!
    var textView: PadTextView!

    init(url: URL, original: String) {
        self.url = url
        self.original = original
    }

    func applicationDidFinishLaunching(_ note: Notification) {
        buildMenu()

        let frame = NSRect(x: 0, y: 0, width: 640, height: 360)
        window = NSWindow(contentRect: frame,
                          styleMask: [.titled, .closable, .resizable],
                          backing: .buffered, defer: false)
        window.title = "Claude에게 쓰기  ·  ⌘Enter 완료"
        window.level = .floating
        window.collectionBehavior = [.moveToActiveSpace, .fullScreenAuxiliary]
        window.minSize = NSSize(width: 320, height: 160)
        window.isReleasedWhenClosed = false
        window.delegate = self

        let scroll = NSScrollView(frame: frame)
        scroll.hasVerticalScroller = true
        scroll.autoresizingMask = [.width, .height]

        textView = PadTextView(frame: frame)
        textView.autoresizingMask = [.width]
        textView.isVerticallyResizable = true
        textView.maxSize = NSSize(width: CGFloat.greatestFiniteMagnitude,
                                  height: CGFloat.greatestFiniteMagnitude)
        textView.textContainer?.widthTracksTextView = true
        textView.textContainerInset = NSSize(width: 12, height: 12)
        textView.font = .systemFont(ofSize: 15)
        textView.isRichText = false
        textView.allowsUndo = true
        textView.usesFindBar = true
        // 코드나 명령어가 바뀌지 않도록 자동 교정을 끈다.
        textView.isAutomaticQuoteSubstitutionEnabled = false
        textView.isAutomaticDashSubstitutionEnabled = false
        textView.isAutomaticTextReplacementEnabled = false
        textView.isAutomaticSpellingCorrectionEnabled = false
        textView.string = original
        scroll.documentView = textView
        window.contentView = scroll

        window.center()
        window.setFrameAutosaveName("PromptPad")
        window.makeFirstResponder(textView)
        let end = NSRange(location: (original as NSString).length, length: 0)
        textView.setSelectedRange(end)
        textView.scrollRangeToVisible(end)

        window.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
    }

    // 어떤 방법으로 닫아도 저장한다. 저장에 실패하면 닫지 않아 글이 사라지지 않는다.
    func save() -> Bool {
        textView.inputContext?.discardMarkedText()
        textView.unmarkText()
        guard textView.string != original else { return true }
        do {
            // 원래 파일에 그대로 써서 권한을 유지한다.
            try textView.string.write(to: url, atomically: false, encoding: .utf8)
            return true
        } catch {
            NSAlert(error: error).runModal()
            return false
        }
    }

    func windowShouldClose(_ sender: NSWindow) -> Bool { save() }

    func windowWillClose(_ note: Notification) {
        previousApp?.activate()
        // 터미널로 초점이 돌아갈 시간을 잠깐 준다.
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.05) { exit(0) }
    }

    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
        save() ? .terminateNow : .terminateCancel
    }

    func buildMenu() {
        func submenu(_ title: String, _ items: [(String, Selector, String)]) -> NSMenuItem {
            let menu = NSMenu(title: title)
            for (name, action, key) in items {
                menu.addItem(withTitle: name, action: action, keyEquivalent: key)
            }
            let item = NSMenuItem()
            item.submenu = menu
            return item
        }
        let main = NSMenu()
        main.addItem(submenu("PromptPad", [
            ("완료", #selector(NSWindow.performClose(_:)), "s"),
            ("닫기", #selector(NSWindow.performClose(_:)), "w"),
            ("종료", #selector(NSApplication.terminate(_:)), "q"),
        ]))
        main.addItem(submenu("편집", [
            ("실행 취소", Selector(("undo:")), "z"),
            ("다시 실행", Selector(("redo:")), "Z"),
            ("오려두기", #selector(NSText.cut(_:)), "x"),
            ("복사", #selector(NSText.copy(_:)), "c"),
            ("붙여넣기", #selector(NSText.paste(_:)), "v"),
            ("모두 선택", #selector(NSText.selectAll(_:)), "a"),
        ]))
        NSApp.mainMenu = main
    }
}

guard var path = CommandLine.arguments.dropFirst().last else {
    FileHandle.standardError.write(Data("사용: promptpad <파일>\n".utf8))
    exit(2)
}
// 실행 파일 이름이 code라서 Claude Code가 VS Code 형식(-g 파일:줄[:칸])으로 넘긴다.
if !FileManager.default.fileExists(atPath: path),
   let suffix = path.range(of: #"(:\d+){1,2}$"#, options: .regularExpression) {
    path.removeSubrange(suffix)
}
let url = URL(fileURLWithPath: path)
var original = ""
if FileManager.default.fileExists(atPath: path) {
    guard let text = try? String(contentsOf: url, encoding: .utf8) else {
        FileHandle.standardError.write(Data("파일을 읽을 수 없습니다: \(path)\n".utf8))
        exit(1)
    }
    original = text
}

let app = NSApplication.shared
app.setActivationPolicy(.accessory)
let delegate = App(url: url, original: original)
app.delegate = delegate
app.run()
