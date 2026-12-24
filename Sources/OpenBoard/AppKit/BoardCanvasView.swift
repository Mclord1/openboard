import AppKit
import OpenBoardCore
import QuartzCore
import SwiftUI

/// The whiteboard's drawing surface. Each item is one Core Animation layer inside an AppKit scroll
/// view, so panning and zooming move pictures on the graphics chip and repaint nothing. The scroll
/// view's own magnification gives pinch zoom around the fingers and the Mac's flick momentum.
/// (Architecture Plan, "Drawing and Motion". `Markdown.swift` wraps a scroll view the same way.)
struct BoardCanvasView: NSViewRepresentable {
    let model: AppModel
    /// The project's first theme colour, for the dots.
    let dotColor: NSColor
    /// The tinted page behind the board, so the map's lines can keep their contrast on it.
    var backdrop = BoardBackdrop.plain

    func makeNSView(context: Context) -> BoardCanvas {
        BoardCanvas(model: model)
    }

    func updateNSView(_ canvas: BoardCanvas, context: Context) {
        canvas.dotColor = dotColor
        canvas.backdrop = backdrop
        canvas.sync(
            items: model.boardItems, projectID: model.boardProjectID, revision: model.boardRevision,
            selection: model.boardSelection, changedElsewhere: model.boardChangedElsewhere
        )
    }

    static func dismantleNSView(_ canvas: BoardCanvas, coordinator: ()) {
        canvas.tearDown()
    }
}

/// One item on screen: its layer, and which picture the layer shows.
final class BoardItemRecord {
    let layer: CALayer
    var item: BoardItem
    /// A section's title, or an arrow's label.
    var caption: CALayer?
    var painted: PaintKey?
    var pending: PaintKey?
    var hidesWords = false
    /// A map card's look by its place (R-WB-16). Nil for every other item.
    var look: CardLook?
    /// The card fits its words: words centred, 12 points in (R-WB-11).
    var fits = false
    /// A plain map card's underline.
    var underline: CAShapeLayer?
    /// Hidden under a collapsed card (R-WB-15).
    var isFolded = false

    init(item: BoardItem, layer: CALayer) {
        self.item = item
        self.layer = layer
    }
}

/// What a painted picture was painted from. A different key means the picture is stale.
struct PaintKey: Equatable {
    var version: Int64
    var step: Double
    var width: Int64
    var height: Int64
    var dark: Bool
    var contrast: Bool
    var hidesWords: Bool
    /// The card's look and whether it fits its words.
    var style = 0
    /// A plain card's word colour, which follows the board's tint.
    var words = ""
}

final class BoardCanvas: NSView, NSTextViewDelegate {
    /// Board point (0, 0) sits this far into the scroll view's document, which spans every place
    /// R-WB-04 allows plus the widest section.
    static let origin = 100_000.0
    static let extent = 220_000.0
    /// Below this zoom, words would be 3.5 points or less, so items show as plain coloured blocks.
    static let detailZoom = 0.25
    /// Below this zoom notes drop their shadow (the plan's first fallback). Zero keeps shadows always.
    static var shadowZoom = 0.0
    static let pictureSteps = [0.25, 0.5, 1, 2, 4]
    static let snapDistance = 6.0
    static let accent = NSColor.controlAccentColor

    weak var model: AppModel?
    private var editor: BoardEditor? { model?.boardEditor }

    let scrollView = BoardScrollView()
    let document = BoardDocument()
    private let world = BoardLayerHost()
    private let grid = BoardGridView()

    private let worldLayer = CALayer.quiet()
    private let sectionLayer = CALayer.quiet()
    private let itemLayer = CALayer.quiet()
    private let overlayLayer = CALayer.quiet()
    /// Mind map toggles sit above every item (R-WB-15).
    private let toggleLayer = CALayer.quiet()
    private let hoverLayer = CAShapeLayer.quietShape()
    private let selectionLayer = CALayer.quiet()
    private let ringLayer = CALayer.quiet()
    private let marqueeLayer = CAShapeLayer.quietShape()
    private let guideLayer = CAShapeLayer.quietShape()
    private let sketchLayer = CAShapeLayer.quietShape()
    private let targetLayer = CAShapeLayer.quietShape()

    var dotColor: NSColor = .systemPurple {
        didSet { if dotColor != oldValue { updateGrid() } }
    }

    /// The tinted page behind the board. A change re-picks the map's colours.
    var backdrop = BoardBackdrop.plain {
        didSet {
            guard backdrop != oldValue else { return }
            sampledBoard = []
            refreshTones()
            scheduleBoardSample()
        }
    }

    /// The map's colours on this board (R-WB-16), from `board_tones`.
    private(set) var palette = MapPalette(dark: false)
    /// The board colours the palette was picked for, for test runs.
    private(set) var backdropColors: [String] = []
    /// The page colours last read from behind the board, and the wait before the next read.
    private var sampledBoard: [String] = []
    private var sampleWork: DispatchWorkItem?

    // What the canvas shows.
    private(set) var projectID: String?
    private var revision = -1
    private(set) var items: [String: BoardItem] = [:]
    /// Every id, back to front: sections first (R-WB-07).
    private var order: [String] = []
    private var records: [String: BoardItemRecord] = [:]
    private var arrowsByItem: [String: [String]] = [:]
    private(set) var selection: Set<String> = []
    private var restorePending = false

    // How it is drawn now.
    private var paintStep = 1.0
    private var showsDetail = true
    private var showsShadows = true
    private var isDark = false
    private var increaseContrast = NSWorkspace.shared.accessibilityDisplayShouldIncreaseContrast
    /// Follows the system setting. Test runs may switch it to check the plain fades.
    var reduceMotion = NSWorkspace.shared.accessibilityDisplayShouldReduceMotion
    private var paintGeneration = 0
    /// Painted pictures waiting to go on screen. A few go up each frame, so a big batch never stalls one frame.
    private var readyPictures: [(id: String, key: PaintKey, image: CGImage?)] = []
    private var showTimer: Timer?
    /// How many new pictures go on screen in one frame. Each one is copied to the window server.
    private static let picturesPerFrame = 24

    // What the person is doing.
    private var gesture: Gesture = .none
    private var liveOffset = CGVector.zero
    private var liveMoving: Set<String> = []
    private var liveRects: [String: CGRect] = [:]
    private(set) var editing: Editing?
    private var isLiveMagnifying = false
    private var isLiveScrolling = false
    private var glide: Glide?
    private var glideLink: CADisplayLink?
    /// Tidy Up's glide of the moved items to their saved places.
    private var tidyGlide: TidyGlide?
    private var tidyLink: CADisplayLink?
    /// The note brainstorm mode just added. If typing ends while it is still empty, it goes, and its
    /// arrow with it (OB-WB-9-FE AC 8).
    private(set) var brainstormNewID: String?
    // The mind map (OB-WB-12-FE).
    /// Each map card's place in the tree, from the engine's layout: parent, children, count and hidden flag.
    private(set) var mapTree: [String: MapPlace] = [:]
    /// Each map card's look, from the engine. Cards no curve touches are not here.
    private(set) var mapLooks: [String: CardLook] = [:]
    /// Where map cards show while that differs from their saved box: mid-glide, or laid out and not
    /// saved yet. `apply` keeps it, unlike `liveRects`.
    private var mapShown: [String: CGRect] = [:]
    private var mapGlide: MapGlide?
    private var mapLink: CADisplayLink?
    private var toggles: [String: CALayer] = [:]
    private var hovered: MapHover?
    /// A toggle held down, shown pressed until the mouse comes up.
    private var pressedToggle: String?
    /// The toggle Tab moved onto. Space folds or unfolds it, and it shows a focus ring.
    private(set) var focusedToggle: String?
    private let focusRing = CAShapeLayer.quietShape()
    private var settleWork: DispatchWorkItem?
    private var saveWork: DispatchWorkItem?
    private var selectionWork: DispatchWorkItem?
    private var observers: [NSObjectProtocol] = []
    private var lastZoomPublish = Date.distantPast

    init(model: AppModel) {
        self.model = model
        super.init(frame: .zero)
        wantsLayer = true
        setUpLayers()
        addSubview(grid)
        addSubview(scrollView)
        scrollView.canvas = self
        scrollView.drawsBackground = false
        scrollView.contentView.drawsBackground = false
        scrollView.hasHorizontalScroller = false
        scrollView.hasVerticalScroller = false
        scrollView.usesPredominantAxisScrolling = false
        scrollView.allowsMagnification = true
        scrollView.minMagnification = BoardEditor.zoomRange.lowerBound
        scrollView.maxMagnification = BoardEditor.zoomRange.upperBound
        scrollView.documentView = document
        document.canvas = self
        document.frame = CGRect(x: 0, y: 0, width: Self.extent, height: Self.extent)
        world.frame = document.bounds
        world.autoresizingMask = [.width, .height]
        document.addSubview(world)
        world.hostedLayer = worldLayer
        scrollView.contentView.postsBoundsChangedNotifications = true
        model.boardEditor.canvas = self
        observe()
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { fatalError("not used") }

    override var isFlipped: Bool { true }

    private func setUpLayers() {
        worldLayer.isGeometryFlipped = true
        worldLayer.frame = CGRect(x: 0, y: 0, width: Self.extent, height: Self.extent)
        // Sublayers place themselves in board points: board (0, 0) is at `origin`.
        worldLayer.sublayerTransform = CATransform3DMakeTranslation(Self.origin, Self.origin, 0)
        for layer in [sectionLayer, itemLayer, toggleLayer, overlayLayer] {
            layer.frame = .zero
            worldLayer.addSublayer(layer)
        }
        for layer in [hoverLayer, ringLayer, selectionLayer, targetLayer, marqueeLayer, guideLayer, sketchLayer] {
            overlayLayer.addSublayer(layer)
        }
        marqueeLayer.fillColor = Self.accent.withAlphaComponent(0.08).cgColor
        marqueeLayer.strokeColor = Self.accent.cgColor
        targetLayer.fillColor = nil
        targetLayer.strokeColor = Self.accent.cgColor
        guideLayer.fillColor = nil
        sketchLayer.fillColor = nil
        sketchLayer.lineCap = .round
        sketchLayer.lineJoin = .round
    }

    private func observe() {
        let center = NotificationCenter.default
        observers.append(center.addObserver(forName: NSView.boundsDidChangeNotification, object: scrollView.contentView,
                                            queue: .main) { [weak self] _ in
            MainActor.assumeIsolated { self?.viewMoved() }
        })
        let pairs: [(Notification.Name, @Sendable @MainActor (BoardCanvas) -> Void)] = [
            (NSScrollView.willStartLiveMagnifyNotification, { $0.liveMagnify(started: true) }),
            (NSScrollView.didEndLiveMagnifyNotification, { $0.liveMagnify(started: false) }),
            (NSScrollView.willStartLiveScrollNotification, { $0.liveScroll(started: true) }),
            (NSScrollView.didEndLiveScrollNotification, { $0.liveScroll(started: false) }),
        ]
        for (name, action) in pairs {
            observers.append(center.addObserver(forName: name, object: scrollView, queue: .main) { [weak self] _ in
                MainActor.assumeIsolated { if let self { action(self) } }
            })
        }
        let workspace = NSWorkspace.shared.notificationCenter
        observers.append(workspace.addObserver(forName: NSWorkspace.accessibilityDisplayOptionsDidChangeNotification,
                                               object: nil, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated { self?.accessibilityChanged() }
        })
    }

    func tearDown() {
        endEditing()
        saveViewport()
        stopGlide()
        finishTidyGlide()
        finishMapGlide()
        showTimer?.invalidate()
        showTimer = nil
        readyPictures = []
        for observer in observers {
            NotificationCenter.default.removeObserver(observer)
            NSWorkspace.shared.notificationCenter.removeObserver(observer)
        }
        observers = []
        if model?.boardEditor.canvas === self { model?.boardEditor.canvas = nil }
        model?.boardBusy = false
    }

    override func layout() {
        super.layout()
        // When the view changes size (brainstorm hides the sidebar and header), the board point in the
        // middle stays put, so nothing jumps (Design Brief, brainstorm mode).
        let size = scrollView.frame.size
        let kept = !restorePending && projectID != nil && size.width > 0 && size != bounds.size ? viewport : nil
        // A new size can show another part of the theme gradient behind the board.
        if size != bounds.size { scheduleBoardSample() }
        grid.frame = bounds
        scrollView.frame = bounds
        if let kept, glide == nil { setViewport(kept) }
        if restorePending, bounds.width > 0, bounds.height > 0 {
            restorePending = false
            restoreViewport()
        }
        updateGrid()
        refreshPictures()
    }

    override func viewDidChangeEffectiveAppearance() {
        super.viewDidChangeEffectiveAppearance()
        let dark = effectiveAppearance.bestMatch(from: [.darkAqua, .aqua]) == .darkAqua
        guard dark != isDark else { return }
        isDark = dark
        sampledBoard = []
        refreshTones(restyle: false)
        restyleAll()
        scheduleBoardSample()
    }

    /// Picks the map's colours for the board behind the canvas: the window colour in this appearance,
    /// tinted by the theme. Restyles when they change.
    /// Reads the page behind the board a moment after the theme, mode or size changes, once the
    /// page has drawn its new colours.
    func scheduleBoardSample() {
        sampleWork?.cancel()
        let work = DispatchWorkItem { [weak self] in self?.sampleBoard() }
        sampleWork = work
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.35, execute: work)
    }

    /// Draws the window behind the board off screen, with the board's own layers made clear for that
    /// one drawing, and reads a grid of small patches over its top three quarters. The dock sits in
    /// the bottom quarter. Each patch gives its middle value, which skips stray pixels of grain.
    func sampleBoard() {
        guard let window, let content = window.contentView, let layer, bounds.width > 80, bounds.height > 80 else { return }
        let rect = content.convert(bounds, from: self).intersection(content.bounds).integral
        guard rect.width > 80, rect.height > 80, let bitmap = content.bitmapImageRepForCachingDisplay(in: rect) else { return }
        let opacity = layer.opacity
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        layer.opacity = 0
        content.cacheDisplay(in: rect, to: bitmap)
        layer.opacity = opacity
        CATransaction.commit()
        let scale = Double(bitmap.pixelsWide) / rect.width
        var colors = Set<String>()
        for row in 0..<4 {
            for column in 0..<5 {
                let x = (rect.width * (0.1 + 0.2 * Double(column))) * scale
                let y = (rect.height * (0.08 + 0.2 * Double(row))) * scale
                var reds: [Double] = [], greens: [Double] = [], blues: [Double] = []
                for dy in 0..<6 {
                    for dx in 0..<6 {
                        guard let color = bitmap.colorAt(x: Int(x) + dx * 2, y: Int(y) + dy * 2)?.usingColorSpace(.sRGB)
                        else { continue }
                        reds.append(color.redComponent)
                        greens.append(color.greenComponent)
                        blues.append(color.blueComponent)
                    }
                }
                guard !reds.isEmpty else { continue }
                let middle = { (values: [Double]) in values.sorted()[values.count / 2] }
                colors.insert(MindMap.hex(NSColor(srgbRed: middle(reds), green: middle(greens), blue: middle(blues), alpha: 1)))
            }
        }
        sampledBoard = colors.sorted()
        refreshTones()
    }

    func refreshTones(restyle: Bool = true) {
        var window = NSColor.windowBackgroundColor
        effectiveAppearance.performAsCurrentDrawingAppearance {
            window = NSColor.windowBackgroundColor.usingColorSpace(.sRGB) ?? .gray
        }
        // The worked-out colours, then what the page really showed last time it was read.
        let colors = Array(Set(backdrop.colors(window: window, dark: isDark) + sampledBoard)).sorted()
        backdropColors = colors
        guard let tones = try? boardTones(backdrop: colors, dark: isDark) else { return }
        let next = MapPalette(tones: tones)
        guard next != palette else { return }
        palette = next
        if restyle { restyleAll() }
    }

