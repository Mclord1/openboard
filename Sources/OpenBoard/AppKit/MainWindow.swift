import AppKit
import SwiftUI

// The main window's AppKit side: its traffic lights, its frame saved without Resume, and the top
// strip's double-click.

/// Shows or hides the window's close, minimize, and zoom buttons.
struct WindowControls: NSViewRepresentable {
    let isHidden: Bool

    func makeNSView(context: Context) -> NSView {
        NSView()
    }

    func updateNSView(_ view: NSView, context: Context) {
        let hidden = isHidden
        DispatchQueue.main.async {
            for kind in [NSWindow.ButtonType.closeButton, .miniaturizeButton, .zoomButton] {
                view.window?.standardWindowButton(kind)?.isHidden = hidden
            }
        }
    }
}

/// Keeps the window out of macOS's Resume: AppKit would otherwise photograph the whole window after
/// every state change to save with it (a 19 MB image plus a 19 MB copy each time, which left the app
/// 40 to 80 MB heavier after a while). The window's frame is saved by name instead.
struct MainWindowSetup: NSViewRepresentable {
    /// False in brainstorm mode, which has no strip (OB-WIN-1-FE Q2), and while search covers the window.
    var stripDoubleClicks = true

    final class Probe: NSView {
        private var lights: TrafficLights?
        private var clicks: TitleBarClicks?
        var stripDoubleClicks = true

        override func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            // Once per window. (SwiftUI may already have turned `isRestorable` off, so that can't tell.)
            guard let window, lights == nil else { return }
            window.isRestorable = false
            lights = TrafficLights(window: window)
            clicks = TitleBarClicks(window: window) { [weak self] in self?.stripDoubleClicks ?? false }
            if !Launch.isTest {
                window.setFrameUsingName("Main")
                window.setFrameAutosaveName("Main")
            }
        }
    }

    func makeNSView(context: Context) -> Probe { Probe() }
    func updateNSView(_ view: Probe, context: Context) { view.stripDoubleClicks = stripDoubleClicks }
}

/// Sets the close, minimize, and zoom buttons further in from the corner, where macOS's own apps with
/// a toolbar have them, instead of tight in a 28-point title bar. SwiftUI drops a real toolbar from a
/// window with a hidden title bar, so this moves the buttons itself, again whenever AppKit puts them
/// back (a resize, leaving full screen, a change of key window). Full screen keeps AppKit's layout.
@MainActor
final class TrafficLights {
    /// The close button's center, from the window's top left.
    static let center = CGPoint(x: 22, y: 24)
    /// From one button's center to the next.
    static let spacing = 22.0

    private weak var window: NSWindow?
    // Read in deinit to remove them; only touched on the main thread.
    nonisolated(unsafe) private var observers: [NSObjectProtocol] = []
    private var isPlacing = false
    private var appearance: NSKeyValueObservation?

    init(window: NSWindow) {
        self.window = window
        let center = NotificationCenter.default
        for name in [NSWindow.didResizeNotification, NSWindow.didExitFullScreenNotification,
                     NSWindow.didBecomeKeyNotification, NSWindow.didResignKeyNotification,
                     NSWindow.didBecomeMainNotification, NSWindow.didChangeScreenNotification] {
            observers.append(center.addObserver(forName: name, object: window, queue: .main) { [weak self] _ in
                MainActor.assumeIsolated { self?.place() }
            })
        }
        // The buttons, and the title bar views around them: a change of light and dark mode (or an
        // inactive app) lays the title bar out again at its own 28-point height without moving the
        // buttons themselves, which left them pressed against the top edge.
        let close = window.standardWindowButton(.closeButton)
        let views = Self.kinds.compactMap { window.standardWindowButton($0) } + [close?.superview, close?.superview?.superview].compactMap { $0 }
        for view in views {
            view.postsFrameChangedNotifications = true
            observers.append(center.addObserver(forName: NSView.frameDidChangeNotification, object: view, queue: .main) { [weak self] _ in
                MainActor.assumeIsolated { self?.place() }
            })
        }
        appearance = window.observe(\.effectiveAppearance) { [weak self] _, _ in
            DispatchQueue.main.async { MainActor.assumeIsolated { self?.place() } }
        }
        place()
    }

    deinit {
        for observer in observers { NotificationCenter.default.removeObserver(observer) }
    }

    private static let kinds: [NSWindow.ButtonType] = [.closeButton, .miniaturizeButton, .zoomButton]

