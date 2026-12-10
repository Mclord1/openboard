import AppKit
import OpenBoardCore
import SwiftUI

/// A project's Whiteboard tab: the canvas, with the dock of tools at the bottom, the selection bar
/// over the chosen items, and the one message just above the dock. Zoom lives in the project header
/// (`BoardZoomControls`). Layout and sizes follow the Design Brief.
struct WhiteboardView: View {
    @Bindable var model: AppModel
    let project: Project
    @AppStorage(SettingKey.themeTint) private var tint: ThemeTint = .window

    private var editor: BoardEditor { model.boardEditor }

    var body: some View {
        ZStack {
            if model.boardLoadFailed {
                ContentUnavailableView {
                    Label("Whiteboard Unavailable", systemImage: "exclamationmark.triangle")
                } description: {
                    Text(AppModel.boardLoadFailedMessage)
                } actions: {
                    Button("Try Again") { model.reloadBoard() }
                        .glassButton(prominent: true)
                }
            } else {
                BoardCanvasView(model: model, dotColor: NSColor(SpaceTheme.colors(of: project).first ?? .purple),
                                backdrop: BoardBackdrop(project: project, tinted: tint == .window))
                if model.boardProjectID == project.id && model.boardItems.isEmpty {
                    ContentUnavailableView(
                        "Pick a tool below, then click to add it.", systemImage: "scribble.variable"
                    )
                    .allowsHitTesting(false)
                }
                SelectionBar(model: model)
                VStack(spacing: 12) {
                    Spacer()
                    if let message = model.boardMessage {
                        BoardBanner(text: message.text) { model.boardMessage = nil }
                            .transition(.opacity.combined(with: .move(edge: .bottom)))
                    }
                    BoardDock(model: model)
                }
                .padding(.bottom, 20)
                .animation(.easeOut(duration: 0.2), value: model.boardMessage)
                CharacterCount(editor: editor)
            }
        }
        .coordinateSpace(.named(BoardDock.space))
        .clipped()
        .confirmationDialog(
            model.boardRemoval?.title ?? "",
            isPresented: Binding(get: { model.boardRemoval != nil }, set: { if !$0 { model.boardRemoval = nil } }),
            presenting: model.boardRemoval
        ) { removal in
            Button("Remove", role: .destructive) { model.removeBoardItems(removal.ids) }
        } message: { removal in
            Text(removal.message)
        }
    }
}

/// The floating dock: seven tools, the colour for new items, and Brainstorm. It fades while an item
/// is dragged under it (Design Brief G13). In brainstorm mode it shrinks to the colour, four key
/// hints and "Leave brainstorm", because the mouse breaks the flow.
struct BoardDock: View {
    nonisolated static let space = "board"
    @Bindable var model: AppModel
    @ViewState private var isPickingColor = false
    @Environment(\.colorScheme) private var scheme

    private var editor: BoardEditor { model.boardEditor }

