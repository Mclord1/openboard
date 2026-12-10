#if TEST_TOOLS
import AppKit

/// Drives the whiteboard's zoom from a file, so a person or a script can watch what the screen
/// really shows. APP_ZOOM_PROBE names the file. "2.5" zooms to 250%; "pinch 0.2 30" sends a real
/// pinch of 30 steps through AppKit and logs FAIL if the zoom ever leaves 10% to 400%.
@MainActor
enum ZoomProbe {
    static func runIfRequested(model: AppModel) async {
        guard let file = ProcessInfo.processInfo.environment["APP_ZOOM_PROBE"] else { return }
        guard let store = ProcessInfo.processInfo.environment["APP_STORE"], Launch.isTemporary(store) else {
            FileHandle.standardError.write(Data("PROBE refused: set APP_STORE to a path in /tmp\n".utf8))
            exit(1)
        }
        var last = ""
        while true {
            try? await Task.sleep(for: .milliseconds(250))
            guard let text = try? String(contentsOfFile: file, encoding: .utf8)
                .trimmingCharacters(in: .whitespacesAndNewlines), text != last,
                let canvas = model.boardEditor.canvas else { continue }
            last = text
            let scroll = canvas.scrollView
            if text.hasPrefix("pinch") {
                // "pinch <delta> <steps> [hold]": a real magnify gesture, through AppKit's own pinch path.
                let parts = text.split(separator: " ")
                let delta = Double(parts[1]) ?? 0.05
                let steps = Int(parts[2]) ?? 20
                let hold = parts.count > 3
                func send(_ phase: Int64, _ value: Double) {
                    guard let cg = CGEvent(source: nil) else { return }
                    cg.type = CGEventType(rawValue: 29)!
                    // A new event sits where the pointer is, as a real pinch does.
                    cg.setIntegerValueField(CGEventField(rawValue: 110)!, value: 8)
                    cg.setIntegerValueField(CGEventField(rawValue: 132)!, value: phase)
                    cg.setDoubleValueField(CGEventField(rawValue: 113)!, value: value)
                    guard let event = NSEvent(cgEvent: cg) else { return }
                    scroll.magnify(with: event)
                    let range = scroll.minMagnification...scroll.maxMagnification
                    let state = range.contains(scroll.magnification) ? "ok" : "FAIL past the limit"
                    // Held at a limit, the view should not move at all.
                    let origin = scroll.contentView.bounds.origin
                    FileHandle.standardError.write(Data(String(format: "PROBE after zoom=%.4f view=%.1f,%.1f %@\n",
                                                               scroll.magnification, origin.x, origin.y, state).utf8))
                }
                send(1, 0)  // CG phase 1 is began, 2 is changed, 4 is ended.
                for _ in 0..<steps {
                    try? await Task.sleep(for: .milliseconds(16))
                    send(2, delta)
                }
                if !hold { send(4, 0) }
                FileHandle.standardError.write(Data("PROBE pinch zoom=\(scroll.magnification)\n".utf8))
                continue
            }
            guard let zoom = Double(text.split(separator: " ").first ?? "") else { continue }
            let live = text.contains("live")
            if live { NotificationCenter.default.post(name: NSScrollView.willStartLiveMagnifyNotification, object: scroll) }
            let middle = scroll.documentVisibleRect
            scroll.setMagnification(zoom, centeredAt: CGPoint(x: middle.midX, y: middle.midY))
            if !live { canvas.zoomSettled() }
            FileHandle.standardError.write(Data("PROBE zoom=\(scroll.magnification) live=\(live)\n".utf8))
        }
    }
}
#endif