    func place() {
        guard !isPlacing, let window, !window.styleMask.contains(.fullScreen),
              let close = window.standardWindowButton(.closeButton),
              let bar = close.superview, let container = bar.superview
        else { return }
        isPlacing = true
        defer { isPlacing = false }
        // The title bar grows to hold the buttons at their new height, so they stay clickable.
        let height = Self.center.y * 2
        var frame = container.frame
        if frame.height != height {
            frame.size.height = height
            frame.origin.y = window.frame.height - height
            container.frame = frame
        }
        for (index, kind) in Self.kinds.enumerated() {
            guard let button = window.standardWindowButton(kind) else { continue }
            let size = button.frame.size
            let origin = CGPoint(
                x: Self.center.x + Self.spacing * Double(index) - size.width / 2,
                y: bar.isFlipped ? Self.center.y - size.height / 2 : bar.bounds.height - Self.center.y - size.height / 2
            )
            if button.frame.origin != origin { button.setFrameOrigin(origin) }
        }
    }
}

// MARK: - The top strip's double-click (OB-WIN-1-FE)

/// What a double-click on the top strip does. The window has no real title bar, so AppKit never runs
/// the person's title bar setting; the app reads the setting and runs it itself, as Chromium and
/// Firefox do (R-WIN-01).
enum TitleBarAction: Equatable {
    case fill, zoom, minimize, none

    /// System Settings saves "Fill", "Maximize" (shown as Zoom), "Minimize" or "None". With nothing
    /// saved, macOS 15 and later fill and older versions zoom (Q1). Any other value does nothing.
    static func from(setting: String?, fillsWhenUnset: Bool) -> TitleBarAction {
        switch setting {
        case nil: fillsWhenUnset ? .fill : .zoom
        case "Fill": .fill
        case "Maximize": .zoom
        case "Minimize": .minimize
        default: .none
        }
    }

    /// Read at each double-click, so a new setting works without a restart (AC 6).
    static var current: TitleBarAction {
        let macOS15 = OperatingSystemVersion(majorVersion: 15, minorVersion: 0, patchVersion: 0)
        return from(setting: setting(), fillsWhenUnset: ProcessInfo.processInfo.isOperatingSystemAtLeast(macOS15))
    }

    private static func setting() -> String? {
        #if TEST_TOOLS
        // A test run can stand in for System Settings: APP_TITLEBAR_SETTING names a file holding
        // "Fill", "Maximize", "Minimize", "None" or "missing", read fresh at each double-click.
        if let file = ProcessInfo.processInfo.environment["APP_TITLEBAR_SETTING"] {
            let value = (try? String(contentsOfFile: file, encoding: .utf8))?.trimmingCharacters(in: .whitespacesAndNewlines)
            return value == "missing" ? nil : value
        }
        #endif
        return UserDefaults.standard.string(forKey: "AppleActionOnDoubleClick")
    }
}

@MainActor
enum TitleBarDoubleClick {
    /// Runs the title bar setting on the window. Full screen ignores it (R-WIN-05).
    static func perform(in window: NSWindow) {
        guard window.isVisible, !window.styleMask.contains(.fullScreen) else { return }
        let action = TitleBarAction.current
        #if TEST_TOOLS
        if ProcessInfo.processInfo.environment["APP_TITLEBAR_SETTING"] != nil {
            FileHandle.standardError.write(Data("TITLEBAR double-click action=\(action)\n".utf8))
        }
        #endif
        switch action {
        case .fill: WindowFill.toggle(window)
        // zoom(_:) and miniaturize(_:) work with the buttons hidden, unlike their perform… versions.
        case .zoom: window.zoom(nil)
        case .minimize: window.miniaturize(nil)
        case .none: break
        }
    }
}

/// The window's top 48 points, where its title bar would be. AppKit takes a press on an empty spot in
/// the top 28 of them to move the window, so SwiftUI's gestures never see it there. This watches every
/// double-click in the band itself, and acts only on an empty spot: VoiceOver's hit test names what is
/// under the pointer, and a button, menu, field, name or picture keeps the click (R-WIN-03).
@MainActor
final class TitleBarClicks {
    /// As tall as the traffic lights' row, `Sidebar.titleBarRowHeight`.
    static let band = TrafficLights.center.y * 2
    /// What the hit test calls the empty parts of the window: plain SwiftUI space, and Home's scroll area.
    private static let emptyRoles: Set<NSAccessibility.Role> = [.group, .scrollArea, .splitGroup, .layoutArea, .unknown, .window]

    private weak var window: NSWindow?
    // Read in deinit to remove it; only touched on the main thread.
    nonisolated(unsafe) private var monitor: Any?
    /// Whether the first click of the pair landed on an empty spot. A click on the sidebar button hides
    /// the sidebar, so the second click finds empty space where the button was: that is not a
    /// double-click on the strip.
    private var firstClickWasEmpty = false