    /// ⇧⌘0 is Zoom to Fit, and ⌘= or ⌘+ zooms in. Both are matched by key code here, because the key types ")" with Shift on many
    /// layouts and the menu could then miss it, or take it as ⌘0 (Home).
    override func performKeyEquivalent(with event: NSEvent) -> Bool {
        let flags = event.modifierFlags.intersection([.command, .option, .control, .shift])
        if event.type == .keyDown, event.keyCode == 29, flags == [.command, .shift] {
            zoomToFit()
            return true
        }
        // ⌘= and ⌘+ both zoom in, as in other Mac apps. They share the "=" key, so match its key code.
        // The menu item alone only fires for ⌘+, which needs Shift.
        if event.type == .keyDown, event.keyCode == 24, flags == [.command] || flags == [.command, .shift] {
            zoom(by: 1)
            return true
        }
        return super.performKeyEquivalent(with: event)
    }

    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        isDark = effectiveAppearance.bestMatch(from: [.darkAqua, .aqua]) == .darkAqua
        if window != nil {
            refreshTones(restyle: false)
            restyleAll()
            scheduleBoardSample()
            DispatchQueue.main.async { [weak self] in
                guard let self, let window = self.window, self.editing == nil else { return }
                if !(window.firstResponder is NSTextView) { window.makeFirstResponder(self.document) }
            }
        }
    }

    private func accessibilityChanged() {
        reduceMotion = NSWorkspace.shared.accessibilityDisplayShouldReduceMotion
        let contrast = NSWorkspace.shared.accessibilityDisplayShouldIncreaseContrast
        if contrast != increaseContrast {
            increaseContrast = contrast
            restyleAll()
            updateGrid()
        }
    }

    // MARK: Taking the model's board

    /// Shows the model's board. Called by SwiftUI after each change, and by the canvas itself right
    /// after its own saves, so a new note can take typing at once.
    func sync(items newItems: [BoardItem], projectID newProject: String?, revision newRevision: Int,
              selection newSelection: Set<String>, changedElsewhere: Set<String>) {
        if newProject != projectID {
            endEditing()
            saveViewport()
            clearBoard()
            projectID = newProject
            revision = -1
            restorePending = newProject != nil
        }
        if newRevision != revision {
            let firstLoad = revision == -1 || records.isEmpty && newItems.count > 1
            revision = newRevision
            apply(newItems, growsNew: !firstLoad, rings: changedElsewhere)
            if restorePending, bounds.width > 0 {
                restorePending = false
                restoreViewport()
            }
        }
        let kept = newSelection.filter { items[$0] != nil }
        if kept != selection {
            selection = kept
            drawSelection()
        }
        publishSelectionFrame()
    }

    func syncFromModel() {
        guard let model else { return }
        sync(items: model.boardItems, projectID: model.boardProjectID, revision: model.boardRevision,
             selection: model.boardSelection, changedElsewhere: model.boardChangedElsewhere)
    }

    private func clearBoard() {
        for record in records.values {
            record.layer.removeFromSuperlayer()
        }
        records = [:]
        items = [:]
        order = []
        arrowsByItem = [:]
        selection = []
        selectionLayer.sublayers = nil
        ringLayer.sublayers = nil
        finishMapGlide()
        mapShown = [:]
        mapTree = [:]
        mapLooks = [:]
        toggles = [:]
        toggleLayer.sublayers = nil
        focusedToggle = nil
        hovered = nil
        hoverLayer.path = nil
    }

    private func apply(_ newItems: [BoardItem], growsNew: Bool, rings: Set<String>) {
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        defer { CATransaction.commit() }
        let incoming = Dictionary(newItems.map { ($0.id, $0) }, uniquingKeysWith: { _, last in last })
        for id in records.keys where incoming[id] == nil {
            records[id]?.layer.removeFromSuperlayer()
            records[id] = nil
            if editing?.id == id {
                closeEditorWithoutSaving()
                model?.showBoardMessage(AppModel.boardRemovedMessage)
            }
        }
        var added: [BoardItemRecord] = []
        for item in newItems {
            if let record = records[item.id] {
                let old = record.item
                record.item = item
                if Self.looksDifferent(old, item) {
                    record.painted = nil
                    record.pending = nil
                    style(record)
                }
            } else {
                let record = makeRecord(item)
                records[item.id] = record
                style(record)
                added.append(record)
            }
        }
        items = incoming
        let newOrder = newItems.map(\.id)
        if newOrder != order {
            order = newOrder
            sectionLayer.sublayers = newItems.filter { $0.kind == .section }.compactMap { records[$0.id]?.layer }
            itemLayer.sublayers = newItems.filter { $0.kind != .section }.compactMap { records[$0.id]?.layer }
        }
        arrowsByItem = [:]
        for item in newItems where item.kind == .arrow {
            if let from = item.fromId { arrowsByItem[from, default: []].append(item.id) }
            if let to = item.toId { arrowsByItem[to, default: []].append(item.id) }
        }
        liveMoving = []
        liveOffset = .zero
        liveRects = [:]
        selectionLayer.setAffineTransform(.identity)
        refreshMap(added: Set(added.map(\.item.id)))
        for record in records.values { place(record) }
        drawToggles()
        if growsNew && !reduceMotion {
            for record in added { growIn(record.layer) }
        }
        if !rings.isEmpty { ring(rings) }
        selection = selection.filter { incoming[$0] != nil }
        drawSelection()
        refreshPictures()
    }

    /// Whether the item's picture or look changed. A move alone changes neither.
    private static func looksDifferent(_ a: BoardItem, _ b: BoardItem) -> Bool {
        a.text != b.text || a.color != b.color || a.shape != b.shape || a.width != b.width || a.height != b.height
            || a.points != b.points || a.kind != b.kind || a.collapsed != b.collapsed
    }

    private func makeRecord(_ item: BoardItem) -> BoardItemRecord {
        let layer: CALayer = item.kind == .arrow ? CAShapeLayer.quietShape() : CALayer.quiet()
        let record = BoardItemRecord(item: item, layer: layer)
        if item.kind == .section || item.kind == .arrow {
            let caption = CALayer.quiet()
            layer.addSublayer(caption)
            record.caption = caption
        }
        return record
    }

    // MARK: How items look

    private func restyleAll() {
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        for record in records.values {
            record.painted = nil
            record.pending = nil
            style(record)
            place(record)
        }
        drawToggles()
        drawSelection()
        CATransaction.commit()
        refreshPictures()
    }

    /// Sets everything about a layer's look that needs no picture.
    private func style(_ record: BoardItemRecord) {
        let item = record.item
        let layer = record.layer
        let fill = BoardPalette.fill(item.color)
        switch item.kind {
        case .note:
            layer.backgroundColor = fill.cgColor
            layer.cornerRadius = record.look == .centre ? 10 : 12
            layer.borderWidth = increaseContrast ? 1 : 0
            layer.borderColor = NSColor.black.withAlphaComponent(0.45).cgColor
            layer.shadowColor = NSColor.black.cgColor
            layer.shadowOpacity = showsShadows ? (isDark ? 0.45 : 0.16) : 0
            layer.shadowRadius = isDark ? 10 : 8
            layer.shadowOffset = CGSize(width: 0, height: isDark ? 5 : 3)
            styleCard(record)
        case .shape:
            layer.backgroundColor = showsDetail ? nil : fill.cgColor
            layer.cornerRadius = showsDetail ? 0 : (item.shape == "box" ? 0 : 12)
        case .text:
            layer.backgroundColor = showsDetail ? nil : BoardPalette.ink(item.color, dark: isDark).withAlphaComponent(0.3).cgColor
            layer.cornerRadius = 4
        case .section:
            layer.backgroundColor = fill.withAlphaComponent(isDark ? 0.16 : 0.45).cgColor
            layer.cornerRadius = 16
            layer.borderWidth = 1
            let border = isDark ? NSColor.white : NSColor.black
            layer.borderColor = border.withAlphaComponent(increaseContrast ? 0.6 : (isDark ? 0.32 : 0.3)).cgColor
            record.caption?.isHidden = !showsDetail
        case .arrow:
            guard let shape = layer as? CAShapeLayer else { break }
            shape.strokeColor = lineColor(of: item).cgColor
            shape.fillColor = nil
            shape.lineWidth = increaseContrast ? 2.4 : 1.8
            shape.lineCap = .round
            shape.lineJoin = .round
            record.caption?.isHidden = item.text.isEmpty || !showsDetail || record.hidesWords
        case .pen:
            break
        }
        if !showsDetail && item.kind != .pen && item.kind != .arrow {
            layer.contents = nil
            record.painted = nil
            record.caption?.contents = nil
        }
    }

    /// Puts a layer where its item is, with any drag or resize under way.
    private func place(_ record: BoardItemRecord) {
        let item = record.item
        switch item.kind {
        case .arrow:
            drawArrow(record)
        case .pen:
            record.layer.frame = rect(of: item.id).insetBy(dx: -PictureSpec.penPadding, dy: -PictureSpec.penPadding)
        default:
            let frame = rect(of: item.id)
            record.layer.frame = frame
            if item.kind == .note {
                let radius = record.layer.cornerRadius
                record.layer.shadowPath = CGPath(roundedRect: CGRect(origin: .zero, size: frame.size),
                                                 cornerWidth: radius, cornerHeight: radius, transform: nil)
                placeUnderline(record, in: frame)
            }
            if item.kind == .section, let caption = record.caption {
                caption.frame = CGRect(x: 14, y: 10, width: max(1, frame.width - 28), height: 18)
            }
        }
    }

    /// An item's box now: during a drag or resize, where it is on screen, not where it was saved.
    func rect(of id: String) -> CGRect {
        if let live = liveRects[id] { return live }
        guard let item = items[id] else { return .zero }
        let shown = mapShown[id] ?? item.rect
        if liveMoving.contains(id) { return shown.offsetBy(dx: liveOffset.dx, dy: liveOffset.dy) }
        return shown
    }

    /// The two end points of an arrow, on the facing edges of its items. Arrows that join the same
    /// two items sit side by side (OB-WB-7-FE edge case 1).
    func arrowEnds(_ arrow: BoardItem) -> (CGPoint, CGPoint)? {
        guard let from = arrow.fromId, let to = arrow.toId, items[from] != nil, items[to] != nil else { return nil }
        let a = rect(of: from), b = rect(of: to)
        if arrow.shape == "curve" { return curveEnds(from: from, a, to: to, b) }
        var start = Self.edgePoint(of: a, toward: CGPoint(x: b.midX, y: b.midY))
        var end = Self.edgePoint(of: b, toward: CGPoint(x: a.midX, y: a.midY))
        let siblings = (arrowsByItem[from] ?? []).filter { id in
            guard let other = items[id] else { return false }
            return Set([other.fromId, other.toId]) == Set([from, to])
        }.sorted()
        if siblings.count > 1, let index = siblings.firstIndex(of: arrow.id) {
            let dx = end.x - start.x, dy = end.y - start.y
            let length = max(1, hypot(dx, dy))
            let shift = (Double(index) - Double(siblings.count - 1) / 2) * 12
            let normal = CGVector(dx: -dy / length * shift, dy: dx / length * shift)
            start = CGPoint(x: start.x + normal.dx, y: start.y + normal.dy)
            end = CGPoint(x: end.x + normal.dx, y: end.y + normal.dy)
        }
        return (start, end)
    }

    static func edgePoint(of rect: CGRect, toward point: CGPoint) -> CGPoint {
        let center = CGPoint(x: rect.midX, y: rect.midY)
        let dx = point.x - center.x, dy = point.y - center.y
        guard dx != 0 || dy != 0 else { return center }
        let sx = dx == 0 ? Double.infinity : (rect.width / 2) / abs(dx)
        let sy = dy == 0 ? Double.infinity : (rect.height / 2) / abs(dy)
        let scale = min(sx, sy)
        return CGPoint(x: center.x + dx * scale, y: center.y + dy * scale)
    }

    static func arrowPath(from start: CGPoint, to end: CGPoint, head: Double = 10, curved: Bool = false) -> CGPath {
        let path = CGMutablePath()
        path.move(to: start)
        let dx = end.x - start.x, dy = end.y - start.y
        let control = CGPoint(x: (start.x + end.x) / 2 + dy * 0.24,
                              y: (start.y + end.y) / 2 - dx * 0.24)
        if curved {
            path.addQuadCurve(to: end, control: control)
        } else {
            path.addLine(to: end)
        }
        let tangent = curved ? control : start
        let angle = atan2(end.y - tangent.y, end.x - tangent.x)
        for side in [-1.0, 1.0] {
            let wing = angle + .pi - side * 0.45
            path.move(to: end)
            path.addLine(to: CGPoint(x: end.x + cos(wing) * head, y: end.y + sin(wing) * head))
        }
        return path
    }

    private func drawArrow(_ record: BoardItemRecord) {
        guard let shape = record.layer as? CAShapeLayer else { return }
        guard let (start, end) = arrowEnds(record.item) else {
            shape.path = nil
            return
        }
        let path = linePath(record.item, from: start, to: end)
        let box = path.boundingBoxOfPath.insetBy(dx: -12, dy: -12)
        shape.frame = box
        var move = CGAffineTransform(translationX: -box.minX, y: -box.minY)
        shape.path = path.copy(using: &move)
        foldLayer(record, folded: isFolded(record.item))
        if let caption = record.caption {
            let size = labelSize(record.item.text)
            caption.frame = CGRect(x: (start.x + end.x) / 2 - size.width / 2 - box.minX,
                                   y: (start.y + end.y) / 2 - size.height / 2 - box.minY,
                                   width: size.width, height: size.height)
        }
    }

    private func labelSize(_ text: String) -> CGSize {
        let measured = BoardPainter.measure(text, font: BoardFont.words(for: .label, kind: .arrow), width: 400)
        return CGSize(width: min(420, ceil(measured.width) + 18), height: 20)
    }

    private func growIn(_ layer: CALayer) {
        let scale = CABasicAnimation(keyPath: "transform.scale")
        scale.fromValue = 0.92
        scale.toValue = 1
        let fade = CABasicAnimation(keyPath: "opacity")
        fade.fromValue = 0
        fade.toValue = 1
        let group = CAAnimationGroup()
        group.animations = [scale, fade]
        group.duration = 0.15
        group.timingFunction = CAMediaTimingFunction(name: .easeOut)
        layer.add(group, forKey: "grow")
    }

    /// A gold ring for two seconds on items another writer changed (Design Brief G8): #8a6500 on the
    /// light board and #ffd63b on the dark one, for every item. A plain card rings its highlight box.
    private func ring(_ ids: Set<String>) {
        let zoom = scrollView.magnification
        let color = palette.agent.cgColor
        for id in ids {
            guard let item = items[id], !isFolded(item) else { continue }
            let layer = CAShapeLayer.quietShape()
            layer.fillColor = nil
            layer.strokeColor = color
            layer.lineWidth = 3 / zoom
            if item.kind == .arrow, let (start, end) = arrowEnds(item) {
                layer.path = linePath(item, from: start, to: end)
                layer.lineWidth = 6 / zoom
                layer.opacity = 0.7
            } else if records[id]?.look == .plain {
                let box = highlightBox(rect(of: id)).insetBy(dx: -4 / zoom, dy: -4 / zoom)
                layer.path = CGPath(roundedRect: box, cornerWidth: 12, cornerHeight: 12, transform: nil)
            } else {
                let box = rect(of: id).insetBy(dx: -4 / zoom, dy: -4 / zoom)
                let radius = records[id]?.look == .branch ? min(box.height / 2, 24) : 14
                layer.path = CGPath(roundedRect: box, cornerWidth: radius, cornerHeight: radius, transform: nil)
            }
            ringLayer.addSublayer(layer)
            let fade = CABasicAnimation(keyPath: "opacity")
            fade.fromValue = layer.opacity
            fade.toValue = 0
            fade.beginTime = CACurrentMediaTime() + 1.5
            fade.duration = 0.5
            fade.fillMode = .forwards
            fade.isRemovedOnCompletion = false
            layer.add(fade, forKey: "fade")
            DispatchQueue.main.asyncAfter(deadline: .now() + 2.05) { [weak layer] in layer?.removeFromSuperlayer() }
        }
    }

    // MARK: Pictures

    private static func step(for zoom: Double) -> Double {
        pictureSteps.first { $0 >= zoom - 0.0001 } ?? 4
    }

    private var backing: Double { Double(window?.backingScaleFactor ?? NSScreen.main?.backingScaleFactor ?? 2) }

    private func key(for record: BoardItemRecord) -> PaintKey {
        PaintKey(version: record.item.version, step: paintStep, width: record.item.width, height: record.item.height,
                 dark: isDark, contrast: increaseContrast, hidesWords: record.hidesWords,
                 style: (record.look.map { [.centre: 1, .branch: 2, .plain: 3][$0] ?? 0 } ?? 0) + (record.fits ? 10 : 0),
                 words: record.look == .plain ? palette.tones.words : "")
    }

    private func needsPicture(_ record: BoardItemRecord) -> Bool {
        switch record.item.kind {
        case .note, .text: showsDetail && !record.item.text.isEmpty
        case .shape: showsDetail
        case .section, .arrow: showsDetail && !record.item.text.isEmpty
        case .pen: true
        }
    }

    private func spec(for record: BoardItemRecord, step: Double) -> PictureSpec {
        let item = record.item
        let dark = isDark
        let ink = RGBA(BoardPalette.ink(item.color, dark: dark))
        let words = RGBA(BoardPalette.wordsOnFill)
        let fill = RGBA(BoardPalette.fill(item.color))
        let outline = RGBA(BoardPalette.wordsOnFill.withAlphaComponent(increaseContrast ? 0.95 : 0.7))
        var look = PictureSpec.Look.words
        var size = item.rect.size
        var text = item.text
        var points: [CGPoint] = []
        var labelFill = fill
        switch item.kind {
        case .note, .text: look = .words
        case .shape: look = .shape
        case .section:
            look = .title
            size = CGSize(width: max(1, Double(item.width) - 28), height: 18)
        case .arrow:
            look = .label
            size = labelSize(item.text)
            labelFill = RGBA(dark ? NSColor(white: 0.2, alpha: 1) : .white)
        case .pen:
            look = .pen
            size = CGSize(width: Double(item.width) + PictureSpec.penPadding * 2,
                          height: Double(item.height) + PictureSpec.penPadding * 2)
            points = item.points.map { CGPoint(x: Double($0.x), y: Double($0.y)) }
            text = ""
        }
        let labelOutline = RGBA((dark ? NSColor.white : NSColor.black).withAlphaComponent(0.18))
        var cardWords = words
        switch record.look {
        case .branch: cardWords = RGBA(.white)
        case .plain: cardWords = RGBA(palette.words)
        default: break
        }
        var spec = PictureSpec(
            look: look, size: size, text: text, shape: item.shape, points: points,
            fill: item.kind == .arrow ? labelFill : fill,
            ink: item.kind == .note || item.kind == .shape ? words : ink,
            words: item.kind == .text ? ink : item.kind == .note ? cardWords : words,
            outline: item.kind == .arrow ? labelOutline : outline,
            scale: PictureSpec.scale(for: size, step: item.kind == .pen ? max(0.5, step) : step, backing: backing),
            hidesWords: record.hidesWords
        )
        if item.kind == .note && record.fits {
            spec.wordsInset = MindMap.padding
            spec.centred = true
        }
        if item.kind == .note && record.look == .plain {
            spec.wordsInset = MindMap.padding
            spec.bottomGap = MindMap.lineWidth(contrast: increaseContrast) + MindMap.wordsAboveUnderline
        }
        return spec
    }

    /// Gives every item near the view the picture it needs at the current zoom step, and drops the
    /// pictures of items far away, so picture memory stays near one screen's worth.
    func refreshPictures() {
        guard projectID != nil, bounds.width > 0 else { return }
        let visible = visibleBoardRect()
        let near = visible.insetBy(dx: -visible.width * 0.5, dy: -visible.height * 0.5)
        let far = visible.insetBy(dx: -visible.width * 1.5, dy: -visible.height * 1.5)
        var jobs: [(String, PaintKey, PictureSpec, BoardItemKind)] = []
        for record in records.values {
            let item = record.item
            let box = item.kind == .arrow ? (arrowBounds(item) ?? .zero) : rect(of: item.id)
            if !box.intersects(far) {
                // While the view moves, keep what is painted: dropping it now means sending it again
                // when the motion turns back.
                if record.painted != nil, !isMoving {
                    record.layer.contents = nil
                    record.caption?.contents = nil
                    record.painted = nil
                }
                continue
            }
            guard needsPicture(record) else {
                if record.painted != nil {
                    record.layer.contents = nil
                    record.caption?.contents = nil
                    record.painted = nil
                }
                continue
            }
            guard box.intersects(near) else { continue }
            let wanted = key(for: record)
            if record.painted == wanted || record.pending == wanted { continue }
            record.pending = wanted
            jobs.append((item.id, wanted, spec(for: record, step: paintStep), item.kind))
        }
        guard !jobs.isEmpty else { return }
        paintGeneration += 1
        let generation = paintGeneration
        let work = jobs
        Task.detached(priority: .userInitiated) { [weak self] in
            let images = work.map { BoardPainter.paint($0.2, kind: $0.3) }
            await MainActor.run {
                guard let self else { return }
                _ = generation
                for (index, job) in work.enumerated() {
                    self.readyPictures.append((job.0, job.1, images[index]))
                }
                self.showReadyPictures()
            }
        }
    }

    /// Puts up to `picturesPerFrame` waiting pictures on screen, then waits a frame for the rest.
    private func showReadyPictures() {
        guard !readyPictures.isEmpty else {
            showTimer?.invalidate()
            showTimer = nil
            return
        }
        let batch = readyPictures.prefix(Self.picturesPerFrame)
        readyPictures.removeFirst(batch.count)
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        for ready in batch {
            guard let record = records[ready.id], record.pending == ready.key else { continue }
            show(ready.image, key: ready.key, on: record)
        }
        CATransaction.commit()
        if readyPictures.isEmpty {
            showTimer?.invalidate()
            showTimer = nil
        } else if showTimer == nil {
            let timer = Timer(timeInterval: 1.0 / 120, repeats: true) { [weak self] _ in
                MainActor.assumeIsolated { self?.showReadyPictures() }
            }
            RunLoop.main.add(timer, forMode: .common)
            showTimer = timer
        }
    }

    /// The view is panning, zooming or gliding.
    private var isMoving: Bool { isLiveMagnifying || isLiveScrolling || glide != nil }

    /// Paints one item now, on the main thread: for the item being typed in, so it never flickers.
    private func paintNow(_ record: BoardItemRecord) {
        guard needsPicture(record) || record.item.kind == .note || record.item.kind == .text else { return }
        let wanted = key(for: record)
        let image = BoardPainter.paint(spec(for: record, step: paintStep), kind: record.item.kind)
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        record.pending = wanted
        show(image, key: wanted, on: record)
        CATransaction.commit()
    }

    private func show(_ image: CGImage?, key: PaintKey, on record: BoardItemRecord) {
        record.pending = nil
        record.painted = key
        switch record.item.kind {
        case .section, .arrow:
            record.caption?.contents = image
            record.caption?.isHidden = image == nil || !showsDetail || record.hidesWords
        default:
            record.layer.contents = image
        }
    }

    private func arrowBounds(_ arrow: BoardItem) -> CGRect? {
        guard let (start, end) = arrowEnds(arrow) else { return nil }
        return linePath(arrow, from: start, to: end).boundingBoxOfPath
    }

    // MARK: The view: pan, zoom, dots

    func visibleBoardRect() -> CGRect {
        scrollView.documentVisibleRect.offsetBy(dx: -Self.origin, dy: -Self.origin)
    }

    var viewport: BoardViewport {
        let visible = visibleBoardRect()
        return BoardViewport(centerX: visible.midX, centerY: visible.midY, zoom: scrollView.magnification)
    }

    func setViewport(_ viewport: BoardViewport) {
        let zoom = viewport.zoom.clamped(to: BoardEditor.zoomRange)
        if abs(scrollView.magnification - zoom) > 0.0001 { scrollView.magnification = zoom }
        let size = scrollView.contentView.bounds.size
        let center = CGPoint(x: viewport.centerX + Self.origin, y: viewport.centerY + Self.origin)
        scrollView.contentView.scroll(to: CGPoint(x: center.x - size.width / 2, y: center.y - size.height / 2))
        scrollView.reflectScrolledClipView(scrollView.contentView)
    }

    private func restoreViewport() {
        guard let projectID, let model else { return }
        if let saved = model.boardViewport(for: projectID) {
            setViewport(saved)
        } else {
            setViewport(fitViewport(maxZoom: 1) ?? BoardViewport(centerX: 0, centerY: 0, zoom: 1))
        }
        zoomSettled()
    }

    func saveViewport() {
        saveWork?.cancel()
        guard let projectID, let model, bounds.width > 0, !restorePending else { return }
        model.saveBoardViewport(viewport, for: projectID)
    }

    private func scheduleViewportSave() {
        saveWork?.cancel()
        let work = DispatchWorkItem { [weak self] in self?.saveViewport() }
        saveWork = work
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.6, execute: work)
    }

    /// Every pan or zoom frame: move the dots, swap detail at the 25% line, and fetch pictures for
    /// items coming into view. Nothing repaints at a new scale until the zoom settles.
    private func viewMoved() {
        let zoom = scrollView.magnification
        updateGrid()
        let detail = zoom >= Self.detailZoom
        let shadows = zoom >= Self.shadowZoom
        if detail != showsDetail || shadows != showsShadows {
            showsDetail = detail
            showsShadows = shadows
            CATransaction.begin()
            CATransaction.setDisableActions(true)
            for record in records.values { style(record) }
            CATransaction.commit()
        }
        refreshPictures()
        if isLiveMagnifying {
            if Date().timeIntervalSince(lastZoomPublish) > 0.1 { publishZoom() }
        } else if glide == nil && abs(zoom - (editor?.zoom ?? zoom)) > 0.0001 {
            // A zoom that came without a pinch (the ⌘ scroll wheel): settle once it stops.
            scheduleSettle()
        }
        if editor?.selectionFrame != nil { editor?.selectionFrame = nil }
        if case .none = gesture {
            selectionWork?.cancel()
            let work = DispatchWorkItem { [weak self] in self?.publishSelectionFrame() }
            selectionWork = work
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.2, execute: work)
        }
        scheduleViewportSave()
    }

    private func publishZoom() {
        lastZoomPublish = Date()
        let zoom = scrollView.magnification
        if abs((editor?.zoom ?? 0) - zoom) > 0.0001 { editor?.zoom = zoom }
    }

    private func liveMagnify(started: Bool) {
        isLiveMagnifying = started
        model?.boardBusy = started || isBusyGesture
        if !started { zoomSettled() }
    }

    private func liveScroll(started: Bool) {
        isLiveScrolling = started
        if !started { publishSelectionFrame() }
    }

    private func scheduleSettle() {
        settleWork?.cancel()
        let work = DispatchWorkItem { [weak self] in self?.zoomSettled() }
        settleWork = work
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.15, execute: work)
    }

    /// After a pinch ends, or 150 ms after the last zoom step: paint visible items at the new step.
    func zoomSettled() {
        settleWork?.cancel()
        publishZoom()
        let step = Self.step(for: scrollView.magnification)
        if step != paintStep {
            paintStep = step
        }
        drawSelection()
        refreshPictures()
        publishSelectionFrame()
        scheduleViewportSave()
    }

    private func updateGrid() {
        let zoom = scrollView.magnification
        let visible = scrollView.documentVisibleRect
        let fade = ((zoom - Self.detailZoom) / 0.10).clamped(to: 0...1)
        grid.update(
            tile: 24 * zoom,
            phase: CGPoint(x: (visible.minX - Self.origin) * zoom, y: (visible.minY - Self.origin) * zoom),
            color: dotColor.withAlphaComponent((isDark ? 0.30 : 0.34) * (increaseContrast ? 2 : 1)),
            opacity: fade, size: bounds.size
        )
    }

    // MARK: Zoom commands

    func zoom(by direction: Int) {
        let current = glide?.to.zoom ?? scrollView.magnification
        let steps = BoardEditor.zoomSteps
        let target = direction > 0
            ? steps.first { $0 > current + 0.001 } ?? steps.last!
            : steps.last { $0 < current - 0.001 } ?? steps.first!
        var next = glide?.to ?? viewport
        next.zoom = target
        glideTo(next, duration: 0.2)
    }

    func zoom(to level: Double) {
        var next = viewport
        next.zoom = level
        glideTo(next, duration: 0.2)
    }

    /// Shows every item, down to the 10% limit and never past 100%.
    func zoomToFit() {
        glideTo(fitViewport(maxZoom: 1) ?? BoardViewport(centerX: 0, centerY: 0, zoom: 1), duration: 0.25)
    }

    func fitViewport(maxZoom: Double) -> BoardViewport? {
        let boxes = items.values.filter { $0.kind != .arrow }.map(\.rect)
        guard let first = boxes.first else { return nil }
        let all = boxes.dropFirst().reduce(first) { $0.union($1) }
        let size = scrollView.contentView.frame.size
        guard size.width > 0, size.height > 0 else { return nil }
        let pad = 64.0, dock = 80.0
        let zoom = min((size.width - pad * 2) / max(all.width, 1), (size.height - pad * 2 - dock) / max(all.height, 1))
            .clamped(to: BoardEditor.zoomRange.lowerBound...maxZoom)
        // Lift the middle a little, so nothing hides behind the dock.
        return BoardViewport(centerX: all.midX, centerY: all.midY + dock / 2 / zoom, zoom: zoom)
    }

    private struct Glide {
        let from: BoardViewport
        let to: BoardViewport
        let start: CFTimeInterval
        let duration: CFTimeInterval
    }

    /// An app-started glide of the view. With Reduce Motion it jumps instead (OB-WB-10-FE AC 10).
    func glideTo(_ target: BoardViewport, duration: Double) {
        var target = target
        target.zoom = target.zoom.clamped(to: BoardEditor.zoomRange)
        if reduceMotion || window == nil {
            stopGlide()
            setViewport(target)
            zoomSettled()
            return
        }
        let next = Glide(from: viewport, to: target, start: CACurrentMediaTime(), duration: duration)
        glide = next
        // With no screen frames (the screen asleep or locked), finish the glide by jumping to its end.
        DispatchQueue.main.asyncAfter(deadline: .now() + duration + 0.25) { [weak self] in
            guard let self, let glide = self.glide, glide.start == next.start else { return }
            self.stopGlide()
            self.setViewport(glide.to)
            self.zoomSettled()
        }
        if glideLink == nil {
            let link = displayLink(target: self, selector: #selector(glideTick(_:)))
            link.add(to: .main, forMode: .common)
            glideLink = link
        }
    }

    @objc private func glideTick(_ link: CADisplayLink) {
        guard let glide else {
            stopGlide()
            return
        }
        let t = ((CACurrentMediaTime() - glide.start) / glide.duration).clamped(to: 0...1)
        let eased = 1 - pow(1 - t, 3)
        // Zoom moves evenly in ratio, so a step in and a step out feel the same.
        let zoom = glide.from.zoom * pow(glide.to.zoom / glide.from.zoom, eased)
        setViewport(BoardViewport(centerX: glide.from.centerX + (glide.to.centerX - glide.from.centerX) * eased,
                                  centerY: glide.from.centerY + (glide.to.centerY - glide.from.centerY) * eased,
                                  zoom: zoom))
        if t >= 1 {
            stopGlide()
            scheduleSettle()
        }
    }

    private func stopGlide() {
        glide = nil
        glideLink?.invalidate()
        glideLink = nil
    }

    // MARK: Selection

    func setSelection(_ ids: Set<String>) {
        let kept = ids.filter { items[$0] != nil }
        if let focused = focusedToggle, kept != [focused] { focusToggle(nil) }
        guard kept != selection || model?.boardSelection != kept else { return }
        selection = kept
        if model?.boardSelection != kept { model?.boardSelection = kept }
        drawSelection()
    }

    /// Map cards and cards made in brainstorm mode size themselves to their words, so they show no handles.
    private func isResizable(_ item: BoardItem) -> Bool {
        if item.kind == .note && (mapLooks[item.id] != nil || records[item.id]?.fits == true) { return false }
        return item.kind == .note || item.kind == .shape || item.kind == .text || item.kind == .section
    }

    /// Outlines the chosen items, with corner handles when one item that can be resized is chosen.
    private func drawSelection() {
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        defer { CATransaction.commit() }
        selectionLayer.sublayers = nil
        let zoom = scrollView.magnification
        let accent = Self.accent.cgColor
        for id in selection {
            guard let item = items[id], !isFolded(item) else { continue }
            let outline = CAShapeLayer.quietShape()
            outline.fillColor = nil
            outline.strokeColor = accent
            if item.kind == .arrow {
                guard let (start, end) = arrowEnds(item) else { continue }
                outline.path = linePath(item, from: start, to: end)
                outline.lineWidth = 5 / zoom
                outline.opacity = 0.45
                outline.lineCap = .round
            } else if let look = records[id]?.look, look != .centre {
                // A plain card rings its highlight box, a pill its own round ends, in fixed blues (G35).
                let card = rect(of: id)
                let box = (look == .plain ? highlightBox(card) : card).insetBy(dx: -3 / zoom, dy: -3 / zoom)
                let radius = look == .plain ? 8 + 3 / zoom : min(card.height / 2, 20) + 3 / zoom
                outline.path = CGPath(roundedRect: box, cornerWidth: radius, cornerHeight: radius, transform: nil)
                outline.strokeColor = palette.selection.cgColor
                outline.lineWidth = (increaseContrast ? 3 : 2) / zoom
            } else {
                let box = rect(of: id).insetBy(dx: -3 / zoom, dy: -3 / zoom)
                let radius = item.kind == .note ? 14.0 : item.kind == .section ? 18 : 4
                outline.path = CGPath(roundedRect: box, cornerWidth: radius, cornerHeight: radius, transform: nil)
                outline.lineWidth = (increaseContrast ? 3 : 2) / zoom
            }
            selectionLayer.addSublayer(outline)
        }
        publishBranchState()
        if selection.count == 1, let id = selection.first, let item = items[id], isResizable(item), editing == nil {
            let size = 9 / zoom
            for corner in corners(of: rect(of: id)) {
                let handle = CAShapeLayer.quietShape()
                handle.path = CGPath(roundedRect: CGRect(x: corner.x - size / 2, y: corner.y - size / 2, width: size, height: size),
                                     cornerWidth: 2 / zoom, cornerHeight: 2 / zoom, transform: nil)
                handle.fillColor = NSColor.white.cgColor
                handle.strokeColor = accent
                handle.lineWidth = 1.5 / zoom
                selectionLayer.addSublayer(handle)
            }
        }
    }

    private func corners(of rect: CGRect) -> [CGPoint] {
        [CGPoint(x: rect.minX, y: rect.minY), CGPoint(x: rect.maxX, y: rect.minY),
         CGPoint(x: rect.minX, y: rect.maxY), CGPoint(x: rect.maxX, y: rect.maxY)]
    }

    /// Tells the selection bar where the chosen items sit on screen, once nothing is moving.
    func publishSelectionFrame() {
        guard let editor else { return }
        var frame: CGRect?
        if case .none = gesture, !isLiveMagnifying, !isLiveScrolling, glide == nil, tidyGlide == nil, editing == nil,
           !selection.isEmpty {
            let boxes = selection.compactMap { id -> CGRect? in
                guard let item = items[id] else { return nil }
                return item.kind == .arrow ? arrowBounds(item) : rect(of: id)
            }
            if let first = boxes.first {
                let union = boxes.dropFirst().reduce(first) { $0.union($1) }
                let onScreen = convert(union.offsetBy(dx: Self.origin, dy: Self.origin), from: document)
                if onScreen.intersects(bounds) { frame = onScreen }
            }
        }
        if editor.selectionFrame != frame { editor.selectionFrame = frame }
    }

    func selectAll() {
        endEditing()
        setSelection(Set(order.filter { id in items[id].map { !isFolded($0) } ?? false }))
        publishSelectionFrame()
    }

    /// Tab and Shift-Tab move through the items in reading order (Design Brief G11).
    func selectNext(_ direction: Int) {
        let readable = items.values.filter { $0.kind != .arrow && !isFolded($0) }
            .sorted { ($0.y, $0.x, $0.id) < ($1.y, $1.x, $1.id) }
        guard !readable.isEmpty else { return }
        let current = selection.count == 1 ? readable.firstIndex { selection.contains($0.id) } : nil
        let next = current.map { ($0 + direction + readable.count) % readable.count } ?? (direction > 0 ? 0 : readable.count - 1)
        setSelection([readable[next].id])
        reveal(readable[next].rect)
        publishSelectionFrame()
    }

    /// Glides the view so `rect` is on screen, when it isn't.
    private func reveal(_ rect: CGRect) {
        let visible = visibleBoardRect().insetBy(dx: 40 / scrollView.magnification, dy: 40 / scrollView.magnification)
        guard !visible.contains(rect) else { return }
        var next = viewport
        next.centerX = rect.midX
        next.centerY = rect.midY
        glideTo(next, duration: 0.25)
    }

    // MARK: Hit testing

    /// The top item under a board point, or nil. Sections sit behind everything else.
    func item(at point: CGPoint) -> BoardItem? {
        let zoom = scrollView.magnification
        let reach = 6 / zoom
        for id in order.reversed() {
            guard let item = items[id], !isFolded(item) else { continue }
            switch item.kind {
            case .arrow where !item.shape.isEmpty:
                // A curve is hit within 8 points of its line, or the usual reach when zoomed out.
                if let (start, end) = arrowEnds(item),
                   linePath(item, from: start, to: end)
                       .copy(strokingWithWidth: max(8, reach * 2), lineCap: .round, lineJoin: .round, miterLimit: 1)
                       .contains(point) {
                    return item
                }
            case .arrow:
                if let (start, end) = arrowEnds(item), Self.distance(point, toSegment: start, end) <= reach { return item }
            case .pen:
                let box = rect(of: id)
                let pickRadius = reach + BoardPainter.penWidth(item.shape) / 2
                guard box.insetBy(dx: -pickRadius, dy: -pickRadius).contains(point) else { continue }
                let points = item.points.map { CGPoint(x: box.minX + Double($0.x), y: box.minY + Double($0.y)) }
                if zip(points, points.dropFirst()).contains(where: { Self.distance(point, toSegment: $0, $1) <= pickRadius }) {
                    return item
                }
            default:
                if rect(of: id).contains(point) { return item }
            }
        }
        return nil
    }

    static func distance(_ point: CGPoint, toSegment a: CGPoint, _ b: CGPoint) -> Double {
        let dx = b.x - a.x, dy = b.y - a.y
        let lengthSquared = dx * dx + dy * dy
        guard lengthSquared > 0 else { return hypot(point.x - a.x, point.y - a.y) }
        let t = (((point.x - a.x) * dx + (point.y - a.y) * dy) / lengthSquared).clamped(to: 0...1)
        return hypot(point.x - (a.x + t * dx), point.y - (a.y + t * dy))
    }

    private func handle(at point: CGPoint) -> Int? {
        guard selection.count == 1, let id = selection.first, let item = items[id], isResizable(item) else { return nil }
        let reach = 7 / scrollView.magnification
        return corners(of: rect(of: id)).firstIndex { hypot($0.x - point.x, $0.y - point.y) <= reach }
    }

    /// How many items have layers. Test runs wait on it.
    var shownCount: Int { records.count }

    /// Where a board point sits in the window. Test runs use it to make mouse events.
    func windowPoint(of point: CGPoint) -> CGPoint {
        document.convert(CGPoint(x: point.x + Self.origin, y: point.y + Self.origin), to: nil)
    }

    func boardPoint(_ event: NSEvent) -> CGPoint {
        let point = document.convert(event.locationInWindow, from: nil)
        return CGPoint(x: point.x - Self.origin, y: point.y - Self.origin)
    }

    // MARK: Gestures

    private enum Gesture {
        case none
        /// The mouse went down on an item and hasn't moved far yet.
        case pressed(start: CGPoint, item: String, narrowTo: String?)
        case moving(Move)
        case resizing(id: String, anchor: CGPoint, start: CGRect)
        case marquee(start: CGPoint, base: Set<String>)
        case shape(start: CGPoint)
        case pen([CGPoint])
        case arrow(from: String, target: String?, end: CGPoint)
        /// The mouse went down on a mind map toggle. It flips when the mouse comes up on it.
        case toggle(String)
    }

    private struct Move {
        let start: CGPoint
        let ids: [String]
        let box: CGRect
        let snapper: Snapper
    }

    private var isBusyGesture: Bool {
        switch gesture {
        case .none, .pressed, .marquee: false
        default: true
        }
    }

    func pressDown(_ event: NSEvent) {
        focusToggle(nil)
        if editing != nil { endEditing() }
        window?.makeFirstResponder(document)
        stopGlide()
        let point = boardPoint(event)
        let shift = event.modifierFlags.contains(.shift)
        guard let editor else { return }
        // A toggle wins any click where its target meets a card, and never chooses the card (AC 23).
        if let toggled = toggle(at: point) {
            gesture = .toggle(toggled)
            pressedToggle = toggled
            drawToggles()
            return
        }
        switch editor.tool {
        case .select:
            if !shift, let corner = handle(at: point), let id = selection.first {
                let box = rect(of: id)
                gesture = .resizing(id: id, anchor: corners(of: box)[3 - corner], start: box)
                return
            }
            guard let hit = item(at: point) else {
                if !shift { setSelection([]) }
                gesture = .marquee(start: point, base: shift ? selection : [])
                return
            }
            if event.clickCount >= 2, hit.kind != .pen {
                gesture = .none
                beginEditing(hit.id)
                return
            }
            if shift {
                var chosen = selection
                if chosen.contains(hit.id) { chosen.remove(hit.id) } else { chosen.insert(hit.id) }
                setSelection(chosen)
                gesture = chosen.contains(hit.id) ? .pressed(start: point, item: hit.id, narrowTo: nil) : .none
            } else if selection.contains(hit.id) {
                gesture = .pressed(start: point, item: hit.id, narrowTo: selection.count > 1 ? hit.id : nil)
            } else {
                setSelection([hit.id])
                gesture = .pressed(start: point, item: hit.id, narrowTo: nil)
            }
        case .note, .text, .section:
            if let kind = editor.tool.kind { add(kind, at: point) }
        case .shape:
            gesture = .shape(start: point)
            model?.boardBusy = true
            sketchLayer.strokeColor = BoardPalette.wordsOnFill.cgColor
            sketchLayer.fillColor = BoardPalette.fill(editor.color(for: .shape)).withAlphaComponent(0.65).cgColor
            sketchLayer.lineWidth = 1.5
            sketchLayer.isHidden = false
        case .pen:
            gesture = .pen([point])
            model?.boardBusy = true
            sketchLayer.strokeColor = BoardPalette.ink(editor.color(for: .pen), dark: isDark).cgColor
            sketchLayer.lineWidth = BoardPainter.penWidth(editor.penStyle)
            sketchLayer.path = nil
            sketchLayer.isHidden = false
        case .arrow:
            if let hit = item(at: point), hit.kind != .arrow {
                gesture = .arrow(from: hit.id, target: nil, end: point)
                model?.boardBusy = true
                sketchLayer.strokeColor = BoardPalette.ink(editor.color(for: .arrow), dark: isDark).cgColor
                sketchLayer.lineWidth = 1.8
                sketchLayer.isHidden = false
            }
        }
        publishSelectionFrame()
    }

    func pressDragged(_ event: NSEvent) {
        if case .none = gesture { return }
        document.autoscroll(with: event)
        let point = boardPoint(event)
        let zoom = scrollView.magnification
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        defer { CATransaction.commit() }
        switch gesture {
        case .none:
            break
        case .toggle(let id):
            let over = toggle(at: point) == id
            if (pressedToggle == id) != over {
                pressedToggle = over ? id : nil
                drawToggles()
            }
        case .pressed(let start, _, _):
            guard hypot(point.x - start.x, point.y - start.y) * zoom > 3 else { return }
            beginMove(from: start)
            dragMove(to: point, snaps: !event.modifierFlags.contains(.command))
        case .moving:
            dragMove(to: point, snaps: !event.modifierFlags.contains(.command))
        case .resizing(let id, let anchor, _):
            model?.boardBusy = true
            let limit = items[id]?.kind == .section ? 20_000.0 : 4_000
            var box = CGRect(x: min(anchor.x, point.x), y: min(anchor.y, point.y),
                             width: abs(point.x - anchor.x), height: abs(point.y - anchor.y))
            box.size.width = box.width.clamped(to: 24...limit)
            box.size.height = box.height.clamped(to: 24...limit)
            if point.x < anchor.x { box.origin.x = anchor.x - box.width }
            if point.y < anchor.y { box.origin.y = anchor.y - box.height }
            liveRects = [id: box]
            if let record = records[id] { place(record) }
            for arrow in arrowsByItem[id] ?? [] { if let record = records[arrow] { place(record) } }
            drawSelection()
        case .marquee(let start, let base):
            let box = CGRect(x: min(start.x, point.x), y: min(start.y, point.y),
                             width: abs(point.x - start.x), height: abs(point.y - start.y))
            marqueeLayer.path = CGPath(rect: box, transform: nil)
            marqueeLayer.lineWidth = 1 / zoom
            marqueeLayer.isHidden = false
            let inside = items.values.filter { item in
                if isFolded(item) { return false }
                return switch item.kind {
                case .section: box.contains(item.rect)
                case .arrow: arrowBounds(item).map { box.contains(CGPoint(x: $0.midX, y: $0.midY)) } ?? false
                default: box.intersects(item.rect)
                }
            }.map(\.id)
            setSelection(base.union(inside))
        case .shape(let start):
            guard let editor else { return }
            sketchLayer.path = BoardPainter.shapePath(editor.shape, in: shapeBox(from: start, to: point))
        case .pen(var points):
            if let last = points.last, hypot(point.x - last.x, point.y - last.y) * zoom >= 1.5 {
                points.append(point)
                gesture = .pen(points)
                let path = CGMutablePath()
                path.addLines(between: points)
                sketchLayer.path = path
            }
        case .arrow(let from, _, _):
            var target: String?
            if let hit = item(at: point), hit.kind != .arrow, hit.id != from { target = hit.id }
            gesture = .arrow(from: from, target: target, end: point)
            let start = Self.edgePoint(of: rect(of: from), toward: point)
            sketchLayer.path = Self.arrowPath(from: start, to: point, curved: editor?.arrowStyle == "curved-arrow")
            if let target {
                let box = rect(of: target).insetBy(dx: -4 / zoom, dy: -4 / zoom)
                targetLayer.path = CGPath(roundedRect: box, cornerWidth: 14, cornerHeight: 14, transform: nil)
                targetLayer.lineWidth = 2 / zoom
                targetLayer.isHidden = false
            } else {
                targetLayer.isHidden = true
            }
        }
    }

    func pressUp(_ event: NSEvent) {
        let ended = gesture
        gesture = .none
        defer {
            model?.boardBusy = isLiveMagnifying
            if editor?.dockFaded == true { editor?.dockFaded = false }
            publishSelectionFrame()
        }
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        sketchLayer.isHidden = true
        sketchLayer.path = nil
        sketchLayer.fillColor = nil
        targetLayer.isHidden = true
        marqueeLayer.isHidden = true
        CATransaction.commit()
        switch ended {
        case .none, .marquee:
            break
        case .toggle(let id):
            let flips = pressedToggle == id
            pressedToggle = nil
            drawToggles()
            if flips { flipCollapse(id) }
        case .pressed(_, _, let narrowTo):
            if let narrowTo { setSelection([narrowTo]) }
        case .moving(let move):
            fadeGuides()
            commitMove(move)
        case .resizing(let id, _, _):
            guard let item = items[id], let box = liveRects[id], box != item.rect else {
                liveRects = [:]
                syncFromModel()
                return
            }
            model?.updateBoardItems([BoardItemChange(item: item, rect: box.integral)])
            liveRects = [:]
            forceReplace()
        case .shape(let start):
            let end = boardPoint(event)
            guard hypot(end.x - start.x, end.y - start.y) * scrollView.magnification > 3 else { return }
            add(.shape, at: start, drawnBox: shapeBox(from: start, to: end))
        case .pen(let points):
            commitPen(points)
        case .arrow(let from, let target, _):
            guard let target, target != from else { return }
            let arrow = NewBoardItem(refName: nil, kind: .arrow, x: 0, y: 0, width: 0, height: 0, text: "",
                                     color: editor?.color(for: .arrow) ?? "ink", shape: editor?.arrowStyle ?? "", points: [], from: from, to: target)
            model?.addBoardItems([arrow])
            syncFromModel()
        }
    }

    /// After a save or a failed one: put every layer back where the model says.
    private func forceReplace() {
        liveMoving = []
        liveOffset = .zero
        liveRects = [:]
        revision = -2
        syncFromModel()
    }

    private func beginMove(from start: CGPoint) {
        // The chosen items, plus everything whose centre sits inside a chosen section (OB-WB-6-FE AC 4).
        var moving = Set(selection.filter { items[$0]?.kind != .arrow })
        for id in selection {
            guard let section = items[id], section.kind == .section else { continue }
            for other in items.values where other.kind != .arrow && other.id != id && section.rect.contains(other.center) {
                moving.insert(other.id)
            }
        }
        // Dragging a map's centre card moves the whole map, hidden cards too (Q13).
        for id in moving where mapTree[id]?.parentId == nil {
            moving.formUnion(descendants(of: id))
        }
        guard !moving.isEmpty else {
            gesture = .none
            return
        }
        let boxes = moving.map { rect(of: $0) }
        let box = boxes.dropFirst().reduce(boxes[0]) { $0.union($1) }
        let others = items.values.filter { $0.kind != .arrow && !moving.contains($0.id) }.map(\.rect)
        gesture = .moving(Move(start: start, ids: Array(moving), box: box, snapper: Snapper(others)))
        liveMoving = moving
        model?.boardBusy = true
        editor?.selectionFrame = nil
    }

    private func dragMove(to point: CGPoint, snaps: Bool) {
        guard case .moving(let move) = gesture else { return }
        let zoom = scrollView.magnification
        var offset = CGVector(dx: point.x - move.start.x, dy: point.y - move.start.y)
        let moved = move.box.offsetBy(dx: offset.dx, dy: offset.dy)
        var guides: [(CGPoint, CGPoint)] = []
        if snaps {
            let snap = move.snapper.snap(moved, within: Self.snapDistance / zoom)
            offset.dx += snap.dx
            offset.dy += snap.dy
            guides = snap.guides(for: moved.offsetBy(dx: snap.dx, dy: snap.dy))
        }
        liveOffset = offset
        var arrows = Set<String>()
        for id in move.ids {
            if let record = records[id] { place(record) }
            arrows.formUnion(arrowsByItem[id] ?? [])
        }
        for id in arrows { if let record = records[id] { place(record) } }
        selectionLayer.setAffineTransform(CGAffineTransform(translationX: offset.dx, y: offset.dy))
        let path = CGMutablePath()
        for (a, b) in guides {
            path.move(to: a)
            path.addLine(to: b)
        }
        guideLayer.removeAllAnimations()
        guideLayer.opacity = 1
        guideLayer.path = guides.isEmpty ? nil : path
        guideLayer.strokeColor = (isDark ? NSColor(srgbRed: 1, green: 0.31, blue: 0.64, alpha: 1)
            : NSColor(srgbRed: 0.76, green: 0.09, blue: 0.36, alpha: 1)).cgColor
        guideLayer.lineWidth = 1 / zoom
        guideLayer.lineDashPattern = [NSNumber(value: 4 / zoom), NSNumber(value: 3 / zoom)]
        // The dock fades while the dragged items pass under it.
        if let editor {
            let onScreen = convert(move.box.offsetBy(dx: offset.dx + Self.origin, dy: offset.dy + Self.origin), from: document)
            let under = onScreen.intersects(editor.dockFrame)
            if editor.dockFaded != under { editor.dockFaded = under }
        }
    }

    private func fadeGuides() {
        let fade = CABasicAnimation(keyPath: "opacity")
        fade.fromValue = 1
        fade.toValue = 0
        fade.duration = 0.1
        guideLayer.opacity = 0
        guideLayer.add(fade, forKey: "fade")
    }

    private func commitMove(_ move: Move) {
        let offset = liveOffset
        selectionLayer.setAffineTransform(.identity)
        guard abs(offset.dx) >= 0.5 || abs(offset.dy) >= 0.5 else {
            forceReplace()
            return
        }
        var dropped: [String: CGPoint] = [:]
        for id in move.ids {
            guard let item = items[id] else { continue }
            let from = mapShown[id]?.origin ?? item.rect.origin
            dropped[id] = CGPoint(x: (from.x + offset.dx).rounded().clamped(to: -100_000...100_000),
                                  y: (from.y + offset.dy).rounded().clamped(to: -100_000...100_000))
        }
        // A map card that has a parent slides back into its column, in the order it was dropped (Q13).
        if move.ids.contains(where: { mapTree[$0]?.parentId != nil }) {
            commitMapDrop(dropped)
            return
        }
        let changes = dropped.compactMap { id, origin -> BoardItemChange? in
            guard let item = items[id] else { return nil }
            return BoardItemChange(moving: item, to: origin)
        }
        if model?.updateBoardItems(changes) != nil {
            for id in dropped.keys { mapShown[id] = nil }
        }
        forceReplace()
    }

    private func commitPen(_ raw: [CGPoint]) {
        guard let first = raw.first, let model, let editor else { return }
        var points = raw.count == 1 ? [first, CGPoint(x: first.x + 1, y: first.y + 1)] : raw
        if points.count > 4_000 {
            let stride = Double(points.count) / 4_000
            points = (0..<4_000).map { points[min(points.count - 1, Int(Double($0) * stride))] }
        }
        var box = CGRect(x: points.map(\.x).min()!, y: points.map(\.y).min()!, width: 0, height: 0)
        box.size = CGSize(width: points.map(\.x).max()! - box.minX, height: points.map(\.y).max()! - box.minY)
        box = box.integral
        if box.width < 24 { box = box.insetBy(dx: -(24 - box.width) / 2, dy: 0).integral }
        if box.height < 24 { box = box.insetBy(dx: 0, dy: -(24 - box.height) / 2).integral }
        box.size = CGSize(width: max(24, box.width), height: max(24, box.height))
        var relative: [BoardPoint] = []
        for point in points {
            let next = BoardPoint(x: Int64((point.x - box.minX).rounded()).clamped(to: 0...Int64(box.width)),
                                  y: Int64((point.y - box.minY).rounded()).clamped(to: 0...Int64(box.height)))
            if relative.last != next { relative.append(next) }
        }
        if relative.count < 2 { relative.append(BoardPoint(x: min(Int64(box.width), relative[0].x + 1), y: relative[0].y)) }
        let pen = NewBoardItem(refName: nil, kind: .pen, x: Int64(box.minX), y: Int64(box.minY),
                               width: Int64(box.width), height: Int64(box.height), text: "",
                               color: editor.color(for: .pen), shape: editor.penStyle, points: relative, from: nil, to: nil)
        model.addBoardItems([pen])
        syncFromModel()
    }

    private func shapeBox(from start: CGPoint, to end: CGPoint) -> CGRect {
        let width = abs(end.x - start.x).rounded().clamped(to: 24...4_000)
        let height = abs(end.y - start.y).rounded().clamped(to: 24...4_000)
        return CGRect(x: end.x < start.x ? start.x - width : start.x,
                      y: end.y < start.y ? start.y - height : start.y, width: width, height: height)
    }

    /// Adds an item centred where the person clicked (OB-WB-6-FE AC 1), then starts typing in it.
    func add(_ kind: BoardItemKind, at point: CGPoint, drawnBox: CGRect? = nil) {
        guard let model, let editor else { return }
        let size: CGSize = switch kind {
        case .note: CGSize(width: 160, height: 120)
        case .shape: drawnBox?.size ?? CGSize(width: 200, height: 96)
        case .section: CGSize(width: 480, height: 320)
        default: CGSize(width: 200, height: max(30, Double(editor.textSize) * 1.5))
        }
        let x = (drawnBox?.minX ?? (point.x - size.width / 2)).rounded().clamped(to: -100_000...100_000)
        let y = (drawnBox?.minY ?? (point.y - size.height / 2)).rounded().clamped(to: -100_000...100_000)
        let new = NewBoardItem(refName: nil, kind: kind, x: Int64(x), y: Int64(y), width: Int64(size.width),
                               height: Int64(size.height), text: kind == .section ? "Section" : "",
                               color: editor.color(for: kind), shape: kind == .shape ? editor.shape : kind == .text ? editor.textStyle : "",
                               points: [], from: nil, to: nil)
        // A full board keeps the tool chosen and adds nothing (OB-WB-6-FE error 1).
        guard let saved = model.addBoardItems([new])?.first else { return }
        if !editor.tool.staysChosen { editor.tool = .select }
        syncFromModel()
        setSelection([saved.id])
        if drawnBox == nil { beginEditing(saved.id, selectsAll: kind == .section) }
    }

    // MARK: Keys and menu commands

    func keyDown(_ event: NSEvent) -> Bool {
        let flags = event.modifierFlags.intersection([.command, .option, .control, .shift])
        switch event.keyCode {
        case 51, 117:
            removeSelection()
            return true
        case 53:
            // In brainstorm mode, the first Esc stops typing and the second one leaves.
            if model?.isBrainstorming == true {
                model?.endBrainstorm()
            } else if editor?.tool != .select {
                editor?.tool = .select
            } else {
                setSelection([])
            }
            publishSelectionFrame()
            return true
        case 36, 76:
            if selection.count == 1, let id = selection.first, items[id]?.kind != .pen { beginEditing(id) }
            return true
        case 48:
            moveFocus(flags.contains(.shift) ? -1 : 1)
            return true
        case 49 where focusedToggle != nil:
            if let id = focusedToggle { flipCollapse(id) }
            return true
        case 123, 124, 125, 126:
            let step = flags.contains(.shift) ? 10.0 : 1
            let delta: CGVector = switch event.keyCode {
            case 123: CGVector(dx: -step, dy: 0)
            case 124: CGVector(dx: step, dy: 0)
            case 125: CGVector(dx: 0, dy: step)
            default: CGVector(dx: 0, dy: -step)
            }
            nudge(by: delta)
            return true
        default:
            break
        }
        // Brainstorm mode hides the tools, so their keys rest too.
        if flags.isEmpty, model?.isBrainstorming != true, let key = event.charactersIgnoringModifiers?.lowercased().first,
           let tool = BoardTool.allCases.first(where: { $0.key == key }) {
            choose(tool)
            return true
        }
        return false
    }

    func choose(_ tool: BoardTool) {
        endEditing()
        editor?.tool = tool
        window?.makeFirstResponder(document)
    }

    func removeSelection() {
        guard editing == nil, !selection.isEmpty else { return }
        let removesMapCard = selection.contains { mapLooks[$0] != nil }
        model?.requestRemoveBoardItems(order.filter { selection.contains($0) })
        syncFromModel()
        // The rest of the map closes the gap (AC 17). A removal that asks first lays out at the next change.
        if removesMapCard && model?.boardRemoval == nil { relayoutAndSave() }
    }

    func duplicateSelection() {
        endEditing()
        model?.duplicateBoardItems(selection)
        syncFromModel()
        publishSelectionFrame()
    }

    /// Moves the chosen items, with what their sections hold, and saves at once.
    func nudge(by delta: CGVector) {
        guard !selection.isEmpty, editing == nil else { return }
        var moving = Set(selection.filter { items[$0]?.kind != .arrow })
        for id in selection {
            guard let section = items[id], section.kind == .section else { continue }
            for other in items.values where other.kind != .arrow && other.id != id && section.rect.contains(other.center) {
                moving.insert(other.id)
            }
        }
        let changes = moving.compactMap { id -> BoardItemChange? in
            guard let item = items[id] else { return nil }
            return BoardItemChange(moving: item, to: CGPoint(x: (Double(item.x) + delta.dx).clamped(to: -100_000...100_000),
                                                            y: (Double(item.y) + delta.dy).clamped(to: -100_000...100_000)))
        }
        model?.updateBoardItems(changes)
        forceReplace()
        publishSelectionFrame()
    }

    func restackSelection(toFront: Bool) {
        guard selection.count == 1, let id = selection.first else { return }
        model?.restackBoardItem(id, toFront: toFront)
        syncFromModel()
    }

    func contextMenu(for event: NSEvent) -> NSMenu? {
        let point = boardPoint(event)
        if let hit = item(at: point), !selection.contains(hit.id) { setSelection([hit.id]) }
        guard !selection.isEmpty, let model else { return nil }
        let menu = NSMenu()
        if selection.count == 1, let id = selection.first, let item = items[id], item.kind != .pen {
            menu.addItem(BoardMenuAction.item(item.kind == .arrow ? "Edit Label" : "Edit Words") { [weak self] in
                self?.beginEditing(id)
            })
        }
        let kinds = Set(selection.compactMap { items[$0]?.kind })
        let names = kinds.allSatisfy(\.takesFill) ? BoardPalette.fills
            : kinds.allSatisfy({ !$0.takesFill }) ? BoardPalette.inks : []
        if !names.isEmpty {
            let colors = NSMenu()
            for name in names {
                colors.addItem(BoardMenuAction.item(BoardPalette.title(name)) { [weak model, selection] in
                    model?.recolorBoardItems(selection, to: name)
                })
            }
            let colorItem = NSMenuItem(title: "Colour", action: nil, keyEquivalent: "")
            colorItem.submenu = colors
            menu.addItem(colorItem)
        }
        menu.addItem(.separator())
        menu.addItem(BoardMenuAction.item("Bring to Front", enabled: selection.count == 1) { [weak self] in
            self?.restackSelection(toFront: true)
        })
        menu.addItem(BoardMenuAction.item("Send to Back", enabled: selection.count == 1) { [weak self] in
            self?.restackSelection(toFront: false)
        })
        menu.addItem(BoardMenuAction.item("Duplicate") { [weak self] in self?.duplicateSelection() })
        menu.addItem(BoardMenuAction.item("Tidy Up", enabled: model.canTidyUpBoard) { [weak self] in self?.tidyUp() })
        menu.addItem(.separator())
        menu.addItem(BoardMenuAction.item("Remove") { [weak self] in self?.removeSelection() })
        return menu
    }

    // MARK: Tidy Up (OB-WB-11-FE)

    private struct TidyGlide {
        let from: [String: CGRect]
        let to: [String: CGRect]
        let start: CFTimeInterval
    }

    /// Lines the chosen notes, shapes and text up in a grid. The new places save first, all in one
    /// call, and only then do the items glide there over 0.3 seconds. A clash or a failed save moves
    /// nothing. With Reduce Motion on, they jump.
    func tidyUp() {
        guard let model, model.canTidyUpBoard else { return }
        endEditing()
        finishTidyGlide()
        let before = Dictionary(model.tidyUpItems.map { ($0.id, $0.rect) }, uniquingKeysWith: { first, _ in first })
        guard let saved = model.tidyUpBoard() else {
            forceReplace()
            return
        }
        forceReplace()
        var from: [String: CGRect] = [:], to: [String: CGRect] = [:]
        for item in saved {
            guard let old = before[item.id], old != item.rect else { continue }
            from[item.id] = old
            to[item.id] = item.rect
        }
        guard !to.isEmpty, !reduceMotion, window != nil else {
            publishSelectionFrame()
            return
        }
        let next = TidyGlide(from: from, to: to, start: CACurrentMediaTime())
        tidyGlide = next
        model.boardBusy = true
        editor?.selectionFrame = nil
        tidyTick()
        let link = displayLink(target: self, selector: #selector(tidyFrame(_:)))
        link.add(to: .main, forMode: .common)
        tidyLink = link
        // With no screen frames, the items still end up in place.
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.55) { [weak self] in
            guard let self, self.tidyGlide?.start == next.start else { return }
            self.finishTidyGlide()
        }
    }

    @objc private func tidyFrame(_ link: CADisplayLink) {
        tidyTick()
    }

    /// Moves the gliding items one frame on, with their arrows.
    private func tidyTick() {
        guard let glide = tidyGlide else { return }
        let t = ((CACurrentMediaTime() - glide.start) / 0.3).clamped(to: 0...1)
        let eased = 1 - pow(1 - t, 3)
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        var arrows = Set<String>()
        for (id, end) in glide.to {
            guard let start = glide.from[id] else { continue }
            liveRects[id] = CGRect(x: start.minX + (end.minX - start.minX) * eased,
                                   y: start.minY + (end.minY - start.minY) * eased,
                                   width: end.width, height: end.height)
            if let record = records[id] { place(record) }
            arrows.formUnion(arrowsByItem[id] ?? [])
        }
        for id in arrows { if let record = records[id] { place(record) } }
        drawSelection()
        CATransaction.commit()
        if t >= 1 { finishTidyGlide() }
    }

    private func finishTidyGlide() {
        tidyLink?.invalidate()
        tidyLink = nil
        guard let glide = tidyGlide else { return }
        tidyGlide = nil
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        for id in glide.to.keys { liveRects[id] = nil }
        for record in records.values { place(record) }
        drawSelection()
        CATransaction.commit()
        model?.boardBusy = isLiveMagnifying
        publishSelectionFrame()
    }

    // MARK: Brainstorm mode (OB-WB-9-FE)

    /// Starts typing as brainstorm mode opens. A chosen note takes the typing at the end of its words
    /// (Design Brief G15). Otherwise a new note opens in the middle of the view.
    func startBrainstorm() {
        editor?.tool = .select
        if let editing, editing.kind == .note { return }
        endEditing()
        if selection.count == 1, let id = selection.first, items[id]?.kind == .note {
            beginEditing(id)
            return
        }
        guard let model, let editor else { return }
        let middle = visibleBoardRect()
        // A new card starts 120 points wide with room for one line (R-WB-11).
        let size = MindMap.cardSize("")
        let x = (middle.midX - size.width / 2).rounded().clamped(to: -100_000...100_000)
        let y = (middle.midY - size.height / 2).rounded().clamped(to: -100_000...100_000)
        let note = NewBoardItem(refName: nil, kind: .note, x: Int64(x), y: Int64(y), width: Int64(size.width),
                                height: Int64(size.height), text: "", color: editor.color(for: .note), shape: "",
                                points: [], from: nil, to: nil)
        guard let saved = model.addBoardItems([note])?.first else { return }
        editor.fitCards.insert(saved.id)
        syncFromModel()
        brainstormNewID = saved.id
        beginEditing(saved.id)
    }

    /// The dock's colour in brainstorm mode also colours the note being typed in, so the next note copies it.
    func recolorBrainstormNote(_ name: String) {
        guard let edit = editing, edit.kind == .note, let model else { return }
        let changes = model.boardColorChanges([edit.id], to: name)
        guard !changes.isEmpty, let saved = model.updateBoardItems(changes) else { return }
        if let note = saved.first(where: { $0.id == edit.id }) { editing?.startVersion = note.version }
        editor?.typingNoteColor = name
        syncFromModel()
    }

    /// Glides the view when a new note would land within 96 points of an edge or of the dock. With
    /// Reduce Motion on, `glideTo` jumps instead.
    private func keepInView(_ rect: CGRect) {
        let zoom = scrollView.magnification
        let visible = visibleBoardRect()
        let margin = 96 / zoom
        var safe = visible.insetBy(dx: margin, dy: margin)
        if let dock = editor?.dockFrame, dock.height > 0 {
            let dockTop = visible.minY + dock.minY / zoom - margin
            safe.size.height = max(1, min(safe.maxY, dockTop) - safe.minY)
        }
        guard safe.width > 0, safe.height > 0, !safe.contains(rect) else { return }
        var dx = 0.0, dy = 0.0
        if rect.minX < safe.minX || rect.width > safe.width { dx = rect.minX - safe.minX } else if rect.maxX > safe.maxX {
            dx = rect.maxX - safe.maxX
        }
        if rect.minY < safe.minY || rect.height > safe.height { dy = rect.minY - safe.minY } else if rect.maxY > safe.maxY {
            dy = rect.maxY - safe.maxY
        }
        var next = viewport
        next.centerX += dx
        next.centerY += dy
        glideTo(next, duration: 0.25)
    }

    // MARK: Typing in an item

    struct Editing {
        let id: String
        let view: BoardTextView
        let startText: String
        var startVersion: Int64
        let kind: BoardItemKind
    }

    func beginEditing(_ id: String, selectsAll: Bool = false) {
        endEditing()
        guard let item = items[id], item.kind != .pen, let record = records[id] else { return }
        setSelection([id])
        let view = BoardTextView(frame: .zero)
        view.delegate = self
        view.isRichText = false
        view.allowsUndo = true
        view.isAutomaticQuoteSubstitutionEnabled = false
        view.isAutomaticDashSubstitutionEnabled = false
        view.textContainerInset = .zero
        view.textContainer?.lineFragmentPadding = 0
        view.drawsBackground = false
        view.focusRingType = .none
        view.isVerticallyResizable = false
        view.isHorizontallyResizable = false
        view.limit = item.kind.characterLimit
        view.singleLine = !item.kind.hasWords
        let kind = item.kind
        let font: NSFont = switch kind {
        case .section: .systemFont(ofSize: 13, weight: .bold)
        case .arrow: .systemFont(ofSize: 12, weight: .medium)
        case .text: BoardFont.text(item.shape)
        default: .systemFont(ofSize: 14, weight: .medium)
        }
        var color = kind == .note || kind == .shape ? BoardPalette.wordsOnFill : BoardPalette.ink(item.color, dark: isDark)
        if kind == .note, record.look == .branch { color = .white }
        if kind == .note, record.look == .plain { color = palette.words }
        view.font = font
        view.textColor = color
        view.insertionPointColor = color
        view.typingAttributes = [.font: font, .foregroundColor: color]
        if kind == .shape || kind == .arrow || record.fits { view.alignment = .center }
        if kind == .arrow {
            view.drawsBackground = true
            view.backgroundColor = isDark ? NSColor(white: 0.2, alpha: 1) : .white
        }
        view.string = item.text
        editing = Editing(id: id, view: view, startText: item.text, startVersion: item.version, kind: kind)
        document.addSubview(view)
        layoutEditor()
        record.hidesWords = true
        if kind == .section || kind == .arrow { record.caption?.isHidden = true }
        paintNow(record)
        window?.makeFirstResponder(view)
        if selectsAll {
            view.selectAll(nil)
        } else {
            view.setSelectedRange(NSRange(location: (view.string as NSString).length, length: 0))
        }
        editor?.editingLimit = view.limit
        editor?.editingCount = item.text.unicodeScalars.count
        editor?.typingNoteColor = kind == .note ? item.color : nil
        editor?.typingHasParent = mapTree[id]?.parentId != nil
        drawSelection()
        publishSelectionFrame()
    }

    /// Puts the editor over the item's words, in document points.
    private func layoutEditor() {
        guard let editing, let item = items[editing.id] else { return }
        let view = editing.view
        let box = rect(of: editing.id).offsetBy(dx: Self.origin, dy: Self.origin)
        let inset = PictureSpec.noteInset
        var frame: CGRect
        switch editing.kind {
        case .note where records[editing.id]?.fits == true || records[editing.id]?.look == .plain:
            // Centred words in a card that fits them, or above a plain card's underline.
            let room = box.insetBy(dx: MindMap.padding, dy: 0)
            let height = min(box.height, ceil(BoardPainter.measure(view.string, font: MindMap.font as CTFont,
                                                                   width: room.width).height))
            let top = records[editing.id]?.look == .plain
                ? box.maxY - MindMap.lineWidth(contrast: increaseContrast) - MindMap.wordsAboveUnderline - height
                : box.midY - height / 2
            frame = CGRect(x: room.minX, y: max(box.minY, top), width: room.width, height: height)
        case .note:
            frame = box.insetBy(dx: inset, dy: inset)
        case .shape:
            let insetX = item.shape == "diamond" ? box.width * 0.2 : inset
            let room = box.insetBy(dx: insetX, dy: inset)
            let height = min(room.height, max(19, usedHeight(view, width: room.width)))
            frame = CGRect(x: room.minX, y: room.midY - height / 2, width: room.width, height: height)
        case .text:
            let width = max(box.width - 4, 200)
            let height = max(box.height - 4, usedHeight(view, width: width))
            frame = CGRect(x: box.minX + 2, y: box.minY + 2, width: width, height: height)
        case .section:
            frame = CGRect(x: box.minX + 14, y: box.minY + 9, width: max(40, box.width - 28), height: 20)
        case .arrow:
            guard let (start, end) = arrowEnds(item) else { return }
            frame = CGRect(x: (start.x + end.x) / 2 + Self.origin - 100, y: (start.y + end.y) / 2 + Self.origin - 10,
                           width: 200, height: 20)
        case .pen:
            return
        }
        view.frame = frame
        view.textContainer?.containerSize = CGSize(width: frame.width, height: .greatestFiniteMagnitude)
    }

    private func usedHeight(_ view: NSTextView, width: CGFloat) -> CGFloat {
        guard let font = view.font else { return 20 }
        return ceil(BoardPainter.measure(view.string, font: font as CTFont, width: width).height) + 2
    }

    /// Saves the words once typing ends (OB-WB-6-FE flow 4), with the version typing started from, so a
    /// change from somewhere else meanwhile shows as a clash. An empty text item goes (AC 7), and so does
    /// an empty note brainstorm mode just added, with its arrow (OB-WB-9-FE AC 8). Returns false when
    /// the save failed.
    @discardableResult
    func endEditing(expanding: Bool = false) -> Bool {
        guard let edit = editing else { return true }
        editing = nil
        let text = edit.view.string
        closeEditor(edit)
        let isNewBrainstormNote = edit.id == brainstormNewID
        if isNewBrainstormNote { brainstormNewID = nil }
        guard let record = records[edit.id], let model else { return false }
        record.hidesWords = false
        let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
        if (edit.kind == .text || isNewBrainstormNote) && trimmed.isEmpty {
            // An empty new card goes with its curve. The rest of the map closes the gap (AC 12, 17).
            let wasInMap = mapLooks[edit.id] != nil
            mapShown[edit.id] = nil
            model.removeBoardItems([edit.id])
            syncFromModel()
            if wasInMap { relayoutAndSave() }
            return true
        }
        var saved = true
        var change = BoardItemChange(id: edit.id, version: edit.startVersion, x: nil, y: nil, width: nil, height: nil,
                                     text: text == edit.startText ? nil : text, color: nil, shape: nil, points: nil,
                                     collapsed: expanding ? false : nil)
        if edit.kind == .text, let item = items[edit.id] {
            // Text grows with its words (Design Brief G5).
            let measured = BoardPainter.measure(text, font: BoardFont.words(for: .words, kind: .text, style: item.shape), width: 600)
            let width = Int64(ceil(measured.width) + 8).clamped(to: 24...4_000)
            let height = Int64(ceil(measured.height) + 6).clamped(to: 24...4_000)
            if width != item.width || height != item.height {
                change.width = width
                change.height = height
            }
        }
        // A card that fits its words saves its new size, and every map card that moved for it saves
        // its place, all in the one call (AC 6, 19).
        var moves: [BoardItemChange] = []
        if record.fits, let item = items[edit.id] {
            let size = MindMap.cardSize(text)
            if Int64(size.width) != item.width || Int64(size.height) != item.height {
                change.width = Int64(size.width)
                change.height = Int64(size.height)
            }
            mapShown[edit.id] = mapShown[edit.id].map { CGRect(origin: $0.origin, size: size) }
        }
        if !mapShown.isEmpty {
            let targets = mapTargets()
            if let own = targets[edit.id], let item = items[edit.id], own.origin != item.rect.origin {
                change.x = Int64(own.minX.rounded())
                change.y = Int64(own.minY.rounded())
            }
            moves = placeChanges(targets, except: [edit.id])
        }
        if change.text != nil || change.width != nil || change.x != nil || change.collapsed != nil || !moves.isEmpty {
            saved = model.updateBoardItems([change] + moves) != nil
            if !saved { dropPendingPlaces() }
        }
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        if let current = items[edit.id] { record.item = current }
        style(record)
        CATransaction.commit()
        paintNow(record)
        syncFromModel()
        drawSelection()
        publishSelectionFrame()
        return saved
    }

    private func closeEditorWithoutSaving() {
        guard let edit = editing else { return }
        editing = nil
        if edit.id == brainstormNewID { brainstormNewID = nil }
        mapShown[edit.id] = nil
        closeEditor(edit)
    }

    /// Return and Tab make notes only while typing in a note in brainstorm mode (Design Brief G18).
    private func takesBrainstormKeys(_ view: NSTextView) -> Bool {
        model?.isBrainstorming == true && editing?.kind == .note && editing?.view === view
    }

    private func closeEditor(_ edit: Editing) {
        let hadFocus = window?.firstResponder === edit.view
        edit.view.delegate = nil
        edit.view.removeFromSuperview()
        editor?.editingCount = nil
        editor?.typingNoteColor = nil
        editor?.typingHasParent = false
        if hadFocus { window?.makeFirstResponder(document) }
    }

    func textDidChange(_ notification: Notification) {
        guard let editing else { return }
        editor?.editingCount = editing.view.string.unicodeScalars.count
        if editing.kind == .shape || editing.kind == .text { layoutEditor() }
        if editing.kind == .note, records[editing.id]?.fits == true { cardWordsChanged(editing.id, editing.view.string) }
    }

    func textDidEndEditing(_ notification: Notification) {
        guard let editing, notification.object as? NSTextView === editing.view else { return }
        endEditing()
    }

    func textView(_ textView: NSTextView, doCommandBy selector: Selector) -> Bool {
        guard let view = textView as? BoardTextView else { return false }
        switch selector {
        case #selector(NSResponder.cancelOperation(_:)):
            endEditing()
            return true
        case #selector(NSResponder.insertNewline(_:)) where takesBrainstormKeys(view):
            // Shift-Return breaks the line. Return alone adds a sister card, or a child on a card with
            // no parent (OB-WB-12-FE AC 8, 10).
            if view.lastKeyFlags.contains(.shift) {
                view.insertText("\n", replacementRange: view.selectedRange())
            } else {
                brainstormNext(child: false)
            }
            return true
        case #selector(NSResponder.insertNewline(_:)) where view.singleLine:
            endEditing()
            return true
        case #selector(NSResponder.insertTab(_:)) where takesBrainstormKeys(view):
            brainstormNext(child: true)
            return true
        case #selector(NSResponder.insertTab(_:)):
            endEditing()
            selectNext(1)
            return true
        case #selector(NSResponder.insertBacktab(_:)):
            endEditing()
            selectNext(-1)
            return true
        default:
            return false
        }
    }

    /// Typing stops at the limit (4,000 characters, or 80 for titles and labels). A paste keeps what
    /// fits. Titles and labels take no line breaks.
    func textView(_ textView: NSTextView, shouldChangeTextIn range: NSRange, replacementString text: String?) -> Bool {
        guard let view = textView as? BoardTextView, var text else { return true }
        var changed = false
        if view.singleLine {
            let cleaned = text.replacingOccurrences(of: "\r", with: " ").replacingOccurrences(of: "\n", with: " ")
            changed = cleaned != text
            text = cleaned
        }
        let room = max(0, view.limit - (view.string as NSString).unicodeScalarsCount(excluding: range))
        if text.unicodeScalars.count > room {
            var fitted = String.UnicodeScalarView()
            fitted.append(contentsOf: text.unicodeScalars.prefix(room))
            text = String(fitted)
            changed = true
        }
        guard changed else { return true }
        if text.isEmpty && range.length == 0 {
            NSSound.beep()
            return false
        }
        if textView.shouldChangeText(in: range, replacementString: text) {
            textView.textStorage?.replaceCharacters(in: range, with: text)
            textView.setSelectedRange(NSRange(location: range.location + (text as NSString).length, length: 0))
            textView.didChangeText()
        }
        return false
    }
}