    var body: some View {
        let ink = BoardChrome.ink(scheme)
        HStack(spacing: 2) {
            if model.isBrainstorming {
                colorButton
                BoardChrome.divider(scheme)
                // On a card with no parent, Return acts like Tab, and its hint says so (OB-WB-12-FE AC 10, 29).
                let returnAddsBelow = editor.typingHasParent
                ForEach([
                    ("Return", returnAddsBelow ? "adds a card below" : "adds a card to the right",
                     returnAddsBelow ? "Return adds a card below, joined to the same parent card"
                         : "Return adds a card to the right, joined to this card"),
                    ("Tab", "adds a card to the right", "Tab adds a card to the right, joined to this card"),
                    ("⇧ Return", "starts a new line", "Shift Return starts a new line in this card"),
                    ("Esc", "stops typing", "Escape stops typing"),
                ], id: \.0) { key, meaning, spoken in
                    BrainstormHint(key: key, meaning: meaning, spoken: spoken)
                }
                BoardChrome.divider(scheme)
                Button { model.toggleBrainstorm() } label: {
                    Label("Leave brainstorm", systemImage: "xmark.circle")
                        .font(.system(size: 13, weight: .semibold))
                        .foregroundStyle(ink)
                        .padding(.horizontal, 10)
                        .frame(height: 36)
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .focusable(false)
                .help("Leave brainstorm (⌘.)")
            } else {
                ForEach(BoardTool.allCases) { tool in
                    let isChosen = editor.tool == tool
                    Button {
                        editor.canvas?.choose(tool)
                        editor.tool = tool
                    } label: {
                        Image(systemName: tool.symbol)
                            .font(.system(size: 15, weight: .medium))
                            .foregroundStyle(isChosen ? Color.white : ink)
                            .frame(width: 36, height: 36)
                            .background {
                                if isChosen { RoundedRectangle(cornerRadius: 10, style: .continuous).fill(Color.accentColor) }
                            }
                            .contentShape(Rectangle())
                    }
                    .buttonStyle(.plain)
                    .focusable(false)
                    .help("\(tool.title) (\(String(tool.key).uppercased()))")
                    .accessibilityLabel(tool.title)
                    .accessibilityAddTraits(isChosen ? .isSelected : [])
                }
                BoardChrome.divider(scheme)
                colorButton
                BoardChrome.divider(scheme)
                Button { model.toggleBrainstorm() } label: {
                    Label("Brainstorm", systemImage: "lightbulb")
                        .font(.system(size: 13, weight: .semibold))
                        .foregroundStyle(ink)
                        .padding(.horizontal, 10)
                        .frame(height: 36)
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .focusable(false)
                .disabled(!model.canBrainstorm)
                .help("Brainstorm (⌘.)")
            }
        }
        .padding(5)
        .boardPanel(in: RoundedRectangle(cornerRadius: 15, style: .continuous))
        .opacity(editor.dockFaded ? 0.4 : 1)
        .animation(.easeOut(duration: 0.15), value: editor.dockFaded)
        .onGeometryChange(for: CGRect.self) { $0.frame(in: .named(Self.space)) } action: { editor.dockFrame = $0 }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(model.isBrainstorming ? "Brainstorm keys" : "Whiteboard tools")
    }

    private var colorButton: some View {
        // In brainstorm mode it shows the note being typed in, whose colour the next note copies (AC 6).
        let shown = model.isBrainstorming ? editor.typingNoteColor ?? editor.color(for: .note) : editor.color(for: editor.dockKind)
        return Button {
            isPickingColor.toggle()
        } label: {
            Circle()
                .fill(Color(nsColor: swatch(shown, kind: editor.dockKind)))
                .overlay(Circle().strokeBorder(BoardChrome.ink(scheme).opacity(0.35), lineWidth: 1))
                .frame(width: 22, height: 22)
                .frame(width: 36, height: 36)
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .focusable(false)
        .help(model.isBrainstorming ? "Card colour" : "Colour for new items")
        .accessibilityLabel(model.isBrainstorming ? "Card colour" : "Colour for new items")
        .appKitPopover(isPresented: $isPickingColor, arrowEdge: .top) {
            BoardSwatchRow(names: BoardPalette.names(for: editor.dockKind), chosen: [shown],
                      kind: editor.dockKind) { name in
                editor.setColor(name, for: editor.dockKind)
                // In brainstorm mode the note being typed takes it too, so the next note copies it (AC 6).
                if model.isBrainstorming { editor.canvas?.recolorBrainstormNote(name) }
                isPickingColor = false
            }
            .padding(8)
        }
    }

    private func swatch(_ name: String, kind: BoardItemKind) -> NSColor {
        kind.takesFill ? BoardPalette.fill(name) : BoardPalette.ink(name, dark: scheme == .dark)
    }
}

/// One brainstorm key hint, such as "Return adds a card below", with the key in a small cap.
private struct BrainstormHint: View {
    let key: String
    let meaning: String
    /// The longer name VoiceOver reads.
    let spoken: String
    @Environment(\.colorScheme) private var scheme

    var body: some View {
        HStack(spacing: 5) {
            Text(key)
                .font(.system(size: 12, weight: .semibold))
                .foregroundStyle(BoardChrome.ink(scheme))
                .padding(.horizontal, 6)
                .padding(.vertical, 2)
                .background(RoundedRectangle(cornerRadius: 5, style: .continuous).fill(BoardChrome.keyCap(scheme)))
            Text(meaning)
                .font(.system(size: 12, weight: .medium))
                .foregroundStyle(BoardChrome.secondary(scheme))
        }
        .padding(.horizontal, 8)
        .frame(height: 36)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(spoken)
    }
}

/// The board's floating panels (dock, selection bar, banner) draw their own colours, so they read the
/// same whether or not Liquid Glass can draw. The glass's own vibrant colours wash out on the pale
/// board and vanish in snapshots. Light pairs: ink #1d1c21 on #f7f6f9 is 15.7:1, hints #55525c are
/// 7.1:1, dividers #8e8a96 are 3.1:1. Dark pairs: #ecebef on #2c2b30 is 11.8:1, hints #b8b5bf are
/// 7.0:1, dividers #85828c are 3.7:1.
enum BoardChrome {
    static func ink(_ scheme: ColorScheme) -> Color {
        scheme == .dark ? hex(0xECEBEF) : hex(0x1D1C21)
    }

    static func secondary(_ scheme: ColorScheme) -> Color {
        scheme == .dark ? hex(0xB8B5BF) : hex(0x55525C)
    }

    static func panel(_ scheme: ColorScheme) -> Color {
        scheme == .dark ? hex(0x2C2B30) : hex(0xF7F6F9)
    }

    static func keyCap(_ scheme: ColorScheme) -> Color {
        scheme == .dark ? hex(0x45434B) : hex(0xE4E2E8)
    }

    static func dividerColor(_ scheme: ColorScheme) -> Color {
        scheme == .dark ? hex(0x85828C) : hex(0x8E8A96)
    }

    static func divider(_ scheme: ColorScheme, height: CGFloat = 24) -> some View {
        Rectangle()
            .fill(dividerColor(scheme))
            .frame(width: 1, height: height)
            .padding(.horizontal, 4)
            .accessibilityHidden(true)
    }

    private static func hex(_ value: Int) -> Color {
        Color(.sRGB, red: Double((value >> 16) & 0xFF) / 255, green: Double((value >> 8) & 0xFF) / 255,
              blue: Double(value & 0xFF) / 255)
    }
}

private struct BoardPanel<S: InsettableShape>: ViewModifier {
    let shape: S
    @AppStorage(SettingKey.cardStyle) private var style: CardStyle = .glass
    @Environment(\.colorScheme) private var scheme

    func body(content: Content) -> some View {
        let fill = BoardChrome.panel(scheme)
        let edge = shape.strokeBorder(BoardChrome.ink(scheme).opacity(scheme == .dark ? 0.18 : 0.12), lineWidth: 0.5)
        Group {
            if style == .solid {
                // Solid cards (and snapshots, which can't show glass): an opaque panel.
                content.background(fill, in: shape)
            } else {
                // Glass over a light wash of the panel colour, so the icons keep their contrast.
                content.background(fill.opacity(0.72), in: shape).liquidGlass(in: shape)
            }
        }
        .overlay(edge)
        .shadow(color: .black.opacity(scheme == .dark ? 0.35 : 0.12), radius: 10, y: 4)
    }
}

extension View {
    /// A floating board panel with its own fill and edge, glass or solid by the Cards setting.
    func boardPanel(in shape: some InsettableShape) -> some View {
        modifier(BoardPanel(shape: shape))
    }
}

/// A row of colour swatches, 22 points each with a 30-point hit area. The chosen one has a ring.
struct BoardSwatchRow: View {
    let names: [String]
    let chosen: Set<String>
    let kind: BoardItemKind
    let pick: (String) -> Void
    @Environment(\.colorScheme) private var scheme

    var body: some View {
        HStack(spacing: 0) {
            ForEach(names, id: \.self) { name in
                Button {
                    pick(name)
                } label: {
                    Circle()
                        .fill(Color(nsColor: kind.takesFill ? BoardPalette.fill(name) : BoardPalette.ink(name, dark: scheme == .dark)))
                        .overlay(Circle().strokeBorder(.primary.opacity(0.2), lineWidth: 1))
                        .frame(width: 22, height: 22)
                        .padding(2)
                        .overlay {
                            if chosen.contains(name) { Circle().strokeBorder(Color.accentColor, lineWidth: 2) }
                        }
                        .frame(width: 30, height: 30)
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .focusable(false)
                .help(BoardPalette.title(name))
                .accessibilityLabel(BoardPalette.title(name))
            }
        }
    }
}

/// Over the chosen items, 12 points above them (or below, with no room above): their colour, the kind
/// of shape for shapes, and Tidy Up when two or more chosen items can move.
private struct SelectionBar: View {
    @Bindable var model: AppModel
    @Environment(\.colorScheme) private var scheme

    var body: some View {
        let editor = model.boardEditor
        let chosen = model.boardItems.filter { model.boardSelection.contains($0.id) }
        let kinds = Set(chosen.map(\.kind))
        let names = kinds.isEmpty ? [] : kinds.allSatisfy(\.takesFill) ? BoardPalette.fills
            : kinds.allSatisfy({ !$0.takesFill }) ? BoardPalette.inks : []
        let tidies = model.canTidyUpBoard
        if let frame = editor.selectionFrame, !chosen.isEmpty, editor.editingCount == nil,
           !names.isEmpty || kinds == [.shape] || tidies {
            GeometryReader { geometry in
                let above = frame.minY - 12 - 20
                let y = above > 30 ? above : min(frame.maxY + 12 + 20, geometry.size.height - 110)
                HStack(spacing: 4) {
                    if !names.isEmpty {
                        BoardSwatchRow(names: names, chosen: Set(chosen.map(\.color)), kind: kinds.first ?? .note) { name in
                            model.recolorBoardItems(model.boardSelection, to: name)
                        }
                    }
                    if kinds == [.shape] {
                        BoardChrome.divider(scheme, height: 22)
                        ForEach([("box", "square"), ("rounded", "app"), ("circle", "circle"), ("diamond", "diamond")],
                                id: \.0) { shape, symbol in
                            Button {
                                model.reshapeBoardItems(model.boardSelection, to: shape)
                            } label: {
                                Image(systemName: symbol)
                                    .foregroundStyle(chosen.allSatisfy { $0.shape == shape } ? Color.accentColor : BoardChrome.ink(scheme))
                                    .frame(width: 30, height: 30)
                                    .contentShape(Rectangle())
                            }
                            .buttonStyle(.plain)
                            .focusable(false)
                            .help(shape == "rounded" ? "Rounded box" : shape.capitalized)
                        }
                    }
                    if tidies {
                        if !names.isEmpty || kinds == [.shape] { BoardChrome.divider(scheme, height: 22) }
                        Button { editor.canvas?.tidyUp() } label: {
                            Label("Tidy Up", systemImage: "square.grid.3x3")
                                .font(.system(size: 13, weight: .semibold))
                                .foregroundStyle(BoardChrome.ink(scheme))
                                .padding(.horizontal, 8)
                                .frame(height: 30)
                                .contentShape(Rectangle())
                        }
                        .buttonStyle(.plain)
                        .focusable(false)
                        .help("Tidy Up (⌃⌥T)")
                    }
                }
                .padding(.horizontal, 6)
                .padding(.vertical, 3)
                .boardPanel(in: Capsule())
                .fixedSize()
                .position(x: frame.midX.clamped(to: 160...max(160, geometry.size.width - 160)), y: y)
            }
        }
    }
}

/// The one message over the board, in a pill just above the dock.
private struct BoardBanner: View {
    let text: String
    let close: () -> Void
    @Environment(\.colorScheme) private var scheme

    var body: some View {
        HStack(spacing: 8) {
            Text(text)
                .font(.callout.weight(.medium))
                .lineLimit(2)
            Button(action: close) {
                Image(systemName: "xmark.circle.fill")
                    .foregroundStyle(BoardChrome.secondary(scheme))
            }
            .buttonStyle(.plain)
            .help("Close")
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 8)
        .foregroundStyle(BoardChrome.ink(scheme))
        .boardPanel(in: Capsule())
        .accessibilityElement(children: .combine)
    }
}

/// How many characters the item being typed in holds, shown from 3,800 of 4,000 (Design Brief G10).
private struct CharacterCount: View {
    let editor: BoardEditor

    var body: some View {
        if let count = editor.editingCount, count * 100 >= editor.editingLimit * 95 {
            VStack {
                Spacer()
                HStack {
                    Spacer()
                    Text("\(count.formatted()) of \(editor.editingLimit.formatted())")
                        .font(.caption.weight(.semibold).monospacedDigit())
                        .foregroundStyle(count >= editor.editingLimit ? Color.red : Color.secondary)
                        .padding(.horizontal, 10)
                        .padding(.vertical, 5)
                        .liquidGlass(in: Capsule())
                }
            }
            .padding(20)
            .allowsHitTesting(false)
        }
    }
}

/// Zoom, in the project header while the Whiteboard tab shows: minus, the percent (a menu of levels),
/// plus, and Zoom to Fit.
struct BoardZoomControls: View {
    let model: AppModel

    private var editor: BoardEditor { model.boardEditor }

    var body: some View {
        HStack(spacing: 6) {
            Button { editor.canvas?.zoom(by: -1) } label: { Image(systemName: "minus") }
                .glassButton(circle: true)
                .help("Zoom Out (⌘−)")
                .disabled(editor.zoom <= BoardEditor.zoomRange.lowerBound + 0.001)
            Menu {
                ForEach([0.5, 1, 2], id: \.self) { level in
                    Button("\(Int(level * 100))%") { editor.canvas?.zoom(to: level) }
                }
                Divider()
                Button("Zoom to Fit") { editor.canvas?.zoomToFit() }
            } label: {
                Text("\(Int((editor.zoom * 100).rounded()))%")
                    .monospacedDigit()
                    .frame(minWidth: 40)
            }
            .glassMenu()
            .help("Choose a zoom level")
            .accessibilityLabel("Choose a zoom level")
            Button { editor.canvas?.zoom(by: 1) } label: { Image(systemName: "plus") }
                .glassButton(circle: true)
                .help("Zoom In (⌘+)")
                .disabled(editor.zoom >= BoardEditor.zoomRange.upperBound - 0.001)
            Button { editor.canvas?.zoomToFit() } label: { Image(systemName: "arrow.up.left.and.arrow.down.right") }
                .glassButton(circle: true)
                .help("Zoom to Fit (⇧⌘0)")
        }
        .disabled(model.boardLoadFailed)
    }
}
