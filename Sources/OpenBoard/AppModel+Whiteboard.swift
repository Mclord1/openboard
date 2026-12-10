import AppKit
import OpenBoardCore
import SwiftUI

// The project whiteboard: what the board's screen keeps between frames, and the model's board actions.
// The engine checks every rule and version (core/src/whiteboard.rs); this side only asks it to save.

/// The tools in the board's dock, in dock order. Each has a one-letter key that works while the board
/// has the keyboard and no one is typing.
enum BoardTool: String, CaseIterable, Identifiable {
    case select, note, shape, text, section, pen, arrow

    var id: Self { self }

    var title: String {
        switch self {
        case .select: "Select"
        case .note: "Note"
        case .shape: "Shape"
        case .text: "Text"
        case .section: "Section"
        case .pen: "Pen"
        case .arrow: "Arrow"
        }
    }

    var key: Character {
        switch self {
        case .select: "v"
        case .note: "n"
        case .shape: "s"
        case .text: "t"
        case .section: "f"
        case .pen: "p"
        case .arrow: "a"
        }
    }

    var symbol: String {
        switch self {
        case .select: "cursorarrow"
        case .note: "note.text"
        case .shape: "square.on.circle"
        case .text: "textformat"
        case .section: "rectangle.dashed"
        case .pen: "pencil.tip"
        case .arrow: "arrow.up.right"
        }
    }

    /// The kind of item this tool adds. Select adds nothing.
    var kind: BoardItemKind? {
        switch self {
        case .select: nil
        case .note: .note
        case .shape: .shape
        case .text: .text
        case .section: .section
        case .pen: .pen
        case .arrow: .arrow
        }
    }

    /// Pen and Arrow stay chosen after each use. The others go back to Select once they add an item.
    var staysChosen: Bool { self == .pen || self == .arrow || self == .select }
}

/// Board colours by name (R-WB-03). Fills are the same in light and dark mode, so words on a note
/// always read the same. Inks follow the mode, so a line stays visible on the dark canvas.
enum BoardPalette {
    static let fills = ["yellow", "peach", "pink", "green", "blue", "purple", "white"]
    static let inks = ["ink", "black", "white", "red", "orange", "yellow", "green", "blue", "purple", "pink", "teal"]

    /// The words on every fill.
    static let wordsOnFill = NSColor(srgbRed: 0x1d / 255, green: 0x1c / 255, blue: 0x21 / 255, alpha: 1)

    static func fill(_ name: String) -> NSColor {
        switch name {
        case "peach": hex(0xFFD0AA)
        case "pink": hex(0xFFC6DA)
        case "green": hex(0xC8EBB4)
        case "blue": hex(0xC0DDFF)
        case "purple": hex(0xDCCCFF)
        case "white": hex(0xFFFFFF)
        default: hex(0xFFE58F)
        }
    }

    static func ink(_ name: String, dark: Bool) -> NSColor {
        switch name {
        case "black": .black
        case "white": .white
        case "orange": dark ? hex(0xFFAA66) : hex(0xA04900)
        case "yellow": dark ? hex(0xFFD765) : hex(0x806000)
        case "pink": dark ? hex(0xFF9DC6) : hex(0xA62960)
        case "teal": dark ? hex(0x5DDCCB) : hex(0x00776B)
        case "red": dark ? hex(0xFF7A7A) : hex(0xC93636)
        case "blue": dark ? hex(0x74ABFF) : hex(0x2160CC)
        case "green": dark ? hex(0x66D487) : hex(0x2B8343)
        case "purple": dark ? hex(0xBF9CFF) : hex(0x7446C2)
        default: dark ? hex(0xECEBEF) : hex(0x1D1C21)
        }
    }


    /// Fill or ink, whichever the item's kind takes.
    static func color(of item: BoardItem, dark: Bool) -> NSColor {
        item.kind.takesFill ? fill(item.color) : ink(item.color, dark: dark)
    }

    static func names(for kind: BoardItemKind) -> [String] {
        kind.takesFill ? fills : inks
    }