// MARK: - Mind map (OB-WB-12-FE)

/// A glide of map cards to new places: 0.2 seconds, ease in and out (Design Brief, revision 4).
fileprivate struct MapGlide {
    let from: [String: CGRect]
    let to: [String: CGRect]
    let start: CFTimeInterval
}

/// What the pointer is over: a plain card's highlight box or a toggle.
fileprivate enum MapHover: Equatable {
    case card(String)
    case toggle(String)
}

extension BoardCanvas {
    // MARK: The tree and the looks

    /// The curves on the board, as the engine reads them.
    fileprivate func mapLinks() -> [MapLink] {
        items.values.compactMap { item in
            guard item.kind == .arrow, item.shape == "curve", let from = item.fromId, let to = item.toId else { return nil }
            return MapLink(id: item.id, fromId: from, toId: to, shape: item.shape, z: item.z)
        }
    }

    /// Runs the engine's map layout on every map card where it shows now. `origins` and `collapsed`
    /// stand in for a card's place or flag, and `extra` adds a card that is not saved yet. Quiet runs
    /// show no message. Returns nil when the layout fails, and nothing moves (error 3).
    fileprivate func layoutMap(extra: (card: MapCard, link: MapLink)? = nil, origins: [String: CGPoint] = [:],
                               collapsed: [String: Bool] = [:], quiet: Bool = false) -> [MapPlace]? {
        var links = mapLinks()
        var ids = Set(links.flatMap { [$0.fromId, $0.toId] })
        if let extra {
            links.append(extra.link)
            ids.insert(extra.link.fromId)
        }
        var cards: [MapCard] = ids.sorted().compactMap { id in
            guard let item = items[id], item.kind != .arrow else { return nil }
            var box = mapShown[id] ?? item.rect
            if let origin = origins[id] { box.origin = origin }
            return MapCard(id: id, x: Int64(box.minX.rounded()), y: Int64(box.minY.rounded()),
                           width: Int64(box.width.rounded()), height: Int64(box.height.rounded()),
                           collapsed: collapsed[id] ?? item.collapsed)
        }
        if let extra { cards.append(extra.card) }
        guard !cards.isEmpty else { return [] }
        if quiet { return try? boardMapLayout(cards: cards, links: links) }
        return model?.attemptBoard { try boardMapLayout(cards: cards, links: links) }
    }