    init(window: NSWindow, isEnabled: @escaping @MainActor () -> Bool) {
        self.window = window
        monitor = NSEvent.addLocalMonitorForEvents(matching: .leftMouseDown) { [weak self] event in
            // A third quick click belongs to the same double-click (edge case 5).
            guard event.clickCount <= 2 else { return event }
            let handled = MainActor.assumeIsolated { () -> Bool in
                guard let self, let window = self.window, event.window === window else { return false }
                let isEmpty = isEnabled() && self.isEmptySpot(event, in: window)
                guard event.clickCount == 2 else {
                    self.firstClickWasEmpty = isEmpty
                    return false
                }
                defer { self.firstClickWasEmpty = false }
                guard isEmpty, self.firstClickWasEmpty else { return false }
                TitleBarDoubleClick.perform(in: window)
                return true
            }
            return handled ? nil : event
        }
    }

    deinit {
        if let monitor { NSEvent.removeMonitor(monitor) }
    }

    private func isEmptySpot(_ event: NSEvent, in window: NSWindow) -> Bool {
        guard let content = window.contentView, let frameView = content.superview else { return false }
        let point = frameView.convert(event.locationInWindow, from: nil)
        let fromTop = frameView.isFlipped ? point.y : frameView.bounds.height - point.y
        guard fromTop < Self.band else { return false }
        // The close, minimize and zoom buttons keep their own clicks.
        for kind in [NSWindow.ButtonType.closeButton, .miniaturizeButton, .zoomButton] {
            if let button = window.standardWindowButton(kind), !button.isHidden,
               button.convert(button.bounds, to: nil).contains(event.locationInWindow) { return false }
        }
        // An AppKit control or text view under the pointer keeps the click too.
        if let hit = frameView.hitTest(point), hit is NSControl || hit is NSText { return false }
        let element = content.accessibilityHitTest(window.convertPoint(toScreen: event.locationInWindow))
        guard let role = (element as? NSObject)?.value(forKey: "accessibilityRole") as? String else { return true }
        return Self.emptyRoles.contains(NSAccessibility.Role(rawValue: role))
    }
}

/// Fill: the window covers its screen between the menu bar and the Dock. A second double-click puts
/// it back, unless the window was moved or resized since; then it fills again (R-WIN-04). The way
/// back lives in memory only, so a restart forgets it (Q4).
@MainActor
enum WindowFill {
    private struct Way { let before: NSRect, filled: NSRect }
    private static var ways: [Int: Way] = [:]

    static func toggle(_ window: NSWindow) {
        guard let screen = window.screen ?? NSScreen.main else { return }
        let animates = !NSWorkspace.shared.accessibilityDisplayShouldReduceMotion
        let key = window.windowNumber
        if let way = ways[key], isSame(window.frame, way.filled) {
            ways[key] = nil
            window.setFrame(placed(way.before, fallback: screen), display: true, animate: animates)
        } else {
            let before = window.frame
            window.setFrame(screen.visibleFrame, display: true, animate: animates)
            ways[key] = Way(before: before, filled: window.frame)
        }
    }

    private static func isSame(_ a: NSRect, _ b: NSRect) -> Bool {
        abs(a.minX - b.minX) < 1 && abs(a.minY - b.minY) < 1 && abs(a.width - b.width) < 1 && abs(a.height - b.height) < 1
    }

    /// The earlier frame, or, when its screen was unplugged, the earlier size on the screen the
    /// window is on now (win_screen_gone).
    private static func placed(_ frame: NSRect, fallback screen: NSScreen) -> NSRect {
        if NSScreen.screens.contains(where: { $0.frame.contains(NSPoint(x: frame.midX, y: frame.midY)) }) { return frame }
        let room = screen.visibleFrame
        let size = NSSize(width: min(frame.width, room.width), height: min(frame.height, room.height))
        return NSRect(x: room.midX - size.width / 2, y: room.midY - size.height / 2, width: size.width, height: size.height)
    }
}

extension View {
    /// The project header's empty space works like a title bar: a press and drag moves the window
    /// (Q5), and a double-click runs the title bar setting. Its top part lies in `TitleBarClicks`'
    /// band, which takes the double-click there first; this gesture covers the rest, down to the
    /// divider (R-WIN-02). Controls in the header take their own clicks first (R-WIN-03).
    func titleBarStrip() -> some View {
        contentShape(Rectangle())
            .gesture(TapGesture(count: 2).onEnded {
                guard let window = NSApp.currentEvent?.window ?? NSApp.keyWindow else { return }
                TitleBarDoubleClick.perform(in: window)
            }.exclusively(before: WindowDragGesture()))
            .allowsWindowActivationEvents(true)
    }
}