    static func title(_ name: String) -> String {
        name == "ink" ? "Ink" : name.capitalized
    }

    static func hex(_ value: Int) -> NSColor {
        NSColor(srgbRed: CGFloat((value >> 16) & 0xFF) / 255, green: CGFloat((value >> 8) & 0xFF) / 255,
                blue: CGFloat(value & 0xFF) / 255, alpha: 1)
    }
}

extension BoardItemKind {
    /// Notes, shapes and sections take a fill. Text, arrows and pen lines take an ink.
    var takesFill: Bool { self == .note || self == .shape || self == .section }

    /// Kinds whose words are typed in the item itself.
    var hasWords: Bool { self == .note || self == .shape || self == .text }

    var title: String {
        switch self {
        case .note: "note"
        case .shape: "shape"
        case .text: "text"
        case .section: "section"
        case .arrow: "arrow"
        case .pen: "pen line"
        }
    }

    /// The most characters its words may hold (R-WB-01, R-WB-02).
    var characterLimit: Int { hasWords ? 4_000 : 80 }
}

extension BoardItem {
    var rect: CGRect { CGRect(x: Double(x), y: Double(y), width: Double(width), height: Double(height)) }

    var center: CGPoint { CGPoint(x: rect.midX, y: rect.midY) }

    /// Sections first, then everything else, each by its place in the stack (R-WB-07).
    static func stacksBelow(_ a: BoardItem, _ b: BoardItem) -> Bool {
        let aSection = a.kind == .section, bSection = b.kind == .section
        if aSection != bSection { return aSection }
        return a.z < b.z
    }
}

/// The mind map's own numbers and colours (OB-WB-12-FE). Every rule lives in the Rust core: this side
/// measures words, which needs the font, and turns the engine's hex tones into colours.
enum MindMap {
    /// Words are 14-point medium, with 12 points of padding on every side (R-WB-11).
    static let font = NSFont.systemFont(ofSize: 14, weight: .medium)
    static let padding = 12.0
    static let widths = 120.0...240.0
    /// A curve or underline is 1.8 points thick, or 2.4 with Increase Contrast on.
    static func lineWidth(contrast: Bool) -> Double { contrast ? 2.4 : 1.8 }
    /// A plain card's words end this far above its underline.
    static let wordsAboveUnderline = 6.0
    /// The toggle's middle sits this far right of the card's right edge. Curves start at its right side.
    static let toggleOffset = 14.0
    static let toggleRadius = 6.0
    static let toggleTarget = 28.0
    /// Glide and look-change timings (Design Brief, revision 4 and 5).
    static let glide = 0.2
    static let lookFade = 0.15

    /// The size a card takes for its words: as wide as they need from 120 to 240 points, then
    /// taller. Empty words measure as one line, so a new card is 120 by about 41.
    static func cardSize(_ text: String) -> CGSize {
        let measured = BoardPainter.measure(text, font: font as CTFont, width: widths.upperBound - padding * 2)
        // Words that wrap fill the widest card: a wrapped line is shorter than the room it had.
        let room = widths.upperBound - padding * 2
        let wraps = BoardPainter.measure(text, font: font as CTFont, width: 100_000).width > room
        let width = wraps ? widths.upperBound : (ceil(measured.width) + padding * 2).clamped(to: widths)
        let height = min(4_000, ceil(measured.height) + padding * 2)
        return CGSize(width: width, height: height)
    }

    private static var tones: [String: BranchTone] = [:]

    /// The strong fill and line tones the engine gives a colour. A name it refuses reads as yellow.
    static func tone(_ name: String) -> BranchTone {
        if let known = tones[name] { return known }
        let tone = (try? boardBranchTone(color: name)) ?? (try? boardBranchTone(color: "yellow"))
            ?? BranchTone(fill: "#8a6500", lineLight: "#8a6500", lineDark: "#ffd75e")
        tones[name] = tone
        return tone
    }

    static func fill(_ name: String) -> NSColor { color(tone(name).fill) }