    /// The boxes the layout gives each card, at the size each card shows now.
    fileprivate func targets(_ places: [MapPlace]) -> [String: CGRect] {
        var boxes: [String: CGRect] = [:]
        for place in places where items[place.id] != nil {
            let size = (mapShown[place.id] ?? items[place.id]!.rect).size
            boxes[place.id] = CGRect(x: Double(place.x), y: Double(place.y), width: size.width, height: size.height)
        }
        return boxes
    }

    /// Where every map card should sit now, from what shows on screen. Empty when there is no map.
    func mapTargets() -> [String: CGRect] {
        guard !mapLooks.isEmpty, let places = layoutMap(quiet: true) else { return [:] }
        return targets(places)
    }

    /// A change for each card whose target differs from its saved place.
    fileprivate func placeChanges(_ targets: [String: CGRect], except skipped: Set<String>) -> [BoardItemChange] {
        targets.keys.sorted().compactMap { id in
            guard !skipped.contains(id), let item = items[id], let target = targets[id],
                  Int64(target.minX.rounded()) != item.x || Int64(target.minY.rounded()) != item.y else { return nil }
            return BoardItemChange(moving: item, to: target.origin)
        }
    }

    /// Keeps each card where it shows now, so a save does not make it jump before its glide.
    fileprivate func pin(_ ids: some Sequence<String>) {
        for id in ids where items[id] != nil { mapShown[id] = rect(of: id) }
    }

