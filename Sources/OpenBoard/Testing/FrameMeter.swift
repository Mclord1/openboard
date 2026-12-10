#if TEST_TOOLS
// Only in builds with test tools (./build.sh); shipped builds (--dmg) leave it out.
import AppKit
import OpenBoardCore

/// Counts frames while a scripted pan, zoom or drag runs on a full whiteboard.
///
/// With `APP_FRAMES=1` and a store in /tmp, it fills the third sample project's board with 800 items,
/// opens it, and logs how long that took. Then it runs each part for 10 seconds and logs
/// `FRAMES <part> total=… slow=… kept=…%`. `APP_FRAMES_RATE=60` asks the display link for 60 frames a
/// second, which only lowers how often the app is asked to draw. The screen itself still runs at its
/// own rate.
///
/// A frame is slow when it arrives more than half a frame late. Kept is the share of the frames the
/// screen asked for that came on time. The motion runs inside the same display link, so the app's own
/// work each frame is what gets measured. The window server's share of the work is not.
@MainActor
final class FrameMeter: NSObject {
    private var link: CADisplayLink?
    private var last: CFTimeInterval = 0
    private var start: CFTimeInterval = 0
    private var interval: CFTimeInterval = 1.0 / 120
    private var delivered = 0
    private var slow = 0
    private var step: (Double) -> Void = { _ in }
    private var finished: CheckedContinuation<Bool, Never>?
    private var length = 10.0
    private let rate: Float?

    init(rate: Float?) {
        self.rate = rate
    }

