#if TEST_TOOLS
import AppKit

/// Drives the top strip's double-click from a file, for OB-WIN-1-FE checks. APP_TITLEBAR_PROBE names
/// the file; each new line of text runs once. Points are in window points from the top left.
/// "dbl 150 20" sends two quick clicks through the app's event path, as a real double-click arrives.
/// "state" logs the window and the model. Settings come from
/// APP_TITLEBAR_SETTING (see `TitleBarAction`).
@MainActor
enum TitleBarProbe {
    static func runIfRequested(model: AppModel) async {
        guard let file = ProcessInfo.processInfo.environment["APP_TITLEBAR_PROBE"] else { return }
        // A store in /tmp, or the restart check's copy in a folder named openboard-uat (UAT TC-13).
        guard let store = ProcessInfo.processInfo.environment["APP_STORE"],
              Launch.isTemporary(store) || store.contains("/openboard-uat") else {
            log("refused: set APP_STORE to a path in /tmp")
            exit(1)
        }
        var last = ""
        while true {
            try? await Task.sleep(for: .milliseconds(200))
            guard let text = try? String(contentsOfFile: file, encoding: .utf8)
                .trimmingCharacters(in: .whitespacesAndNewlines), text != last, !text.isEmpty,
                let window = NSApp.windows.first(where: { $0.contentView != nil && $0.canBecomeMain }) else { continue }
            last = text
            for line in text.split(separator: "\n") where !line.hasPrefix("#") {
                await run(line.split(separator: " ").map(String.init), window: window, model: model)
            }
            log("done")
        }
    }

    private static func run(_ parts: [String], window: NSWindow, model: AppModel) async {
        let number = { (index: Int) in parts.count > index ? Double(parts[index]) ?? 0 : 0 }
        switch parts.first {
        case "click", "dbl", "triple":
            // "click x y" is one click; "dbl x y" two quick clicks (counts 1 and 2); "triple" three.
            let point = NSPoint(x: number(1), y: (window.contentView?.bounds.height ?? 0) - number(2))
            let clicks = parts[0] == "click" ? 1 : parts[0] == "dbl" ? 2 : 3
            log("\(parts[0]) at \(number(1)),\(number(2))")
            for count in 1...clicks {
                for kind in [NSEvent.EventType.leftMouseDown, .leftMouseUp] {
                    guard let event = NSEvent.mouseEvent(with: kind, location: point, modifierFlags: [],
                                                         timestamp: ProcessInfo.processInfo.systemUptime,
                                                         windowNumber: window.windowNumber, context: nil,
                                                         eventNumber: 0, clickCount: count, pressure: kind == .leftMouseDown ? 1 : 0)
                    else { continue }
                    // Through the app, as a real click arrives, so the window watcher sees it too.
                    NSApp.sendEvent(event)
                    try? await Task.sleep(for: .milliseconds(30))
                }
            }
            try? await Task.sleep(for: .milliseconds(900))
        case "wait":
            try? await Task.sleep(for: .milliseconds(Int(number(1))))
        case "home": model.destination = .home
        case "project":
            let index = Int(number(1))
            if model.projects.indices.contains(index) { model.destination = .project(model.projects[index].id) }
            if parts.count > 2, let tab = ProjectTab(rawValue: parts[2]) { model.projectTab = tab }
        case "sidebar": model.isSidebarVisible = parts.count > 1 && parts[1] == "on"
        case "brainstorm": model.toggleBrainstorm()
        case "escape":
            model.isSearching = false
            model.renamingProjectID = nil
        case "fullscreen":
            window.toggleFullScreen(nil)
            try? await Task.sleep(for: .milliseconds(1500))
        case "setframe":
            window.setFrame(NSRect(x: number(1), y: number(2), width: number(3), height: number(4)), display: true)
        case "unminimize":
            window.deminiaturize(nil)
            try? await Task.sleep(for: .milliseconds(800))
        case "greenbutton":
            window.standardWindowButton(.zoomButton)?.performClick(nil)
            try? await Task.sleep(for: .milliseconds(1500))
        case "state":
            let screen = window.screen
            let close = window.standardWindowButton(.closeButton)
            let center = close.map { $0.convert(NSPoint(x: $0.bounds.midX, y: $0.bounds.midY), to: nil) }
            let fromTop = center.map { String(format: "%.1f,%.1f", $0.x, window.frame.height - $0.y) } ?? "none"
            log("state frame=\(NSStringFromRect(window.frame)) visible=\(screen.map { NSStringFromRect($0.visibleFrame) } ?? "nil") "
                + "zoomed=\(window.isZoomed) mini=\(window.isMiniaturized) full=\(window.styleMask.contains(.fullScreen)) "
                + "lights=\(fromTop) sidebar=\(model.isSidebarVisible) search=\(model.isSearching) "
                + "renaming=\(model.renamingProjectID != nil) brainstorm=\(model.isBrainstorming) tab=\(model.projectTab.rawValue) "
                + "home=\(model.destination == .home) boardZoom=\(model.boardEditor.zoom) iconPopover=\(model.iconEditorProjectID != nil) "
                + "autosave=\(window.frameAutosaveName)")
        default:
            log("unknown \(parts)")
        }
    }

    private static func log(_ text: String) {
        FileHandle.standardError.write(Data("TBPROBE \(text)\n".utf8))
    }
}
#endif