    /// A save failed or clashed: the board reloads, so the saved places show (AC 19).
    fileprivate func dropPendingPlaces() {
        mapLink?.invalidate()
        mapLink = nil
        mapGlide = nil
        mapShown = [:]
    }

    /// Reads the tree and the looks again after the board changed. Runs on every `apply`, so looks
    /// follow a removal or an agent's curve at once, but nothing is laid out (edge case 8, 15).
    fileprivate func refreshMap(added: Set<String>) {
        let links = mapLinks()
        if links.isEmpty {
            mapTree = [:]
            mapLooks = [:]
        } else {
            mapLooks = Dictionary(boardMapLooks(links: links).filter { items[$0.id] != nil }.map { ($0.id, $0.look) },
                                  uniquingKeysWith: { first, _ in first })
            let places = layoutMap(quiet: true) ?? []
            mapTree = Dictionary(places.map { ($0.id, $0) }, uniquingKeysWith: { first, _ in first })
        }
        for (id, shown) in mapShown {
            guard let item = items[id] else {
                mapShown[id] = nil
                continue
            }
            if mapGlide?.to[id] == nil, shown == item.rect { mapShown[id] = nil }
        }
        let fitCards = editor?.fitCards ?? []
        for record in records.values {
            let item = record.item
            let look: CardLook? = item.kind == .note ? mapLooks[item.id] : nil
            let fits = item.kind == .note && (look != nil || fitCards.contains(item.id))
            if look != record.look || fits != record.fits {
                let fades = look != record.look && !added.contains(item.id) && window != nil
                record.look = look
                record.fits = fits
                record.painted = nil
                record.pending = nil
                style(record)
                // A new look cross-fades over 0.15 seconds, with Reduce Motion too (AC 36).
                if fades {
                    let fade = CATransition()
                    fade.type = .fade
                    fade.duration = MindMap.lookFade
                    record.layer.add(fade, forKey: "look")
                }
            }
            if item.kind == .arrow, item.shape == "curve" { style(record) }
            if item.kind != .arrow {
                if added.contains(item.id) {
                    record.isFolded = isFolded(item)
                    record.layer.opacity = record.isFolded ? 0 : 1
                } else {
                    foldLayer(record, folded: isFolded(item))
                }
            }
        }
    }