    static func line(_ name: String, dark: Bool) -> NSColor {
        let tone = tone(name)
        return color(dark ? tone.lineDark : tone.lineLight)
    }

    /// A plain card's hover fill.
    static func hover(dark: Bool) -> NSColor {
        dark ? NSColor.white.withAlphaComponent(0.08) : BoardPalette.hex(0x1D1C21).withAlphaComponent(0.06)
    }

    /// A card's spoken name: its first five words.
    static func spokenName(_ text: String) -> String {
        let words = text.split(whereSeparator: \.isWhitespace).prefix(5).joined(separator: " ")
        return words.isEmpty ? "Empty card" : words
    }

    /// "1 card", "3 cards", "1 hidden card".
    static func count(_ number: UInt32, hidden: Bool) -> String {
        "\(number) \(hidden ? "hidden " : "")card\(number == 1 ? "" : "s")"
    }

    /// "#8a6500" as a colour.
    static func color(_ hex: String) -> NSColor {
        let digits = Int(hex.trimmingCharacters(in: CharacterSet(charactersIn: "#")), radix: 16) ?? 0
        return BoardPalette.hex(digits)
    }

    /// A colour as "#rrggbb", in sRGB.
    static func hex(_ color: NSColor) -> String {
        let rgb = color.usingColorSpace(.sRGB) ?? color
        let channel = { (value: CGFloat) in Int((min(max(value, 0), 1) * 255).rounded()) }
        return String(format: "#%02x%02x%02x", channel(rgb.redComponent), channel(rgb.greenComponent), channel(rgb.blueComponent))
    }
}

/// One message over the board, for six seconds or until closed (Design Brief G6).
struct BoardMessage: Equatable {
    let id = UUID()
    let text: String
}

/// A removal that asks first: a section holding items, or more than five items at once (G7).
struct BoardRemoval: Equatable {
    let ids: [String]
    let isSectionWithItems: Bool

    var title: String {
        isSectionWithItems ? "Remove this section?" : "Remove \(ids.count) items?"
    }

    var message: String {
        isSectionWithItems
            ? "The items inside stay on the board."
            : "Arrows joined to them go too. You can’t undo this."
    }
}

/// Where a board was left: the board point in the middle of the view, and the zoom.
struct BoardViewport: Equatable {
    var centerX: Double
    var centerY: Double
    var zoom: Double
}

/// The board screen's own state: the chosen tool and colours, the zoom shown in the header, and what
/// the dock and selection bar need. The canvas (`BoardCanvas`) writes it; SwiftUI reads it.
@Observable
final class BoardEditor {
    static let zoomRange = 0.1...4.0
    /// ⌘+ and ⌘− step through these (Design Brief, motion timings).
    static let zoomSteps = [0.1, 0.25, 0.5, 0.75, 1, 1.5, 2, 3, 4]

    var tool: BoardTool = .select
    var shape = "rounded"
    var textFace = "system"
    var textSize = 18
    var penStyle = "medium"
    var arrowStyle = ""

    var textStyle: String { "\(textFace):\(textSize)" }
    /// The colour each kind gets when it is added (G4: yellow notes, white shapes and sections, ink).
    var colors: [String: String] = ["note": "yellow", "shape": "white", "section": "white",
                                    "text": "ink", "pen": "ink", "arrow": "ink"]
    var zoom = 1.0
    /// The board, not a text field, has the keyboard. The one-letter tool keys and Delete need it.
    var canvasHasFocus = false
    /// Characters in the item being typed in, or nil when no one is typing.
    var editingCount: Int?
    var editingLimit = 4_000
    /// The colour of the note being typed in, so the brainstorm dock shows the colour the next note copies.
    var typingNoteColor: String?
    /// While an item is dragged under the dock, the dock fades so the item stays visible.
    var dockFaded = false
    /// The dock's place in the canvas, top-left origin, so a drag can tell when it is under it.
    @ObservationIgnored var dockFrame: CGRect = .zero
    /// The chosen items' box in the canvas, top-left origin. Nil while the view or the items move.
    var selectionFrame: CGRect?