    /// Calls `step` every frame for `seconds` with the time since the start, then logs the count.
    /// When the screen sends no frames (locked or asleep), it falls back to a timer and counts the
    /// app's own work per frame instead, and says so in the log line.
    func run(_ part: String, on view: NSView, seconds: Double, step: @escaping (Double) -> Void) async {
        self.step = step
        length = seconds
        delivered = 0
        slow = 0
        last = 0
        let link = view.displayLink(target: self, selector: #selector(tick(_:)))
        if let rate { link.preferredFrameRateRange = CAFrameRateRange(minimum: rate, maximum: rate, preferred: rate) }
        link.add(to: .main, forMode: .common)
        self.link = link
        let gotFrames = await withCheckedContinuation { (done: CheckedContinuation<Bool, Never>) in
            finished = done
            Task { @MainActor [weak self] in
                try? await Task.sleep(for: .seconds(1.5))
                guard let self, self.last == 0, let waiting = self.finished else { return }
                self.link?.invalidate()
                self.link = nil
                self.finished = nil
                waiting.resume(returning: false)
            }
        }
        if !gotFrames {
            await runOnTimer(part, seconds: seconds)
            return
        }
        let elapsed = last - start
        let expected = max(1, Int((elapsed / interval).rounded()))
        let onTime = min(delivered - slow, expected)
        let kept = Double(onTime) / Double(expected) * 100
        let hz = Int((1 / interval).rounded())
        Self.log(String(format: "FRAMES %@ total=%d slow=%d delivered=%d kept=%.1f%% rate=%dHz mode=display", part, expected,
                        expected - onTime, delivered, kept, hz))
    }

    /// No display frames: step on a timer and time the app's work for each frame, including handing the
    /// layer changes to the window server. A frame is slow when that work alone overruns the frame.
    private func runOnTimer(_ part: String, seconds: Double) async {
        let hz = Double(rate ?? 120)
        let budget = 1 / hz
        let frames = Int(seconds * hz)
        var slowFrames = 0
        var worst = 0.0
        for frame in 0..<frames {
            let began = CACurrentMediaTime()
            step(Double(frame) * budget)
            CATransaction.flush()
            let work = CACurrentMediaTime() - began
            worst = max(worst, work)
            if work > budget {
                slowFrames += 1
                if ProcessInfo.processInfo.environment["APP_FRAMES_DEBUG"] != nil {
                    Self.log(String(format: "SLOW %@ frame %d %.1fms", part, frame, work * 1000))
                }
            }
            let rest = budget - work
            if rest > 0 { try? await Task.sleep(for: .seconds(rest)) } else { await Task.yield() }
        }
        let kept = Double(frames - slowFrames) / Double(max(frames, 1)) * 100
        Self.log(String(format: "FRAMES %@ total=%d slow=%d kept=%.1f%% rate=%dHz worst=%.1fms mode=timer (no screen frames: app work only)",
                        part, frames, slowFrames, kept, Int(hz), worst * 1000))
    }

    @objc private func tick(_ link: CADisplayLink) {
        let now = link.timestamp
        if last == 0 {
            start = now
            last = now
            // The time between frames the display link was set to, at the screen's rate or the cap.
            interval = max(link.targetTimestamp - link.timestamp, 1.0 / 240)
            step(0)
            return
        }
        delivered += 1
        if now - last > interval * 1.5 { slow += 1 }
        last = now
        let elapsed = now - start
        if elapsed >= length {
            link.invalidate()
            self.link = nil
            finished?.resume(returning: true)
            finished = nil
            return
        }
        step(elapsed)
    }

    // MARK: The run

    static func runIfRequested(model: AppModel) async {
        guard ProcessInfo.processInfo.environment["APP_FRAMES"] != nil else { return }
        guard let store = ProcessInfo.processInfo.environment["APP_STORE"], Launch.isTemporary(store) else {
            log("FRAMES refused: set APP_STORE to a path in /tmp")
            exit(1)
        }
        let rate = ProcessInfo.processInfo.environment["APP_FRAMES_RATE"].flatMap(Float.init)
        NSApp.activate()
        try? await Task.sleep(for: .milliseconds(800))
        guard let window = NSApp.windows.first(where: { $0.isVisible && $0.canBecomeMain }),
              model.projects.count >= 3 else {
            log("FRAMES no window or no sample projects (set APP_SEED=1)")
            exit(1)
        }
        window.setContentSize(NSSize(width: 1500, height: 900))
        window.makeKeyAndOrderFront(nil)
        let project = model.projects[2]
        do {
            if try model.store.boardItems(projectId: project.id).isEmpty {
                try SeedData.fillBigBoard(of: project.id, in: model.store)
            }
        } catch {
            log("FRAMES seed failed: \(error)")
            exit(1)
        }
        model.destination = .project(project.id)
        model.projectTab = .workItems
        try? await Task.sleep(for: .milliseconds(600))

        // Open the board and wait until all 800 items have layers and one frame has been drawn.
        let opened = CACurrentMediaTime()
        model.projectTab = .whiteboard
        var canvas: BoardCanvas?
        while CACurrentMediaTime() - opened < 10 {
            if let shown = model.boardEditor.canvas, shown.shownCount == model.boardItems.count, shown.shownCount > 0 {
                canvas = shown
                break
            }
            await Task.yield()
            try? await Task.sleep(for: .milliseconds(1))
        }
        guard let canvas else {
            log("FRAMES board did not open")
            exit(1)
        }
        let built = CACurrentMediaTime() - opened
        let meter = FrameMeter(rate: rate)
        CATransaction.flush()
        let handed = CACurrentMediaTime() - opened
        log(String(format: "FRAMES open items=%d layers=%.0fms handed-to-screen=%.0fms", canvas.shownCount, built * 1000,
                   handed * 1000))
        try? await Task.sleep(for: .milliseconds(800))

        let center = NotificationCenter.default
        let scroll = canvas.scrollView
        let only = ProcessInfo.processInfo.environment["APP_FRAMES_ONLY"].map { Set($0.split(separator: ",").map(String.init)) }
        func runs(_ part: String) -> Bool { only?.contains(part) ?? true }

        if runs("pan") {
        // Pan: circles across the board at 100%, about 1,600 points a second.
        canvas.setViewport(BoardViewport(centerX: 3_500, centerY: 2_500, zoom: 1))
        canvas.zoomSettled()
        try? await Task.sleep(for: .milliseconds(800))
        center.post(name: NSScrollView.willStartLiveScrollNotification, object: scroll)
        await meter.run("pan", on: canvas, seconds: 10) { t in
            canvas.setViewport(BoardViewport(centerX: 3_500 + 2_500 * cos(t * 0.65), centerY: 2_500 + 1_800 * sin(t * 0.65), zoom: 1))
        }
        center.post(name: NSScrollView.didEndLiveScrollNotification, object: scroll)
        try? await Task.sleep(for: .milliseconds(800))
        }
        if runs("zoom") {

        // Zoom: a pinch in and out between 10% and 200% around the middle of the board.
        center.post(name: NSScrollView.willStartLiveMagnifyNotification, object: scroll)
        await meter.run("zoom", on: canvas, seconds: 10) { t in
            let zoom = 0.1 * pow(20, (1 - cos(t * 1.2)) / 2)
            canvas.setViewport(BoardViewport(centerX: 3_500, centerY: 2_500, zoom: zoom))
        }
        center.post(name: NSScrollView.didEndLiveMagnifyNotification, object: scroll)
        try? await Task.sleep(for: .milliseconds(800))
        }
        if runs("drag") {

        // Drag: a section with its notes, round and round, saved once at the end.
        canvas.setViewport(BoardViewport(centerX: 1_200, centerY: 900, zoom: 0.5))
        canvas.zoomSettled()
        try? await Task.sleep(for: .milliseconds(800))
        guard let section = model.boardItems.first(where: { $0.kind == .section }) else { exit(1) }
        let grip = CGPoint(x: Double(section.x) + 40, y: Double(section.y) + 12)
        let before = model.boardItems.first { $0.id == section.id }?.version ?? 0
        canvas.document.mouseDown(with: mouse(.leftMouseDown, canvas.windowPoint(of: grip), window))
        await meter.run("drag", on: canvas, seconds: 10) { t in
            let point = CGPoint(x: grip.x + 300 * sin(t * 1.5), y: grip.y + 200 * (1 - cos(t * 1.5)))
            canvas.document.mouseDragged(with: mouse(.leftMouseDragged, canvas.windowPoint(of: point), window))
        }
        let end = CGPoint(x: grip.x + 300 * sin(10 * 1.5), y: grip.y + 200 * (1 - cos(10 * 1.5)))
        canvas.document.mouseUp(with: mouse(.leftMouseUp, canvas.windowPoint(of: end), window))
        try? await Task.sleep(for: .milliseconds(500))
        let after = model.boardItems.first { $0.id == section.id }?.version ?? 0
        log("FRAMES drag saved section version \(before) -> \(after)")
        }
        log("FRAMES done")
        exit(0)
    }

    private static func mouse(_ type: NSEvent.EventType, _ point: CGPoint, _ window: NSWindow) -> NSEvent {
        NSEvent.mouseEvent(with: type, location: point, modifierFlags: [], timestamp: ProcessInfo.processInfo.systemUptime,
                           windowNumber: window.windowNumber, context: nil, eventNumber: 0, clickCount: 1,
                           pressure: type == .leftMouseUp ? 0 : 1)!
    }

    private static func log(_ line: String) {
        FileHandle.standardError.write(Data((line + "\n").utf8))
    }
}
#endif