    /// An item hidden under a collapsed card, or a line into or out of one.
    func isFolded(_ item: BoardItem) -> Bool {
        guard !mapTree.isEmpty else { return false }
        if item.kind == .arrow {
            return [item.fromId, item.toId].contains { id in id.flatMap { mapTree[$0]?.hidden } ?? false }
        }
        return mapTree[item.id]?.hidden ?? false
    }

    /// Shrinks a card or line into its branch's toggle as it fades, and grows it back out as the branch
    /// opens, over 0.2 seconds (AC 23, Design Brief collapse motion). With Reduce Motion on it only
    /// fades, over 0.15 seconds. The layer keeps no transform afterwards, so hit tests stay plain.
    fileprivate func foldLayer(_ record: BoardItemRecord, folded: Bool) {
        guard record.isFolded != folded else { return }
        record.isFolded = folded
        let target: Float = folded ? 0 : 1
        if window != nil {
            let fade = CABasicAnimation(keyPath: "opacity")
            fade.fromValue = record.layer.presentation()?.opacity ?? (folded ? 1 : 0)
            fade.toValue = target
            let group = CAAnimationGroup()
            group.animations = [fade]
            group.duration = reduceMotion ? MindMap.lookFade : MindMap.glide
            group.timingFunction = CAMediaTimingFunction(name: .easeInEaseOut)
            if !reduceMotion, let anchor = foldAnchor(of: record.item) {
                let point = record.layer.superlayer?.convert(anchor, from: toggleLayer) ?? anchor
                let shrunk = NSValue(caTransform3D: shrink(record.layer, into: point))
                let identity = NSValue(caTransform3D: CATransform3DIdentity)
                let size = CABasicAnimation(keyPath: "transform")
                size.fromValue = folded ? identity : shrunk
                size.toValue = folded ? shrunk : identity
                group.animations?.append(size)
            }
            record.layer.add(group, forKey: "fold")
        }
        record.layer.opacity = target
    }

    /// The transform that draws `layer` at 5% of its size, centred on `point` in its superlayer. A
    /// transform works round the layer's position, so it scales there, then moves all the way to `point`.
    func shrink(_ layer: CALayer, into point: CGPoint) -> CATransform3D {
        let scale = 0.05
        let move = CATransform3DMakeTranslation(point.x - layer.position.x, point.y - layer.position.y, 0)
        return CATransform3DConcat(CATransform3DMakeScale(scale, scale, 1), move)
    }

    /// The toggle a folding card or line shrinks into: the toggle of the nearest card above it that
    /// still shows. That is the card being collapsed, or the card just opened.
    fileprivate func foldAnchor(of item: BoardItem) -> CGPoint? {
        var next = item.kind == .arrow ? item.fromId : mapTree[item.id]?.parentId
        var seen = Set<String>()
        while let id = next, seen.insert(id).inserted, let place = mapTree[id] {
            if !place.hidden { return toggleCentre(id) }
            next = place.parentId
        }
        return nil
    }

    /// Every card under `id`, hidden ones too.
    func descendants(of id: String) -> Set<String> {
        var found = Set<String>()
        var waiting = mapTree[id]?.children ?? []
        while let next = waiting.popLast() {
            guard found.insert(next).inserted else { continue }
            waiting += mapTree[next]?.children ?? []
        }
        return found
    }

    // MARK: Drawing cards, curves and toggles

    /// The look-only parts of a map card: a pill's strong fill, or a plain card's underline (R-WB-16).
    fileprivate func styleCard(_ record: BoardItemRecord) {
        let item = record.item
        switch record.look {
        case .branch:
            record.layer.backgroundColor = MindMap.fill(item.color).cgColor
            record.layer.cornerRadius = min(rect(of: item.id).height / 2, 20)
        case .plain:
            // A plain card has no fill and no shadow. Zoomed out past words, a faint block keeps it findable.
            record.layer.backgroundColor = showsDetail ? nil
                : palette.line(item.color).withAlphaComponent(0.3).cgColor
            record.layer.borderWidth = 0
            record.layer.shadowOpacity = 0
            record.layer.cornerRadius = showsDetail ? 0 : 6
        default:
            break
        }
        if record.look == .plain {
            let line = record.underline ?? {
                let line = CAShapeLayer.quietShape()
                line.fillColor = nil
                line.lineCap = .butt
                record.layer.addSublayer(line)
                record.underline = line
                return line
            }()
            line.isHidden = false
            line.strokeColor = palette.line(item.color).cgColor
            line.lineWidth = MindMap.lineWidth(contrast: increaseContrast)
        } else {
            record.underline?.isHidden = true
        }
    }

    /// A pill's round ends, and a plain card's underline. A card with children has an underline 8
    /// points longer, so it meets the toggle's ring.
    fileprivate func placeUnderline(_ record: BoardItemRecord, in frame: CGRect) {
        if record.look == .branch {
            let radius = min(frame.height / 2, 20)
            record.layer.cornerRadius = radius
            record.layer.shadowPath = CGPath(roundedRect: CGRect(origin: .zero, size: frame.size), cornerWidth: radius,
                                             cornerHeight: radius, transform: nil)
        }
        guard record.look == .plain, let line = record.underline else { return }
        let thickness = MindMap.lineWidth(contrast: increaseContrast)
        let reach = mapTree[record.item.id]?.children.isEmpty == false ? MindMap.toggleOffset - MindMap.toggleRadius : 0
        line.frame = CGRect(origin: .zero, size: frame.size)
        let path = CGMutablePath()
        path.move(to: CGPoint(x: 0, y: frame.height - thickness / 2))
        path.addLine(to: CGPoint(x: frame.width + reach, y: frame.height - thickness / 2))
        line.path = path
    }

    /// A curve takes the line tone of the card it ends on (AC 28). Other lines keep their ink.
    fileprivate func lineColor(of item: BoardItem) -> NSColor {
        if item.shape == "curve", let to = item.toId, let child = items[to], child.kind == .note {
            return palette.line(child.color)
        }
        return BoardPalette.ink(item.color, dark: isDark)
    }

    /// The toggle's height on a card: its middle, or its underline on a plain card.
    fileprivate func toggleY(_ id: String, _ box: CGRect) -> Double {
        records[id]?.look == .plain ? box.maxY - MindMap.lineWidth(contrast: increaseContrast) / 2 : box.midY
    }

    /// A curve starts at the right side of its parent's toggle and ends on the middle of the child's
    /// left edge, or the left end of a plain child's underline (AC 33).
    fileprivate func curveEnds(from: String, _ a: CGRect, to: String, _ b: CGRect) -> (CGPoint, CGPoint) {
        let start = CGPoint(x: a.maxX + MindMap.toggleOffset + MindMap.toggleRadius, y: toggleY(from, a))
        let end = CGPoint(x: b.minX, y: toggleY(to, b))
        return (start, end)
    }