    /// Cards made in brainstorm mode during this run of the app. They fit their words, as map cards do (Q10).
    @ObservationIgnored var fitCards: Set<String> = []
    /// Whether the current card's branch is collapsed, for the Collapse Branch menu item. Nil when the
    /// current card has no children, which greys the item out.
    var branchCollapsed: Bool?
    /// The card being typed in has a parent, so Return adds a sister card. Otherwise Return acts like Tab.
    var typingHasParent = false

    /// The canvas on screen, for menu commands.
    @ObservationIgnored weak var canvas: BoardCanvas?

    var isEditingText: Bool { editingCount != nil }

    func color(for kind: BoardItemKind) -> String {
        colors[kind.title.components(separatedBy: " ").first ?? ""] ?? (kind.takesFill ? "yellow" : "ink")
    }

    func setColor(_ name: String, for kind: BoardItemKind) {
        colors[kind.title.components(separatedBy: " ").first ?? ""] = name
    }

    /// The colour the dock's colour button shows: the one the chosen tool adds, or a note's.
    var dockKind: BoardItemKind { tool.kind ?? .note }
}

/// What a board action changed, for the store call. Positions and sizes are whole numbers (R-WB-04).
extension BoardItemChange {
    init(moving item: BoardItem, to origin: CGPoint) {
        self.init(id: item.id, version: item.version, x: Int64(origin.x.rounded()), y: Int64(origin.y.rounded()),
                  width: nil, height: nil, text: nil, color: nil, shape: nil, points: nil)
    }

    init(item: BoardItem, rect: CGRect) {
        self.init(id: item.id, version: item.version, x: Int64(rect.minX.rounded()), y: Int64(rect.minY.rounded()),
                  width: Int64(rect.width.rounded()), height: Int64(rect.height.rounded()),
                  text: nil, color: nil, shape: nil, points: nil)
    }

    init(item: BoardItem, text: String? = nil, color: String? = nil, shape: String? = nil) {
        self.init(id: item.id, version: item.version, x: nil, y: nil, width: nil, height: nil,
                  text: text, color: color, shape: shape, points: nil)
    }
}

extension AppModel {
    static let boardClashMessage = "This item was just changed somewhere else. It now shows the newest version."
    static let boardRemovedMessage = "This item was removed somewhere else."
    static let boardFullMessage = "This board is full. It holds at most 800 items."
    static let boardSaveFailedMessage = "Your change couldn’t be saved. Try again."
    static let boardLoadFailedMessage = "The whiteboard couldn’t be opened. Your other work is safe."

    var boardProject: Project? {
        boardProjectID.flatMap { id in projects.first { $0.id == id } }
    }

    func boardItem(_ id: String) -> BoardItem? {
        boardItems.first { $0.id == id }
    }

    /// Shows one message over the board. A newer one replaces it (SRS Q7). It goes after six seconds.
    func showBoardMessage(_ text: String) {
        let message = BoardMessage(text: text)
        boardMessage = message
        Task { [weak self] in
            try? await Task.sleep(for: .seconds(6))
            if self?.boardMessage == message { self?.boardMessage = nil }
        }
    }

    /// Runs a board store call. A clash or a missing item reads the board again, so the saved version
    /// shows (OB-WB-8-FE AC 4). Every failure becomes the one message over the board.
    @discardableResult
    func attemptBoard<T>(_ operation: () throws -> T) -> T? {
        do {
            return try operation()
        } catch let error as CoreError {
            switch error {
            case .Conflict:
                reloadBoard(fromOutside: true)
                showBoardMessage(Self.boardClashMessage)
            case .NotFound:
                reloadBoard(fromOutside: true)
                showBoardMessage(Self.boardRemovedMessage)
            case .InvalidInput(let message):
                showBoardMessage(message.contains("at most 800 items") ? Self.boardFullMessage : message)
            case .Storage, .Import:
                reloadBoard()
                showBoardMessage(Self.boardSaveFailedMessage)
            }
            return nil
        } catch {
            reloadBoard()
            showBoardMessage(Self.boardSaveFailedMessage)
            return nil
        }
    }