    /// A straight arrow with a head, or a curve: an S-shaped line with no head (R-WB-10). Both ends
    /// leave flat, `d` across, where `d` is half the gap but at least 24.
    func linePath(_ item: BoardItem, from start: CGPoint, to end: CGPoint) -> CGPath {
        guard item.shape == "curve" else {
            return Self.arrowPath(from: start, to: end, curved: item.shape == "curved-arrow")
        }
        let d = max(24, abs(end.x - start.x) / 2)
        let path = CGMutablePath()
        path.move(to: start)
        path.addCurve(to: end, control1: CGPoint(x: start.x + d, y: start.y), control2: CGPoint(x: end.x - d, y: end.y))
        return path
    }

    /// A plain card's highlight box: its width, from 10 points below its top to its bottom (G35).
    fileprivate func highlightBox(_ card: CGRect) -> CGRect {
        CGRect(x: card.minX, y: card.minY + 10, width: card.width, height: max(1, card.height - 10))
    }

    /// Where a card's toggle sits, if it has one: just right of the card, on a card with children.
    func toggleCentre(_ id: String) -> CGPoint? {
        guard let place = mapTree[id], !place.children.isEmpty, !place.hidden, let item = items[id], item.kind == .note
        else { return nil }
        let box = rect(of: id)
        return CGPoint(x: box.maxX + MindMap.toggleOffset, y: toggleY(id, box))
    }

    /// The toggle under a board point. Each has a 28-point target, inside the 48-point gap.
    func toggle(at point: CGPoint) -> String? {
        guard !mapTree.isEmpty else { return nil }
        let half = max(MindMap.toggleTarget, 12 / scrollView.magnification) / 2
        return mapTree.keys.sorted().first { id in
            guard let centre = toggleCentre(id) else { return false }
            return abs(point.x - centre.x) <= half && abs(point.y - centre.y) <= half
        }
    }

    /// The ring colour: the branch's line tone, or grey on a centre card.
    fileprivate func ringColor(_ id: String) -> NSColor {
        guard let item = items[id], mapTree[id]?.parentId != nil else { return palette.centre }
        return palette.line(item.color)
    }

    /// Draws a toggle on every card with children (R-WB-15). Open, it is a hollow ring. Collapsed, it
    /// is a pill with the count of hidden cards.
    fileprivate func drawToggles() {
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        defer { CATransaction.commit() }
        var shown = Set<String>()
        for (id, place) in mapTree {
            guard let centre = toggleCentre(id), let item = items[id] else { continue }
            shown.insert(id)
            let layer = toggles[id] ?? {
                let layer = CAShapeLayer.quietShape()
                let count = CALayer.quiet()
                layer.addSublayer(count)
                toggleLayer.addSublayer(layer)
                toggles[id] = layer
                return layer
            }()
            guard let shape = layer as? CAShapeLayer, let count = shape.sublayers?.first else { continue }
            let ring = ringColor(id)
            let hover = hovered == .toggle(id)
            let pressed = pressedToggle == id
            if item.collapsed {
                let label = place.descendants > 99 ? "99+" : "\(place.descendants)"
                let font = NSFont.systemFont(ofSize: 12, weight: .semibold)
                let width = max(20, ceil(BoardPainter.measure(label, font: font as CTFont, width: 200).width) + 12)
                shape.frame = CGRect(x: centre.x - width / 2, y: centre.y - 10, width: width, height: 20)
                shape.path = CGPath(roundedRect: shape.bounds, cornerWidth: 10, cornerHeight: 10, transform: nil)
                let darker = pressed ? 0.2 : hover ? 0.1 : 0
                shape.fillColor = (ring.blended(withFraction: darker, of: .black) ?? ring).cgColor
                shape.strokeColor = nil
                let words = isDark ? BoardPalette.wordsOnFill : NSColor.white
                let scale = backing * max(1, paintStep)
                count.isHidden = false
                count.frame = shape.bounds
                count.contentsScale = scale
                count.contents = BoardPainter.paintLabel(label, size: shape.bounds.size, font: font as CTFont,
                                                         color: RGBA(words), scale: scale)
            } else {
                let outer = MindMap.toggleRadius
                shape.frame = CGRect(x: centre.x - outer, y: centre.y - outer, width: outer * 2, height: outer * 2)
                shape.path = CGPath(ellipseIn: shape.bounds.insetBy(dx: 1, dy: 1), transform: nil)
                shape.lineWidth = 2
                shape.strokeColor = ring.cgColor
                shape.fillColor = pressed ? ring.withAlphaComponent(0.35).cgColor
                    : hover ? ring.withAlphaComponent(0.2).cgColor : nil
                count.isHidden = true
                count.contents = nil
            }
        }
        drawFocusRing(shown: shown)
        for (id, layer) in toggles where !shown.contains(id) {
            layer.removeFromSuperlayer()
            toggles[id] = nil
        }
    }

    /// The pointer moved over the board: a plain card's box fills, and a toggle fills and shows its tip.
    func hoverMoved(_ event: NSEvent?) {
        guard !mapTree.isEmpty || hovered != nil else { return }
        var next: MapHover?
        if let event, editor?.tool == .select, case .none = gesture {
            let point = boardPoint(event)
            if let id = toggle(at: point) {
                next = .toggle(id)
            } else if let hit = item(at: point), records[hit.id]?.look == .plain {
                next = .card(hit.id)
            }
        }
        guard next != hovered else { return }
        hovered = next
        drawHover()
        drawToggles()
        if case .toggle(let id) = next {
            NSCursor.pointingHand.set()
            document.toolTip = items[id]?.collapsed == true ? "Expand branch (⌘/)" : "Collapse branch (⌘/)"
        } else {
            NSCursor.arrow.set()
            document.toolTip = nil
        }
    }

    fileprivate func drawHover() {
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        defer { CATransaction.commit() }
        guard case .card(let id) = hovered, let item = items[id], !isFolded(item), records[id]?.look == .plain else {
            hoverLayer.path = nil
            return
        }
        hoverLayer.fillColor = MindMap.hover(dark: isDark).cgColor
        hoverLayer.path = CGPath(roundedRect: highlightBox(rect(of: id)), cornerWidth: 8, cornerHeight: 8, transform: nil)
    }

    // MARK: Gliding

    /// Glides map cards to `targets` over 0.2 seconds, from wherever each shows now, so a new change
    /// mid-glide never jumps back (Design Brief, auto layout). With Reduce Motion on, they jump.
    func glideMap(to targets: [String: CGRect]) {
        var from: [String: CGRect] = [:], to: [String: CGRect] = [:]
        for (id, target) in targets where items[id] != nil {
            let now = rect(of: id)
            if now != target {
                from[id] = now
                to[id] = target
            } else {
                settle(id, at: target)
            }
        }
        // Cards the old glide moved but the new one does not take their end place at once.
        if let old = mapGlide {
            for (id, end) in old.to where to[id] == nil { settle(id, at: end) }
        }
        mapGlide = nil
        guard !to.isEmpty else {
            mapLink?.invalidate()
            mapLink = nil
            placeMap(Set(targets.keys))
            return
        }
        if reduceMotion || window == nil {
            for (id, end) in to { settle(id, at: end) }
            mapLink?.invalidate()
            mapLink = nil
            placeMap(Set(to.keys))
            return
        }
        let glide = MapGlide(from: from, to: to, start: CACurrentMediaTime())
        mapGlide = glide
        if mapLink == nil {
            let link = displayLink(target: self, selector: #selector(mapFrame(_:)))
            link.add(to: .main, forMode: .common)
            mapLink = link
        }
        // With no screen frames, the cards still end up in place.
        DispatchQueue.main.asyncAfter(deadline: .now() + MindMap.glide + 0.25) { [weak self] in
            guard let self, self.mapGlide?.start == glide.start else { return }
            self.finishMapGlide()
        }
        mapTick()
    }

    /// A card at its end place: shown there only while that differs from its saved box.
    fileprivate func settle(_ id: String, at end: CGRect) {
        mapShown[id] = items[id]?.rect == end ? nil : end
    }

    @objc fileprivate func mapFrame(_ link: CADisplayLink) {
        mapTick()
    }

    fileprivate func mapTick() {
        guard let glide = mapGlide else { return }
        let t = ((CACurrentMediaTime() - glide.start) / MindMap.glide).clamped(to: 0...1)
        let eased = t < 0.5 ? 2 * t * t : 1 - pow(-2 * t + 2, 2) / 2
        for (id, end) in glide.to {
            guard let start = glide.from[id] else { continue }
            mapShown[id] = CGRect(x: start.minX + (end.minX - start.minX) * eased,
                                  y: start.minY + (end.minY - start.minY) * eased,
                                  width: start.width + (end.width - start.width) * eased,
                                  height: start.height + (end.height - start.height) * eased)
        }
        placeMap(Set(glide.to.keys))
        if t >= 1 { finishMapGlide() }
    }

    /// Ends a glide at once, every card in its end place.
    func finishMapGlide() {
        mapLink?.invalidate()
        mapLink = nil
        guard let glide = mapGlide else { return }
        mapGlide = nil
        for (id, end) in glide.to { settle(id, at: end) }
        placeMap(Set(glide.to.keys))
    }

    /// Moves the layers of `ids` to where they show now, with their lines, toggles and rings.
    fileprivate func placeMap(_ ids: Set<String>) {
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        var arrows = Set<String>()
        for id in ids {
            if let record = records[id] { place(record) }
            arrows.formUnion(arrowsByItem[id] ?? [])
        }
        for id in arrows { if let record = records[id] { place(record) } }
        drawToggles()
        drawHover()
        drawSelection()
        CATransaction.commit()
        if let editing, ids.contains(editing.id) { layoutEditor() }
    }

    /// Lays the map out again and saves every moved place in one call, then glides there.
    func relayoutAndSave() {
        guard !mapLooks.isEmpty, let model, let places = layoutMap() else { return }
        let goal = targets(places)
        let changes = placeChanges(goal, except: [])
        if !changes.isEmpty {
            pin(goal.keys)
            guard model.updateBoardItems(changes) != nil else {
                dropPendingPlaces()
                forceReplace()
                return
            }
            syncFromModel()
        }
        glideMap(to: goal)
    }

    // MARK: Person's changes

    /// The words in a card that fits them changed: it resizes at once, and the rest of its map glides
    /// to keep the gaps. Nothing saves until typing ends (AC 6, 17).
    fileprivate func cardWordsChanged(_ id: String, _ text: String) {
        let size = MindMap.cardSize(text)
        let now = rect(of: id)
        guard size != now.size else { return }
        mapShown[id] = CGRect(origin: now.origin, size: size)
        if mapLooks[id] != nil, let places = layoutMap(quiet: true) {
            glideMap(to: targets(places))
        } else {
            placeMap([id])
        }
        layoutEditor()
    }

    /// Collapses or opens a card's branch: a layout with the flipped flag, then one save with the flag
    /// and every moved place (AC 23, 24, 19). Hidden cards leave the choice (edge case 13).
    func flipCollapse(_ id: String) {
        guard let model, mapTree[id]?.children.isEmpty == false else { return }
        if editing != nil, !endEditing() { return }
        guard let item = items[id], item.kind == .note, mapTree[id]?.children.isEmpty == false else { return }
        let flipped = !item.collapsed
        guard let places = layoutMap(collapsed: [id: flipped]) else { return }
        let goal = targets(places)
        var changes = placeChanges(goal, except: [])
        if let index = changes.firstIndex(where: { $0.id == id }) {
            changes[index].collapsed = flipped
        } else {
            changes.append(BoardItemChange(id: item.id, version: item.version, x: nil, y: nil, width: nil, height: nil,
                                           text: nil, color: nil, shape: nil, points: nil, collapsed: flipped))
        }
        pin(goal.keys)
        guard model.updateBoardItems(changes) != nil else {
            dropPendingPlaces()
            forceReplace()
            return
        }
        syncFromModel()
        glideMap(to: goal)
        let kept = selection.filter { items[$0].map { !isFolded($0) } ?? false }
        if kept != selection { setSelection(kept) }
        drawToggles()
        publishSelectionFrame()
    }

    /// ⌘/ and the Collapse Branch menu item: the card being typed in, or the one chosen card (AC 26).
    /// Tab walks the board's items. On a map card with children it stops on the card's toggle next,
    /// as on any button, and Shift-Tab walks back the same way (Design Brief, toggle focus).
    func moveFocus(_ direction: Int) {
        let chosen = selection.count == 1 ? selection.first : nil
        if direction > 0, focusedToggle == nil, let id = chosen, toggleCentre(id) != nil {
            focusToggle(id)
            return
        }
        if direction < 0, focusedToggle != nil {
            focusToggle(nil)
            return
        }
        focusToggle(nil)
        selectNext(direction)
        if direction < 0, selection.count == 1, let id = selection.first, toggleCentre(id) != nil { focusToggle(id) }
    }

    func focusToggle(_ id: String?) {
        guard id != focusedToggle else { return }
        focusedToggle = id
        drawToggles()
        if let id, let centre = toggleCentre(id) {
            reveal(CGRect(x: centre.x - 20, y: centre.y - 20, width: 40, height: 40))
            if let element = mapAccessibilityElements().compactMap({ $0 as? BoardMapElement }).first(where: { $0.isToggle && $0.cardID == id }) {
                NSAccessibility.post(element: element, notification: .focusedUIElementChanged)
            }
        }
    }

    /// The focused toggle's ring: 2 points wide, 2 points out, in the board's focus blue.
    fileprivate func drawFocusRing(shown: Set<String>) {
        if focusRing.superlayer == nil {
            focusRing.fillColor = nil
            toggleLayer.addSublayer(focusRing)
        }
        guard let id = focusedToggle, shown.contains(id), let shape = toggles[id] else {
            if let id = focusedToggle, !shown.contains(id) { focusedToggle = nil }
            focusRing.path = nil
            return
        }
        let width = 2.0, gap = 2.0
        let frame = shape.frame.insetBy(dx: -(gap + width / 2), dy: -(gap + width / 2))
        let radius = frame.height / 2
        focusRing.path = CGPath(roundedRect: frame, cornerWidth: radius, cornerHeight: radius, transform: nil)
        focusRing.lineWidth = width
        focusRing.strokeColor = palette.focus.cgColor
    }

    func toggleBranch() {
        guard let id = editing?.id ?? (selection.count == 1 ? selection.first : nil) else { return }
        flipCollapse(id)
    }

    /// Tells the menu whether the current card's branch is open or collapsed, and the dock whether
    /// Return adds a sister card.
    fileprivate func publishBranchState() {
        guard let editor else { return }
        let id = editing?.id ?? (selection.count == 1 ? selection.first : nil)
        let state: Bool? = id.flatMap { id in
            guard let place = mapTree[id], !place.children.isEmpty, !place.hidden else { return nil }
            return items[id]?.collapsed
        }
        if editor.branchCollapsed != state { editor.branchCollapsed = state }
        let hasParent = editing.map { mapTree[$0.id]?.parentId != nil } ?? false
        if editor.typingHasParent != hasParent { editor.typingHasParent = hasParent }
    }

    /// A dropped map card slides back into its column, in the order where it was dropped. A dropped
    /// centre card brought its whole map, so the map lays out round it (Q13). Places save in one call.
    fileprivate func commitMapDrop(_ dropped: [String: CGPoint]) {
        guard let model else { return }
        for (id, origin) in dropped where mapLooks[id] != nil {
            guard let item = items[id] else { continue }
            mapShown[id] = CGRect(origin: origin, size: (mapShown[id] ?? item.rect).size)
        }
        liveMoving = []
        liveOffset = .zero
        guard let places = layoutMap() else {
            dropPendingPlaces()
            forceReplace()
            return
        }
        let goal = targets(places)
        var changes = placeChanges(goal, except: [])
        for (id, origin) in dropped where goal[id] == nil {
            guard let item = items[id], Int64(origin.x) != item.x || Int64(origin.y) != item.y else { continue }
            changes.append(BoardItemChange(moving: item, to: origin))
        }
        if !changes.isEmpty {
            guard model.updateBoardItems(changes) != nil else {
                dropPendingPlaces()
                forceReplace()
                return
            }
        }
        forceReplace()
        glideMap(to: goal)
    }

    /// Return and Tab while typing in brainstorm mode (OB-WB-12-FE). Tab adds a child of this card.
    /// Return adds a sister card under the same parent, or a child when this card has none (AC 10).
    /// The words, size and moved places save first. Then the new card and its curve save in one add
    /// call, so both save or neither does (AC 9). If anything fails, typing goes on where it was.
    fileprivate func brainstormNext(child: Bool) {
        guard let edit = editing, let model, let editor else { return }
        // An empty new card starts no other card. It goes when typing ends.
        if edit.id == brainstormNewID, edit.view.string.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty { return }
        let parentID = (child ? nil : mapTree[edit.id]?.parentId) ?? edit.id
        // The card and its curve need two places on the board (edge case 2). Typing stays in the card.
        guard items.count + 2 <= 800 else {
            model.showBoardMessage(AppModel.boardFullMessage)
            return
        }
        // Tab on a collapsed card opens its branch first, in the same save (edge case 12).
        let expands = parentID == edit.id && (items[edit.id]?.collapsed ?? false)
        guard endEditing(expanding: expands), let parent = items[parentID] else {
            if items[edit.id] != nil { beginEditing(edit.id) }
            return
        }
        let size = MindMap.cardSize("")
        let siblings = mapTree[parentID]?.children ?? []
        let lowest = siblings.compactMap { items[$0] != nil ? rect(of: $0).minY : nil }.max() ?? rect(of: parentID).minY
        let topZ = items.values.map(\.z).max() ?? 0
        let newCard = MapCard(id: "new", x: parent.x, y: Int64(lowest.rounded()) + 1, width: Int64(size.width),
                              height: Int64(size.height), collapsed: false)
        let newLink = MapLink(id: "new-curve", fromId: parentID, toId: "new", shape: "curve", z: topZ + 1)
        guard let places = layoutMap(extra: (newCard, newLink)), let spot = places.first(where: { $0.id == "new" }) else {
            beginEditing(edit.id)
            return
        }
        // A child of a centre card takes the next branch colour. Deeper cards take their parent's (R-WB-12).
        let color = mapTree[parentID]?.parentId == nil
            ? boardBranchColor(centre: parent.color, used: siblings.compactMap { items[$0]?.color })
            : parent.color
        let adds = [
            NewBoardItem(refName: "new", kind: .note, x: spot.x, y: spot.y, width: Int64(size.width),
                         height: Int64(size.height), text: "", color: color, shape: "", points: [], from: nil, to: nil),
            NewBoardItem(refName: nil, kind: .arrow, x: 0, y: 0, width: 0, height: 0, text: "", color: "ink",
                         shape: "curve", points: [], from: parentID, to: "new"),
        ]
        var goal = targets(places.filter { $0.id != "new" })
        goal = goal.filter { id, box in items[id].map { box != (mapShown[id] ?? $0.rect) } ?? false }
        pin(goal.keys)
        guard let added = model.addBoardItems(adds), let card = added.first(where: { $0.kind == .note }) else {
            // A full board or a failed save: the message shows, and typing goes on where it was.
            mapShown = mapShown.filter { goal[$0.key] == nil }
            syncFromModel()
            beginEditing(edit.id)
            return
        }
        editor.fitCards.insert(card.id)
        syncFromModel()
        // The other cards glide to make room. They save when typing in the new card ends (AC 19).
        glideMap(to: goal)
        brainstormNewID = card.id
        beginEditing(card.id)
        keepInView(card.rect)
    }

    // MARK: VoiceOver

    /// One element for each map card on screen, and one button for each toggle (AC 27, 35).
    func mapAccessibilityElements() -> [Any] {
        guard !mapTree.isEmpty, let window else { return [] }
        let visible = visibleBoardRect()
        func onScreen(_ box: CGRect) -> CGRect {
            window.convertToScreen(document.convert(box.offsetBy(dx: Self.origin, dy: Self.origin), to: nil))
        }
        var elements: [Any] = []
        let cards = mapTree.values.filter { place in
            guard let item = items[place.id] else { return false }
            return item.kind == .note && !place.hidden && rect(of: place.id).intersects(visible)
        }.sorted { (rect(of: $0.id).minY, rect(of: $0.id).minX) < (rect(of: $1.id).minY, rect(of: $1.id).minX) }
        for place in cards {
            guard let item = items[place.id] else { continue }
            let card = BoardMapElement(canvas: self, cardID: place.id, isToggle: false)
            card.setAccessibilityRole(.staticText)
            card.setAccessibilityLabel(cardLabel(place.id))
            card.setAccessibilityValue(item.text)
            card.setAccessibilityFrame(onScreen(rect(of: place.id)))
            card.setAccessibilityParent(document)
            elements.append(card)
            if let label = toggleLabel(place.id), let centre = toggleCentre(place.id) {
                let half = MindMap.toggleTarget / 2
                let toggle = BoardMapElement(canvas: self, cardID: place.id, isToggle: true)
                toggle.setAccessibilityRole(.button)
                toggle.setAccessibilityLabel(label)
                toggle.setAccessibilityHelp(item.collapsed ? "Expand branch (⌘/)" : "Collapse branch (⌘/)")
                toggle.setAccessibilityFrame(onScreen(CGRect(x: centre.x - half, y: centre.y - half, width: half * 2,
                                                             height: half * 2)))
                toggle.setAccessibilityParent(document)
                elements.append(toggle)
            }
        }
        return elements
    }

    /// "Authentication, card joined to Frontend". A card with no parent is the centre card.
    func cardLabel(_ id: String) -> String {
        let name = MindMap.spokenName(items[id]?.text ?? "")
        guard let parent = mapTree[id]?.parentId.flatMap({ items[$0] }) else { return "\(name), centre card" }
        return "\(name), card joined to \(MindMap.spokenName(parent.text))"
    }

    /// "Collapse Frontend, 1 card" or "Expand Frontend, 1 hidden card".
    func toggleLabel(_ id: String) -> String? {
        guard let place = mapTree[id], !place.children.isEmpty, let item = items[id] else { return nil }
        let name = MindMap.spokenName(item.text)
        return item.collapsed
            ? "Expand \(name), \(MindMap.count(place.descendants, hidden: true))"
            : "Collapse \(name), \(MindMap.count(place.descendants, hidden: false))"
    }

    /// The stroke colour a line shows now, for test runs.
    func strokeColor(of id: String) -> CGColor? { (records[id]?.layer as? CAShapeLayer)?.strokeColor }

    /// The picture look a card draws with, for test runs.
    func look(of id: String) -> CardLook? { records[id]?.look }

    /// Where an item shows now, for test runs.
    func shownRect(of id: String) -> CGRect { rect(of: id) }

    /// Whether a card glide is running, for test runs.
    var isGlidingMap: Bool { mapGlide != nil }

    /// An item's layer, for test runs.
    func layer(of id: String) -> CALayer? { records[id]?.layer }

    /// A plain card's underline: its stroke, width and right end in the card, for test runs.
    func underline(of id: String) -> (color: CGColor?, width: Double, end: Double)? {
        guard let line = records[id]?.underline, !line.isHidden, let path = line.path else { return nil }
        return (line.strokeColor, Double(line.lineWidth), Double(path.boundingBox.maxX))
    }

    /// The selection outlines' colours and the agent rings' colours, for test runs.
    var selectionStrokes: [CGColor] { (selectionLayer.sublayers ?? []).compactMap { ($0 as? CAShapeLayer)?.strokeColor } }
    var ringStrokes: [CGColor] { (ringLayer.sublayers ?? []).compactMap { ($0 as? CAShapeLayer)?.strokeColor } }

    /// A toggle's layer, for test runs.
    func toggleLayer(of id: String) -> CAShapeLayer? { toggles[id] as? CAShapeLayer }

    /// The hover fill now shown, for test runs.
    var hoverPath: CGPath? { hoverLayer.path }
    var focusRingPath: CGPath? { focusRing.path }
    func foldAnimation(of id: String) -> CAAnimationGroup? { records[id]?.layer.animation(forKey: "fold") as? CAAnimationGroup }
    var toggleLayerForTests: CALayer { toggleLayer }
    var focusRingColor: CGColor? { focusRing.strokeColor }
}

/// A map card or its toggle, as VoiceOver reads it. A toggle presses like a button. AppKit asks on
/// the main thread, so the press runs there.
nonisolated final class BoardMapElement: NSAccessibilityElement {
    nonisolated(unsafe) weak var canvas: BoardCanvas?
    let cardID: String
    let isToggle: Bool

    init(canvas: BoardCanvas, cardID: String, isToggle: Bool) {
        self.canvas = canvas
        self.cardID = cardID
        self.isToggle = isToggle
        super.init()
    }

    override func accessibilityPerformPress() -> Bool {
        guard isToggle else { return false }
        let id = cardID
        let target = canvas
        return MainActor.assumeIsolated {
            guard let target else { return false }
            target.flipCollapse(id)
            return true
        }
    }
}

private extension NSString {
    /// How many characters (Unicode scalars, as the engine counts them) stay outside `range`.
    func unicodeScalarsCount(excluding range: NSRange) -> Int {
        let before = substring(to: range.location)
        let after = substring(from: NSMaxRange(range))
        return before.unicodeScalars.count + after.unicodeScalars.count
    }
}

/// The scroll view's document: it takes the board's mouse and keys and hands them to the canvas.
final class BoardDocument: NSView {
    weak var canvas: BoardCanvas?

    override var isFlipped: Bool { true }
    override var acceptsFirstResponder: Bool { true }
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }

    override func becomeFirstResponder() -> Bool {
        canvas?.model?.boardEditor.canvasHasFocus = true
        return true
    }

    override func resignFirstResponder() -> Bool {
        canvas?.model?.boardEditor.canvasHasFocus = false
        return true
    }

    override func mouseDown(with event: NSEvent) { canvas?.pressDown(event) }
    override func mouseDragged(with event: NSEvent) { canvas?.pressDragged(event) }
    override func mouseUp(with event: NSEvent) { canvas?.pressUp(event) }

    // Hover over plain cards and toggles (Design Brief, revision 4 and 5).
    private var hoverArea: NSTrackingArea?

    override func updateTrackingAreas() {
        super.updateTrackingAreas()
        if hoverArea == nil {
            let area = NSTrackingArea(rect: .zero, options: [.mouseMoved, .mouseEnteredAndExited, .activeInKeyWindow,
                                                             .inVisibleRect], owner: self)
            addTrackingArea(area)
            hoverArea = area
        }
    }

    override func mouseMoved(with event: NSEvent) { canvas?.hoverMoved(event) }
    override func mouseExited(with event: NSEvent) { canvas?.hoverMoved(nil) }

    /// Map cards and their toggles, for VoiceOver (AC 27, 35).
    override func accessibilityChildren() -> [Any]? {
        (super.accessibilityChildren() ?? []) + (canvas?.mapAccessibilityElements() ?? [])
    }

    override func menu(for event: NSEvent) -> NSMenu? { canvas?.contextMenu(for: event) }

    override func keyDown(with event: NSEvent) {
        if canvas?.keyDown(event) != true { super.keyDown(with: event) }
    }

    override func selectAll(_ sender: Any?) { canvas?.selectAll() }
}

/// The scroll view. A ⌘ scroll with a mouse wheel zooms around the pointer, as a pinch does.
final class BoardScrollView: NSScrollView {
    weak var canvas: BoardCanvas?

    override func scrollWheel(with event: NSEvent) {
        if event.modifierFlags.contains(.command), !event.hasPreciseScrollingDeltas, let document = documentView {
            let factor = exp(event.scrollingDeltaY * 0.04)
            let center = document.convert(event.locationInWindow, from: nil)
            setMagnification((magnification * factor).clamped(to: BoardEditor.zoomRange), centeredAt: center)
            return
        }
        super.scrollWheel(with: event)
    }

    /// A pinch stops at the zoom limits. AppKit lets a pinch stretch past them and spring back,
    /// and the screen once filled with pink garbage at about 448% during that stretch.
    override func magnify(with event: NSEvent) {
        let clip = contentView
        let before = (origin: clip.bounds.origin, zoom: magnification)
        super.magnify(with: event)
        let range = minMagnification...maxMagnification
        guard !range.contains(magnification) else { return }
        // Zoom around the same board point AppKit just zoomed around: the one point that sat at
        // the same place on screen before and after its step.
        let after = (origin: clip.bounds.origin, zoom: magnification)
        let limit = magnification.clamped(to: range)
        if abs(after.zoom - before.zoom) > 0.000_1 {
            let anchor = CGPoint(x: (after.origin.x * after.zoom - before.origin.x * before.zoom) / (after.zoom - before.zoom),
                                 y: (after.origin.y * after.zoom - before.origin.y * before.zoom) / (after.zoom - before.zoom))
            let onScreen = CGPoint(x: (anchor.x - before.origin.x) * before.zoom, y: (anchor.y - before.origin.y) * before.zoom)
            magnification = limit
            clip.scroll(to: CGPoint(x: anchor.x - onScreen.x / limit, y: anchor.y - onScreen.y / limit))
        } else {
            magnification = limit
        }
        reflectScrolledClipView(clip)
    }
}

/// Holds the board's own layer tree. Clicks pass through to the document under it.
final class BoardLayerHost: NSView {
    var hostedLayer: CALayer? {
        didSet {
            layer = hostedLayer
            wantsLayer = true
        }
    }

    override var isFlipped: Bool { true }
    override func hitTest(_ point: NSPoint) -> NSView? { nil }

    /// Snapshots draw views, not layers; draw the layer tree for them.
    override func draw(_ dirtyRect: NSRect) {
        guard let context = NSGraphicsContext.current?.cgContext, let hostedLayer else { return }
        context.saveGState()
        hostedLayer.render(in: context)
        context.restoreGState()
    }
}

/// The editor for an item's words. It knows its limit and whether it takes line breaks.
final class BoardTextView: NSTextView {
    var limit = 4_000
    var singleLine = false
    /// The modifier keys of the last key press, so Return can tell Shift-Return apart.
    private(set) var lastKeyFlags: NSEvent.ModifierFlags = []

    override func keyDown(with event: NSEvent) {
        lastKeyFlags = event.modifierFlags
        super.keyDown(with: event)
        lastKeyFlags = []
    }
}

/// The dot grid behind the board: one dot, copied across and down by replicator layers, so a pan
/// only moves it and a zoom only respaces it. Nothing is painted.
final class BoardGridView: NSView {
    private let root = CALayer.quiet()
    private let rows = CAReplicatorLayer()
    private let columns = CAReplicatorLayer()
    private let dot = CALayer.quiet()

    override init(frame: NSRect) {
        super.init(frame: frame)
        root.isGeometryFlipped = true
        for layer in [rows, columns] as [CALayer] { layer.delegate = QuietLayers.shared }
        columns.addSublayer(dot)
        rows.addSublayer(columns)
        root.addSublayer(rows)
        layer = root
        wantsLayer = true
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { fatalError("not used") }

    override func hitTest(_ point: NSPoint) -> NSView? { nil }

    override func draw(_ dirtyRect: NSRect) {
        guard let context = NSGraphicsContext.current?.cgContext else { return }
        root.render(in: context)
    }

    /// The closest two dots ever sit on screen, in points.
    static let closest = 12.0

    /// `phase`: how far the board's (0, 0) sits from the view's top-left, in screen points.
    func update(tile: Double, phase: CGPoint, color: NSColor, opacity: Double, size: CGSize) {
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        defer { CATransaction.commit() }
        // The fade goes on the dot's own colour. Fading the whole grid as one group made the screen
        // draw it a second time, off screen, with tens of thousands of copies.
        root.isHidden = opacity <= 0 || tile <= 0 || size.width <= 0
        guard !root.isHidden else { return }
        // Zoomed out, every second (or fourth) dot shows, so the dots never sit closer than 12
        // points: about 11,000 copies on a laptop screen. Board (0, 0) keeps its dot, so the dots
        // that stay are the same ones. The dot's size still follows the zoom.
        let diameter = (2.6 * tile / 24).clamped(to: 1.2...3.2)
        var tile = tile
        while tile < Self.closest { tile *= 2 }
        let shiftX = -phase.x.truncatingRemainder(dividingBy: tile) - tile
        let shiftY = -phase.y.truncatingRemainder(dividingBy: tile) - tile
        let offsetX = shiftX < -tile ? shiftX + tile : shiftX
        let offsetY = shiftY < -tile ? shiftY + tile : shiftY
        dot.frame = CGRect(x: -diameter / 2, y: -diameter / 2, width: diameter, height: diameter)
        dot.cornerRadius = diameter / 2
        dot.backgroundColor = color.withAlphaComponent(color.alphaComponent * opacity).cgColor
        columns.instanceCount = Int(size.width / tile) + 3
        columns.instanceTransform = CATransform3DMakeTranslation(tile, 0, 0)
        rows.instanceCount = Int(size.height / tile) + 3
        rows.instanceTransform = CATransform3DMakeTranslation(0, tile, 0)
        rows.frame = CGRect(x: offsetX, y: offsetY, width: size.width + tile * 3, height: size.height + tile * 3)
        columns.frame = rows.bounds
    }
}

/// Finds the closest line-up for a dragged box among the other items' edges and centres, by binary
/// search over sorted lists, so the cost per frame stays the same on a full board.
struct Snapper {
    struct Line {
        let value: Double
        let box: CGRect
    }

    private let xs: [Line]
    private let ys: [Line]

    init(_ boxes: [CGRect]) {
        xs = boxes.flatMap { box in [box.minX, box.midX, box.maxX].map { Line(value: $0, box: box) } }
            .sorted { $0.value < $1.value }
        ys = boxes.flatMap { box in [box.minY, box.midY, box.maxY].map { Line(value: $0, box: box) } }
            .sorted { $0.value < $1.value }
    }

    struct Result {
        var dx = 0.0
        var dy = 0.0
        var lineX: Line?
        var lineY: Line?

        /// The guide lines to draw, through the shared edge or centre of both boxes.
        func guides(for box: CGRect) -> [(CGPoint, CGPoint)] {
            var lines: [(CGPoint, CGPoint)] = []
            if let lineX {
                lines.append((CGPoint(x: lineX.value, y: min(box.minY, lineX.box.minY)),
                              CGPoint(x: lineX.value, y: max(box.maxY, lineX.box.maxY))))
            }
            if let lineY {
                lines.append((CGPoint(x: min(box.minX, lineY.box.minX), y: lineY.value),
                              CGPoint(x: max(box.maxX, lineY.box.maxX), y: lineY.value)))
            }
            return lines
        }
    }

    func snap(_ box: CGRect, within reach: Double) -> Result {
        var result = Result()
        if let (shift, line) = Self.closest([box.minX, box.midX, box.maxX], in: xs, within: reach) {
            result.dx = shift
            result.lineX = line
        }
        if let (shift, line) = Self.closest([box.minY, box.midY, box.maxY], in: ys, within: reach) {
            result.dy = shift
            result.lineY = line
        }
        return result
    }

    /// The smallest shift that puts one of `values` on a line, if one is within reach. The closer wins.
    private static func closest(_ values: [Double], in lines: [Line], within reach: Double) -> (Double, Line)? {
        var best: (Double, Line)?
        for value in values {
            var low = 0, high = lines.count
            while low < high {
                let middle = (low + high) / 2
                if lines[middle].value < value { low = middle + 1 } else { high = middle }
            }
            for index in [low - 1, low] where lines.indices.contains(index) {
                let shift = lines[index].value - value
                if abs(shift) <= reach, abs(shift) < abs(best?.0 ?? .infinity) { best = (shift, lines[index]) }
            }
        }
        return best
    }
}

/// A menu item that runs a closure.
final class BoardMenuAction: NSObject {
    private let action: () -> Void

    private init(_ action: @escaping () -> Void) {
        self.action = action
    }

    @objc private func run() { action() }

    static func item(_ title: String, enabled: Bool = true, action: @escaping () -> Void) -> NSMenuItem {
        let target = BoardMenuAction(action)
        let item = NSMenuItem(title: title, action: enabled ? #selector(run) : nil, keyEquivalent: "")
        item.target = target
        item.representedObject = target
        item.isEnabled = enabled
        return item
    }
}