    /// Adds items to the open board, all or none. Returns them saved, in the order sent.
    @discardableResult
    func addBoardItems(_ items: [NewBoardItem]) -> [BoardItem]? {
        guard let projectID = boardProjectID, !items.isEmpty else { return nil }
        boardAddCount += 1
        guard let saved = attemptBoard({ try store.addBoardItems(projectId: projectID, items: items) }) else { return nil }
        replaceBoardLocally(saved)
        return saved
    }

    /// Saves changes, all or none, each with the version this screen last saw.
    @discardableResult
    func updateBoardItems(_ changes: [BoardItemChange]) -> [BoardItem]? {
        guard !changes.isEmpty else { return [] }
        guard let saved = attemptBoard({ try store.updateBoardItems(changes: changes) }) else { return nil }
        replaceBoardLocally(saved)
        return saved
    }

    func removeBoardItems(_ ids: [String]) {
        guard !ids.isEmpty, let removed = attemptBoard({ try store.removeBoardItems(ids: ids) }) else { return }
        removeBoardLocally(removed)
    }

    /// Removes the chosen items, asking first for a section that holds items or for more than five.
    func requestRemoveBoardItems(_ ids: [String]) {
        guard !ids.isEmpty else { return }
        let chosen = ids.compactMap(boardItem)
        let holdsItems = chosen.contains { section in
            section.kind == .section && boardItems.contains { other in
                other.id != section.id && other.kind != .arrow && !ids.contains(other.id)
                    && section.rect.contains(other.center)
            }
        }
        if holdsItems {
            boardRemoval = BoardRemoval(ids: ids, isSectionWithItems: true)
        } else if ids.count > 5 {
            boardRemoval = BoardRemoval(ids: ids, isSectionWithItems: false)
        } else {
            removeBoardItems(ids)
        }
    }

    /// Moves one item to the front or the back of its stack.
    func restackBoardItem(_ id: String, toFront: Bool) {
        guard let item = boardItem(id) else { return }
        let group = boardItems.filter { ($0.kind == .section) == (item.kind == .section) }
        let index = toFront ? max(0, group.count - 1) : 0
        guard let board = attemptBoard({ try store.restackBoardItem(id: id, version: item.version, index: UInt32(index)) })
        else { return }
        replaceBoardLocally(all: board.filter { $0.projectId == boardProjectID })
    }

    /// Gives the chosen items a colour from their kind's list. Items whose kind takes the other list
    /// keep theirs.
    func recolorBoardItems(_ ids: Set<String>, to name: String) {
        updateBoardItems(boardColorChanges(ids, to: name))
    }

    func boardColorChanges(_ ids: Set<String>, to name: String) -> [BoardItemChange] {
        var affected = ids
        if BoardPalette.fills.contains(name), let canvas = boardEditor.canvas {
            for id in ids { affected.formUnion(canvas.descendants(of: id)) }
        }
        return boardItems.filter {
            affected.contains($0.id) && BoardPalette.names(for: $0.kind).contains(name) && $0.color != name
        }.map { BoardItemChange(item: $0, color: name) }
    }

    func reshapeBoardItems(_ ids: Set<String>, to shape: String) {
        let changes = boardItems.filter { ids.contains($0.id) && $0.kind == .shape && $0.shape != shape }
            .map { BoardItemChange(item: $0, shape: shape) }
        updateBoardItems(changes)
    }

    /// Copies the chosen items next to the originals, with the arrows between them, and chooses the copies.
    func duplicateBoardItems(_ ids: Set<String>) {
        let chosen = boardItems.filter { ids.contains($0.id) }
        let copied = Set(chosen.filter { $0.kind != .arrow }.map(\.id))
        guard !copied.isEmpty else { return }
        let offset: Int64 = 32
        var items: [NewBoardItem] = chosen.filter { $0.kind != .arrow }.map { item in
            NewBoardItem(refName: "copy-\(item.id)", kind: item.kind,
                         x: min(item.x + offset, 100_000), y: min(item.y + offset, 100_000),
                         width: item.width, height: item.height, text: item.text, color: item.color, shape: item.shape,
                         points: item.points, from: nil, to: nil, collapsed: item.collapsed)
        }
        // Arrows between two copied items join the copies. A chosen arrow is copied that way too.
        for arrow in boardItems where arrow.kind == .arrow {
            guard let from = arrow.fromId, let to = arrow.toId, copied.contains(from), copied.contains(to) else { continue }
            items.append(NewBoardItem(refName: nil, kind: .arrow, x: 0, y: 0, width: 0, height: 0, text: arrow.text,
                                      color: arrow.color, shape: arrow.shape, points: [], from: "copy-\(from)",
                                      to: "copy-\(to)"))
        }
        guard let saved = addBoardItems(items) else { return }
        boardSelection = Set(saved.filter { $0.kind != .arrow }.map(\.id))
    }

    // MARK: Brainstorm mode (OB-WB-9-FE)

    /// Brainstorm mode works on the open board, once it has loaded.
    var canBrainstorm: Bool {
        guard case .project(let id) = destination else { return false }
        return projectTab == .whiteboard && boardProjectID == id && !boardLoadFailed
    }

    /// ⌘. and the dock's button: enter or leave brainstorm mode.
    func toggleBrainstorm() {
        if isBrainstorming {
            endBrainstorm()
        } else if canBrainstorm {
            isBrainstorming = true
            boardEditor.canvas?.startBrainstorm()
        }
    }

    /// Leaves brainstorm mode. Typing ends first, so the words save and an empty new note goes.
    func endBrainstorm() {
        guard isBrainstorming else { return }
        boardEditor.canvas?.endEditing()
        isBrainstorming = false
    }

    // MARK: Tidy Up (OB-WB-11-FE)

    /// The chosen items Tidy Up may move. Sections, arrows and pen lines stay where they are (AC 4).
    var tidyUpItems: [BoardItem] {
        boardItems.filter { boardSelection.contains($0.id) && ($0.kind == .note || $0.kind == .shape || $0.kind == .text) }
    }

    /// Greyed out with fewer than two items that can move (AC 6).
    var canTidyUpBoard: Bool {
        projectTab == .whiteboard && boardProjectID != nil && tidyUpItems.count >= 2
    }

    /// Works out the grid in the engine, then saves every new place in one call, all or none (AC 5).
    /// Returns the saved items, or nil when the grid or the save failed and nothing moved.
    func tidyUpBoard() -> [BoardItem]? {
        let chosen = tidyUpItems
        guard chosen.count >= 2 else { return nil }
        let boxes = chosen.map { BoardBox(id: $0.id, x: $0.x, y: $0.y, width: $0.width, height: $0.height) }
        guard let placed = attemptBoard({ try boardTidyUp(boxes: boxes) }) else { return nil }
        let byID = Dictionary(chosen.map { ($0.id, $0) }, uniquingKeysWith: { first, _ in first })
        let changes = placed.compactMap { box -> BoardItemChange? in
            guard let item = byID[box.id], item.x != box.x || item.y != box.y else { return nil }
            return BoardItemChange(moving: item, to: CGPoint(x: Double(box.x), y: Double(box.y)))
        }
        return updateBoardItems(changes)
    }

    // MARK: Place and zoom, per project (SRS Q8: kept after a restart)

    private static let viewportsKey = "boardViewports"

    func boardViewport(for projectID: String) -> BoardViewport? {
        guard let saved = (defaults.dictionary(forKey: Self.viewportsKey) as? [String: String])?[projectID] else { return nil }
        let parts = saved.split(separator: " ").compactMap { Double($0) }
        guard parts.count == 3 else { return nil }
        return BoardViewport(centerX: parts[0], centerY: parts[1], zoom: parts[2].clamped(to: BoardEditor.zoomRange))
    }

    func saveBoardViewport(_ viewport: BoardViewport, for projectID: String) {
        var all = (defaults.dictionary(forKey: Self.viewportsKey) as? [String: String]) ?? [:]
        let value = String(format: "%.1f %.1f %.4f", viewport.centerX, viewport.centerY, viewport.zoom)
        guard all[projectID] != value else { return }
        // Deleted projects drop out, so the list never grows past the projects that exist.
        let known = Set(projects.map(\.id))
        all = all.filter { known.contains($0.key) }
        all[projectID] = value
        defaults.set(all, forKey: Self.viewportsKey)
    }
}

/// What sits behind the whiteboard: the window colour, washed by the project's theme gradient and
/// grain when the theme tints the window (ThemeBackground with `isWash`). The canvas draws no
/// background of its own, so this is the board colour the map has to read on (R-WB-16).
struct BoardBackdrop: Equatable {
    var stops: [String] = []
    var intensity = 0.0
    var grain = 0.0

    static let plain = BoardBackdrop()

    init() {}

    init(project: Project?, tinted: Bool) {
        guard tinted, let project else { return }
        let theme = SpaceTheme(project)
        stops = theme.stops.map { MindMap.hex(NSColor($0)) }
        intensity = theme.intensity
        grain = theme.grain
    }

    /// Every colour the board can show: the window colour washed by each gradient stop, with no grain
    /// and with the strongest grain pixel. A colour between two stops lies between their brightness,
    /// so a tone that reads on all of these reads on the whole board.
    func colors(window: NSColor, dark: Bool) -> [String] {
        let base = window.usingColorSpace(.sRGB) ?? window
        let strength = SpaceTheme.washStrength(intensity: intensity, dark: dark)
        let grainy = SpaceTheme.grainOpacity(grain: grain, dark: dark, wash: true)
        let tints = stops.isEmpty || strength == 0 ? [base] : stops.map { MindMap.color($0) }.map { stop in
            NSColor(srgbRed: base.redComponent + (stop.redComponent - base.redComponent) * strength,
                    green: base.greenComponent + (stop.greenComponent - base.greenComponent) * strength,
                    blue: base.blueComponent + (stop.blueComponent - base.blueComponent) * strength, alpha: 1)
        }
        var colors: [String] = []
        for tint in tints {
            colors.append(MindMap.hex(tint))
            guard grainy > 0 else { continue }
            // Multiply darkens a light page by up to the grain's opacity; plus-lighter adds it to a dark one.
            let grained = dark
                ? NSColor(srgbRed: min(1, tint.redComponent + grainy), green: min(1, tint.greenComponent + grainy),
                          blue: min(1, tint.blueComponent + grainy), alpha: 1)
                : NSColor(srgbRed: tint.redComponent * (1 - grainy), green: tint.greenComponent * (1 - grainy),
                          blue: tint.blueComponent * (1 - grainy), alpha: 1)
            colors.append(MindMap.hex(grained))
        }
        return colors
    }
}

/// The map's colours on the current board, from the engine's `board_tones` (R-WB-16).
struct MapPalette: Equatable {
    var tones: BoardTones

    /// The plain board's colours, until the canvas knows its backdrop.
    init(dark: Bool) {
        tones = (try? boardTones(backdrop: [], dark: dark))
            ?? BoardTones(lines: [:], words: "#1d1c21", selection: "#0a5fd1", agent: "#8a6500", centre: "#55525c", focus: "#0a5fd1")
    }

    init(tones: BoardTones) { self.tones = tones }

    func line(_ name: String) -> NSColor { MindMap.color(tones.lines[name] ?? tones.lines["yellow"] ?? tones.agent) }
    var words: NSColor { MindMap.color(tones.words) }
    var selection: NSColor { MindMap.color(tones.selection) }
    var agent: NSColor { MindMap.color(tones.agent) }
    var centre: NSColor { MindMap.color(tones.centre) }
    var focus: NSColor { MindMap.color(tones.focus) }
}
