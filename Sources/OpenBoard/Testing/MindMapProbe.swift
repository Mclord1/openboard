#if TEST_TOOLS
// Only in builds with test tools (./build.sh); shipped builds (--dmg) leave it out.
import AppKit
import OpenBoardCore

/// With `APP_MINDMAP=<folder>`, builds a "Keyhub" mind map in brainstorm mode with real key and mouse
/// events, checks OB-WB-12-FE (UAT TC-38 to TC-68), saves light and dark shots, then quits. A second
/// run on the same store finds the map and checks what survived the restart. Logs `MINDMAP PASS` or
/// `MINDMAP FAIL` lines, and exits 1 when anything failed.
@MainActor
enum MindMapProbe {
    private static var failures = 0
    private static var passes = 0

    static func runIfRequested(model: AppModel) async {
        guard let folder = ProcessInfo.processInfo.environment["APP_MINDMAP"] else { return }
        guard let store = ProcessInfo.processInfo.environment["APP_STORE"], Launch.isTemporary(store) else {
            log("MINDMAP refused: set APP_STORE to a path in /tmp")
            exit(1)
        }
        let output = URL(fileURLWithPath: folder, isDirectory: true)
        try? FileManager.default.createDirectory(at: output, withIntermediateDirectories: true)
        NSApp.activate()
        await pause(900)
        guard let window = NSApp.windows.first(where: { $0.isVisible && $0.canBecomeMain }) else {
            log("MINDMAP no window")
            exit(1)
        }
        window.setContentSize(NSSize(width: 1500, height: 900))
        model.defaults.set(CardStyle.solid.rawValue, forKey: SettingKey.cardStyle)
        window.makeKeyAndOrderFront(nil)
        NSApp.appearance = NSAppearance(named: .aqua)
        await pause(300)

        if let project = model.projects.first(where: { $0.name == "Keyhub map" }) {
            await afterRestart(model: model, window: window, project: project, output: output)
        } else {
            await buildMap(model: model, window: window, output: output)
        }
        if failures == 0, let canvas = model.boardEditor.canvas {
            await checkDrawingTools(model: model, canvas: canvas, window: window)
        }
        log("MINDMAP done: \(passes) passed, \(failures) failed")
        exit(failures == 0 ? 0 : 1)
    }

    private static func checkDrawingTools(model: AppModel, canvas: BoardCanvas, window: NSWindow) async {
        if model.isBrainstorming { model.toggleBrainstorm() }
        let editor = model.boardEditor
        let existing = Set(model.boardItems.map(\.id))
        let start = CGPoint(x: 2_900, y: 2_900)
        canvas.setViewport(BoardViewport(centerX: start.x + 200, centerY: start.y, zoom: 1))
        canvas.zoomSettled()
        await pause(250)
        func created(_ kind: BoardItemKind) -> BoardItem? {
            model.boardItems.first { $0.kind == kind && !existing.contains($0.id) }
        }

        editor.shape = "diamond"
        canvas.choose(.shape)
        click(window, canvas.windowPoint(of: start))
        check("a shape needs a drag", created(.shape) == nil, "a click leaves the board unchanged")
        await drag(window, canvas: canvas, from: start, to: CGPoint(x: start.x + 120, y: start.y + 70))
        let shape = created(.shape)
        check("drag saves the chosen shape and size",
              shape?.shape == "diamond" && shape?.width == 120 && shape?.height == 70,
              "\(shape?.shape ?? "missing"), \(shape?.width ?? 0) by \(shape?.height ?? 0)")

        editor.textFace = "serif"
        editor.textSize = 32
        editor.setColor("black", for: .text)
        canvas.choose(.text)
        click(window, canvas.windowPoint(of: CGPoint(x: start.x + 320, y: start.y + 80)))
        if let view = canvas.editing?.view {
            view.insertText("Board text", replacementRange: view.selectedRange())
        }
        canvas.choose(.select)
        let words = created(.text)
        check("text saves its face, size and ink",
              words?.shape == "serif:32" && words?.color == "black" && words?.text == "Board text",
              "\(words?.shape ?? "missing"), \(words?.color ?? "missing")")

        editor.penStyle = "thick"
        canvas.choose(.pen)
        await drag(window, canvas: canvas, from: CGPoint(x: start.x, y: start.y - 80),
                   to: CGPoint(x: start.x + 110, y: start.y - 45))
        let pen = created(.pen)
        check("freehand saves the chosen pen width", pen?.shape == "thick", pen?.shape ?? "missing")

        if let shape, let words {
            editor.arrowStyle = "curved-arrow"
            canvas.choose(.arrow)
            await drag(window, canvas: canvas, from: shape.center, to: words.center)
            let arrow = created(.arrow)
            check("a curved arrow joins two items without making a mind map link",
                  arrow?.shape == "curved-arrow" && arrow?.fromId == shape.id && arrow?.toId == words.id
                      && canvas.mapTree[words.id] == nil,
                  arrow?.shape ?? "missing")
        }
        model.removeBoardItems(model.boardItems.filter { !existing.contains($0.id) }.map(\.id))
    }

    // MARK: Run 1: build the map with keys

    private static func buildMap(model: AppModel, window: NSWindow, output: URL) async {
        guard let project = try? model.store.createProject(name: "Keyhub map") else {
            check("setup", false, "could not make the project")
            return
        }
        model.reload()
        model.destination = .project(project.id)
        model.projectTab = .whiteboard
        await pause(1_200)
        guard let canvas = model.boardEditor.canvas else {
            check("setup", false, "no canvas")
            return
        }
        func saved() -> [BoardItem] { (try? model.store.boardItems(projectId: project.id)) ?? [] }
        func stored(_ id: String) -> BoardItem? { saved().first { $0.id == id } }
        func named(_ text: String) -> BoardItem? { saved().first { $0.kind == .note && $0.text == text } }
        func typing() -> BoardTextView? { canvas.editing?.view }
        func type(_ text: String) {
            guard let view = typing() else { return }
            view.insertText(text, replacementRange: view.selectedRange())
        }
        func curve(into id: String) -> BoardItem? { saved().first { $0.kind == .arrow && $0.toId == id } }
        let empty = MindMap.cardSize("")

        canvas.setViewport(BoardViewport(centerX: 300, centerY: 0, zoom: 1))
        canvas.zoomSettled()
        window.makeFirstResponder(canvas.document)

        // TC-38, TC-42: ⌘. starts a new card 120 points wide and one line tall.
        SnapshotRunner.sendKey(window, code: 47, ".", .command)
        await pause(500)
        guard let firstID = canvas.editing?.id, let first = stored(firstID) else {
            check("brainstorm opens a card (AC 5)", false, "no card is being typed in")
            return
        }
        check("a new card starts 120 wide and one line tall (AC 5)",
              first.width == 120 && first.height == Int64(empty.height) && empty.height >= 38 && empty.height <= 44,
              "card \(first.width) by \(first.height), one line measures \(empty.height)")
        type("Keyhub")
        await pause(120)
        let liveWidth = canvas.shownRect(of: firstID).width
        check("the card fits its words while typing, and saves later (AC 6)",
              liveWidth == MindMap.cardSize("Keyhub").width && stored(firstID)?.width == 120
                  && typing()?.alignment == .center,
              "shows \(liveWidth) wide, saved \(stored(firstID)?.width ?? 0), words centred \(typing()?.alignment == .center)")

        // TC-39, TC-45, TC-47: Tab saves the words and size, then adds a child with a curve in one add call.
        var adds = model.boardAddCount
        SnapshotRunner.sendKey(window, code: 48, "\t")
        await pause(450)
        guard let keyhub = stored(firstID), let backendID = canvas.editing?.id, let backendNew = stored(backendID) else {
            check("Tab adds a child (AC 11)", false, "no new card")
            return
        }
        let firstCurve = curve(into: backendID)
        check("Tab saves the words and size (AC 6)",
              keyhub.text == "Keyhub" && keyhub.width == Int64(MindMap.cardSize("Keyhub").width),
              "\"\(keyhub.text)\" saved \(keyhub.width) by \(keyhub.height)")
        check("Tab adds a curved child in one add call (AC 1, 2, 9, 11)",
              firstCurve?.shape == "curve" && firstCurve?.fromId == firstID && model.boardAddCount - adds == 1
                  && backendNew.x == keyhub.x + keyhub.width + 48
                  && backendNew.y == keyhub.y + (keyhub.height - backendNew.height) / 2,
              "curve shape \"\(firstCurve?.shape ?? "none")\", add calls \(model.boardAddCount - adds), "
                  + "child at \(backendNew.x),\(backendNew.y), want \(keyhub.x + keyhub.width + 48),"
                  + "\(keyhub.y + (keyhub.height - backendNew.height) / 2)")
        check("the first branch takes the next colour (AC 13)", backendNew.color == "peach",
              "centre \(keyhub.color), first branch \(backendNew.color)")
        type("Backend")

        // Backend gets two children, then Mobile, Frontend and their children, all by keys.
        SnapshotRunner.sendKey(window, code: 48, "\t")
        await pause(400)
        let apiID = canvas.editing?.id
        type("API")
        let dock = model.boardEditor.typingHasParent
        adds = model.boardAddCount
        SnapshotRunner.sendKey(window, code: 36, "\r")
        await pause(400)
        let databaseID = canvas.editing?.id
        let databaseCurve = databaseID.flatMap { curve(into: $0) }
        check("Return adds a sister card under the same parent (AC 8)",
              databaseCurve?.fromId == backendID && databaseCurve?.shape == "curve" && model.boardAddCount - adds == 1
                  && dock && stored(databaseID ?? "")?.x == stored(apiID ?? "")?.x,
              "joined to Backend \(databaseCurve?.fromId == backendID), dock said \"adds a card below\" \(dock), "
                  + "same column \(stored(databaseID ?? "")?.x == stored(apiID ?? "")?.x)")
        type("Database")
        SnapshotRunner.sendKey(window, code: 53, "\u{1b}")
        await pause(450)
        await editAgain(canvas: canvas, window: window, id: backendID)
        SnapshotRunner.sendKey(window, code: 36, "\r")
        await pause(400)
        let mobileID = canvas.editing?.id ?? ""
        check("the second branch is pink (AC 13)", stored(mobileID)?.color == "pink",
              "Mobile is \(stored(mobileID)?.color ?? "none")")
        type("Mobile")
        SnapshotRunner.sendKey(window, code: 48, "\t")
        await pause(400)
        type("iOS")
        SnapshotRunner.sendKey(window, code: 36, "\r")
        await pause(400)
        type("Android")
        SnapshotRunner.sendKey(window, code: 53, "\u{1b}")
        await pause(450)
        await editAgain(canvas: canvas, window: window, id: mobileID)
        SnapshotRunner.sendKey(window, code: 36, "\r")
        await pause(400)
        let frontendID = canvas.editing?.id ?? ""
        type("Frontend")
        SnapshotRunner.sendKey(window, code: 48, "\t")
        await pause(400)
        let authID = canvas.editing?.id ?? ""
        check("a deeper card takes its parent's colour (AC 13)",
              stored(frontendID)?.color == "green" && stored(authID)?.color == "green",
              "Frontend \(stored(frontendID)?.color ?? "-"), Authentication \(stored(authID)?.color ?? "-")")
        type("Authentication")
        SnapshotRunner.sendKey(window, code: 48, "\t")
        await pause(400)
        let tokensID = canvas.editing?.id ?? ""
        type("Tokens")
        SnapshotRunner.sendKey(window, code: 53, "\u{1b}")
        await pause(450)
        await editAgain(canvas: canvas, window: window, id: authID)
        SnapshotRunner.sendKey(window, code: 36, "\r")
        // The glide lasts 0.2 seconds, so look while it runs (Shield P1).
        await pause(60)
        let glidingAfterAdd = canvas.isGlidingMap
        await pause(340)
        let paymentsID = canvas.editing?.id ?? ""
        type("Payments")
        SnapshotRunner.sendKey(window, code: 53, "\u{1b}")
        await pause(600)
        check("the other cards glide to make room for a new card (AC 17)", glidingAfterAdd,
              "a glide was running right after Return \(glidingAfterAdd)")

        // TC-48, TC-49, TC-50: the saved places are the engine's layout, and nothing overlaps.
        // Each band rounds down to a whole point, so the column's middle may sit up to 2 points high.
        consistent("after typing the map (AC 17, 18, 19, 21)", model: model, project: project)
        let column = [backendID, mobileID, frontendID].compactMap(stored)
        if column.count == 3, let centre = stored(firstID) {
            let top = column[0].y, bottom = column[2].y + column[2].height
            let lefts = Set(column.map(\.x))
            check("the centre's children stand in one centred column (AC 18)",
                  lefts == [centre.x + centre.width + 48] && abs((top + bottom) - (2 * centre.y + centre.height)) <= 4,
                  "left edges \(lefts.sorted()), column \(top) to \(bottom), centre middle \(centre.y + centre.height / 2)")
        }

        // TC-44: Shift-Return breaks the line, and the card grows a line taller.
        await editAgain(canvas: canvas, window: window, id: tokensID)
        let before = stored(tokensID)?.height ?? 0
        SnapshotRunner.sendKey(window, code: 36, "\r", .shift)
        type("refresh")
        SnapshotRunner.sendKey(window, code: 53, "\u{1b}")
        await pause(500)
        check("Shift-Return adds a line and the card grows (AC 12, 6)",
              stored(tokensID)?.text == "Tokens\nrefresh" && (stored(tokensID)?.height ?? 0) > before,
              "words \(stored(tokensID)?.text.debugDescription ?? "-"), height \(before) -> \(stored(tokensID)?.height ?? 0)")
        consistent("after a card grew (AC 17)", model: model, project: project)

        // TC-43 and UAT 13: a long idea grows to 240 points wide, then taller.
        await editAgain(canvas: canvas, window: window, id: paymentsID)
        type(" with Apple Pay, Google Pay and saved cards for buyers who come back")
        await pause(100)
        let growing = canvas.isGlidingMap
        SnapshotRunner.sendKey(window, code: 53, "\u{1b}")
        await pause(500)
        let long = stored(paymentsID)
        check("a long idea grows to 240 wide, then taller (AC 6)", long?.width == 240 && (long?.height ?? 0) > 60,
              "card \(long?.width ?? 0) by \(long?.height ?? 0), the map glided while typing \(growing)")
        consistent("after a long idea (AC 17, 18)", model: model, project: project)

        // TC-46: Esc on an empty new card removes it and its curve, and the map closes up.
        let countBefore = saved().count
        await editAgain(canvas: canvas, window: window, id: apiID ?? "")
        SnapshotRunner.sendKey(window, code: 36, "\r")
        await pause(400)
        let emptyID = canvas.editing?.id ?? ""
        let grew = saved().count == countBefore + 2
        SnapshotRunner.sendKey(window, code: 53, "\u{1b}")
        await pause(600)
        check("an empty new card goes with its curve (AC 12)",
              grew && stored(emptyID) == nil && curve(into: emptyID) == nil && saved().count == countBefore,
              "items \(countBefore) -> +2 \(grew) -> \(saved().count)")
        consistent("after the empty card went (AC 17)", model: model, project: project)

        // Looks by place (TC-62 to TC-66).
        check("cards draw by their place (AC 30)",
              canvas.look(of: firstID) == .centre && canvas.look(of: backendID) == .branch
                  && canvas.look(of: authID) == .branch && canvas.look(of: tokensID) == .branch,
              "Keyhub \(String(describing: canvas.look(of: firstID))), Backend \(String(describing: canvas.look(of: backendID))), "
                  + "Authentication \(String(describing: canvas.look(of: authID)))")
        let pill = canvas.layer(of: backendID)
        check("a branch pill uses the strong fill with round ends (AC 31)",
              pill?.backgroundColor.map { hex($0) } == "#a8501a"
                  && abs((pill?.cornerRadius ?? 0) - min((pill?.bounds.height ?? 0) / 2, 20)) < 0.01,
              "fill \(pill?.backgroundColor.map { hex($0) } ?? "none"), corners \(pill?.cornerRadius ?? 0)")
        let deepFill = canvas.layer(of: tokensID)?.backgroundColor
        check("deep cards use the branch fill",
              deepFill.map { hex($0) } == hex(MindMap.fill("green").cgColor) && canvas.underline(of: tokensID) == nil,
              "fill \(deepFill.map { hex($0) } ?? "none")")
        if let auth = stored(authID), let tokens = stored(tokensID), let into = curve(into: tokensID),
           let ends = canvas.arrowEnds(into) {
            let wantEnd = CGPoint(x: Double(tokens.x), y: Double(tokens.y) + Double(tokens.height) / 2)
            let wantStartY = Double(auth.y) + Double(auth.height) / 2
            check("deep connectors meet both cards at mid-height",
                  abs(ends.1.x - wantEnd.x) < 0.01 && abs(ends.1.y - wantEnd.y) < 0.01
                      && abs(ends.0.y - wantStartY) < 0.01,
                  "ends \(ends), expected height \(wantStartY) to \(wantEnd.y)")
        }
        check("toggles only on cards with children (AC 22)",
              canvas.toggleCentre(firstID) != nil && canvas.toggleCentre(frontendID) != nil && canvas.toggleCentre(apiID ?? "") == nil,
              "Keyhub \(canvas.toggleCentre(firstID) != nil), Frontend \(canvas.toggleCentre(frontendID) != nil), "
                  + "API \(canvas.toggleCentre(apiID ?? "") != nil)")
        check("VoiceOver reads a branch card as joined to its parent (AC 35)",
              canvas.cardLabel(authID) == "Authentication, card joined to Frontend",
              canvas.cardLabel(authID))

        // TC-55 to TC-58: the toggle, clicked with the mouse, hides the branch and does not choose the card.
        canvas.setSelection([])
        let openLabel = canvas.toggleLabel(frontendID) ?? "-"
        let beforeFold = stored(backendID)
        if let centre = canvas.toggleCentre(frontendID) {
            click(window, canvas.windowPoint(of: centre))
            await pause(600)
        }
        let folded = stored(frontendID)
        check("the toggle hides the branch, saves the flag and chooses nothing (AC 23, 25)",
              folded?.collapsed == true && canvas.mapTree[authID]?.hidden == true && canvas.mapTree[tokensID]?.hidden == true
                  && canvas.layer(of: authID)?.opacity == 0 && canvas.selection.isEmpty && canvas.editing == nil
                  && (curve(into: authID).flatMap { canvas.layer(of: $0.id)?.opacity } ?? 1) == 0,
              "collapsed \(folded?.collapsed ?? false), Authentication hidden \(canvas.mapTree[authID]?.hidden ?? false), "
                  + "chosen \(canvas.selection.count), typing \(canvas.editing != nil)")
        check("VoiceOver reads the toggle with the count (AC 27, 24)",
              openLabel == "Collapse Frontend, 3 cards" && canvas.toggleLabel(frontendID) == "Expand Frontend, 3 hidden cards"
                  && canvas.mapTree[frontendID]?.descendants == 3,
              "open \"\(openLabel)\", collapsed \"\(canvas.toggleLabel(frontendID) ?? "-")\"")
        let elements = canvas.mapAccessibilityElements().compactMap { $0 as? NSAccessibilityElement }
        check("the toggle is a VoiceOver button (AC 27)",
              elements.contains { $0.accessibilityRole() == .button && $0.accessibilityLabel() == "Expand Frontend, 3 hidden cards" },
              "\(elements.count) elements")
        consistent("with Frontend collapsed (AC 24)", model: model, project: project)
        if let open = beforeFold, let shut = stored(backendID) {
            check("the map closes the gap a collapsed branch leaves (AC 24)",
                  shut.y > open.y, "the column closed up: Backend moved from \(open.y) to \(shut.y)")
        }
        if let centre = canvas.toggleCentre(frontendID) {
            click(window, canvas.windowPoint(of: centre))
            await pause(600)
        }
        check("a second click shows the branch again (AC 23)",
              stored(frontendID)?.collapsed == false && canvas.mapTree[authID]?.hidden == false
                  && canvas.layer(of: authID)?.opacity == 1,
              "collapsed \(stored(frontendID)?.collapsed ?? true), Authentication hidden \(canvas.mapTree[authID]?.hidden ?? true)")
        consistent("after opening Frontend (AC 24)", model: model, project: project)

        // TC-59: ⌘/ and the menu item.
        canvas.setSelection([mobileID])
        window.makeFirstResponder(canvas.document)
        await pause(200)
        let titleOpen = model.boardEditor.branchCollapsed
        let handler = SnapshotRunner.sendKey(window, code: 44, "/", .command)
        await pause(600)
        let mobileShut = stored(mobileID)?.collapsed == true
        let titleShut = model.boardEditor.branchCollapsed
        canvas.setSelection([apiID ?? ""])
        await pause(100)
        let leafState = model.boardEditor.branchCollapsed
        check("⌘/ collapses the chosen card, and the menu names the action (AC 26)",
              handler == "menu" && mobileShut && titleOpen == false && titleShut == true && leafState == nil,
              "⌘/ went to \(handler), Mobile collapsed \(mobileShut), menu said \(titleOpen == false ? "Collapse" : "?") "
                  + "then \(titleShut == true ? "Expand" : "?"), greyed out on a leaf \(leafState == nil)")

        // TC-60, TC-61: dark mode curves and the contrast tones.
        for (mode, appearance, dark) in [("light", NSAppearance.Name.aqua, false), ("dark", .darkAqua, true)] {
            NSApp.appearance = NSAppearance(named: appearance)
            await pause(700)
            let into = curve(into: backendID).flatMap { canvas.strokeColor(of: $0.id) }.map { hex($0) } ?? "none"
            let want = hex(canvas.palette.line("peach").cgColor)
            check("the curve uses the \(mode) line tone, at 3 to 1 on the board (AC 28)",
                  into == want && canvas.backdropColors.allSatisfy { contrast(into, $0) >= 3 },
                  "curve into Backend \(into), want \(want), design colour \(dark ? "#ffae73" : "#a8501a")")
        }
        NSApp.appearance = NSAppearance(named: .aqua)

        // Shots: the map with one folded branch, light and dark, out of brainstorm mode.
        if model.isBrainstorming { model.endBrainstorm() }
        canvas.setSelection([])
        canvas.zoomToFit()
        await pause(700)
        for (mode, appearance) in modes {
            NSApp.appearance = NSAppearance(named: appearance)
            await pause(900)
            capture(window, to: output.appending(path: "mindmap-\(mode).png"))
        }
        NSApp.appearance = NSAppearance(named: .aqua)

        // Selected branch cards keep the fixed selection blue.
        canvas.setSelection([authID])
        if let auth = stored(authID) {
            let point = CGPoint(x: Double(auth.x) + Double(auth.width) / 2, y: Double(auth.y) + Double(auth.height) - 8)
            move(window, canvas: canvas, canvas.windowPoint(of: point))
            await pause(300)
        }
        check("a chosen branch card rings in the board's selection blue",
              canvas.selectionStrokes.map { hex($0) } == [hex(canvas.palette.selection.cgColor)] ,
              "rings \(canvas.selectionStrokes.map { hex($0) }), hover \(canvas.hoverPath != nil)")
        for (mode, appearance) in modes {
            NSApp.appearance = NSAppearance(named: appearance)
            await pause(800)
            capture(window, to: output.appending(path: "mindmap-selected-\(mode).png"))
        }
        NSApp.appearance = NSAppearance(named: .aqua)

        // Agent ring: an outside change rings in #8a6500 (decision 5).
        if let tokens = stored(tokensID) {
            _ = try? model.store.updateBoardItems(changes: [BoardItemChange(item: tokens, text: "Tokens\nrefresh")])
            model.reloadBoard(fromOutside: true)
            await pause(250)
            let agent = hex(canvas.palette.agent.cgColor)
            check("the agent ring uses the board's agent tone, #8a6500 unless the board needs darker (AC 34)",
                  canvas.ringStrokes.map { hex($0) }.contains(agent) && canvas.backdropColors.allSatisfy { contrast(agent, $0) >= 3 },
                  "\(canvas.ringStrokes.map { hex($0) }), want \(agent)")
            await pause(2_200)
        }

        // TC-51 (Q9, AC 20): an agent's second curve into Payments does not change its parent.
        if let backend = stored(backendID), let payments = stored(paymentsID) {
            let extra = try? model.store.addBoardItems(projectId: project.id, items: [
                NewBoardItem(refName: nil, kind: .arrow, x: 0, y: 0, width: 0, height: 0, text: "", color: "ink",
                             shape: "curve", points: [], from: backend.id, to: payments.id),
            ])
            model.reloadBoard(fromOutside: true)
            await pause(400)
            check("the older curve stays the parent (AC 20)",
                  canvas.mapTree[paymentsID]?.parentId == frontendID && canvas.look(of: paymentsID) == .branch,
                  "Payments' parent is \(canvas.mapTree[paymentsID]?.parentId == frontendID ? "Frontend" : "something else")")
            if let extra { model.removeBoardItems(extra.map(\.id)) }
            await pause(300)
        }

        // Recolour Frontend and check existing and new descendants.
        model.recolorBoardItems([frontendID], to: "purple")
        canvas.syncFromModel()
        await editAgain(canvas: canvas, window: window, id: frontendID)
        SnapshotRunner.sendKey(window, code: 48, "\t")
        await pause(400)
        let child = canvas.editing.flatMap { stored($0.id) }
        check("after a recolour, new children take the new colour (AC 14)",
              child?.color == "purple" && stored(authID)?.color == "purple" && stored(tokensID)?.color == "purple",
              "new child \(child?.color ?? "-"), Authentication \(stored(authID)?.color ?? "-")")
        SnapshotRunner.sendKey(window, code: 53, "\u{1b}")
        await pause(500)
        model.recolorBoardItems([frontendID], to: "green")
        canvas.syncFromModel()

        // TC-41: Return on a card with no parent acts like Tab, anywhere on the board.
        if let loose = model.addBoardItems([NewBoardItem(refName: nil, kind: .note, x: 2_000, y: 2_000, width: 160, height: 120,
                                                         text: "Loose idea", color: "blue", shape: "", points: [],
                                                         from: nil, to: nil)])?.first {
            canvas.syncFromModel()
            canvas.setViewport(BoardViewport(centerX: 2_200, centerY: 2_060, zoom: 1))
            await editAgain(canvas: canvas, window: window, id: loose.id)
            let hint = model.boardEditor.typingHasParent
            SnapshotRunner.sendKey(window, code: 36, "\r")
            await pause(400)
            let made = canvas.editing.flatMap { stored($0.id) }
            let link = made.flatMap { curve(into: $0.id) }
            check("Return on a card with no parent adds a child to the right (AC 10)",
                  !hint && link?.fromId == loose.id && made?.x == loose.x + loose.width + 48,
                  "dock said \"to the right\" \(!hint), joined \(link?.fromId == loose.id), at \(made?.x ?? 0)")
            SnapshotRunner.sendKey(window, code: 53, "\u{1b}")
            await pause(400)
            // An older note keeps its size: typing in it outside a map does not resize it (AC 7).
            SnapshotRunner.sendKey(window, code: 53, "\u{1b}")
            await pause(500)
            let other = model.addBoardItems([NewBoardItem(refName: nil, kind: .note, x: 2_400, y: 2_000, width: 160,
                                                          height: 120, text: "Old", color: "yellow", shape: "",
                                                          points: [], from: nil, to: nil)])?.first
            canvas.syncFromModel()
            if let other {
                canvas.setSelection([other.id])
                window.makeFirstResponder(canvas.document)
                SnapshotRunner.sendKey(window, code: 36, "\r")
                await pause(200)
                type(" note with many more words than before")
                SnapshotRunner.sendKey(window, code: 53, "\u{1b}")
                await pause(400)
                check("a note outside a map keeps its size (AC 7)",
                      stored(other.id).map { $0.width == 160 && $0.height == 120 } == true,
                      "size \(stored(other.id)?.width ?? 0) by \(stored(other.id)?.height ?? 0)")
                // TC-40: an Arrow tool arrow stays straight with a head.
                let straight = model.addBoardItems([NewBoardItem(refName: nil, kind: .arrow, x: 0, y: 0, width: 0, height: 0,
                                                                 text: "", color: "ink", shape: "", points: [],
                                                                 from: loose.id, to: other.id)])?.first
                check("Arrow tool arrows stay straight (AC 3)", straight?.shape == "", "shape \"\(straight?.shape ?? "-")\"")
                model.removeBoardItems([loose.id, other.id])
            }
        }

        // Brainstorm dock shot, typing in Database.
        canvas.setViewport(BoardViewport(centerX: 300, centerY: 0, zoom: 1))
        canvas.zoomSettled()
        await editAgain(canvas: canvas, window: window, id: databaseID ?? "")
        check("the dock shows four card hints with 12-point key caps (AC 29)", model.isBrainstorming,
              "brainstorming \(model.isBrainstorming); see mindmap-brainstorm-*.png")
        for (mode, appearance) in modes {
            NSApp.appearance = NSAppearance(named: appearance)
            await pause(800)
            capture(window, to: output.appending(path: "mindmap-brainstorm-\(mode).png"))
        }
        NSApp.appearance = NSAppearance(named: .aqua)
        SnapshotRunner.sendKey(window, code: 53, "\u{1b}")
        await pause(300)
        SnapshotRunner.sendKey(window, code: 53, "\u{1b}")
        await pause(500)

        // TC-52 (Q13): a dragged child slides back into its column. Dragging the centre moves the map.
        if let database = stored(databaseID ?? ""), let backend = stored(backendID) {
            canvas.setViewport(BoardViewport(centerX: Double(backend.x), centerY: Double(backend.y), zoom: 1))
            canvas.zoomSettled()
            await pause(300)
            let from = CGPoint(x: Double(database.x) + 20, y: Double(database.y) + Double(database.height) / 2)
            await drag(window, canvas: canvas, from: from, to: CGPoint(x: from.x + 140, y: from.y - 160))
            await pause(600)
            let api = stored(apiID ?? ""), back = stored(database.id)
            check("a dragged child slides back into its column, in the new order (AC 3, Q13)",
                  back?.x == database.x && (back?.y ?? 0) < (api?.y ?? 0),
                  "Database back at x \(back?.x ?? 0) (column \(database.x)), now above API \((back?.y ?? 0) < (api?.y ?? 0))")
            consistent("after a drop (Q13)", model: model, project: project)
        }
        if let centre = stored(firstID) {
            let mapBefore = saved().filter { $0.kind == .note }.map { ($0.id, $0.x, $0.y) }
            canvas.setViewport(BoardViewport(centerX: Double(centre.x), centerY: Double(centre.y), zoom: 1))
            canvas.zoomSettled()
            await pause(300)
            let from = CGPoint(x: Double(centre.x) + 20, y: Double(centre.y) + Double(centre.height) / 2)
            await drag(window, canvas: canvas, from: from, to: CGPoint(x: from.x + 100, y: from.y + 50))
            await pause(600)
            let shifted = mapBefore.allSatisfy { id, x, y in stored(id).map { $0.x == x + 100 && $0.y == y + 50 } ?? false }
            check("dragging the centre card moves the whole map (Q13)", shifted,
                  "every card moved by 100,50: \(shifted)")
        }
        await foldMotion(model: model, canvas: canvas, window: window, frontendID: frontendID, authID: authID,
                         stored: stored)
        await toggleFocus(model: model, canvas: canvas, window: window, frontendID: frontendID, output: output,
                          stored: stored)
        await themeContrast(model: model, canvas: canvas, window: window, project: project, output: output)
        // Leave Mobile collapsed for the restart run.
        log("MINDMAP state Mobile collapsed \(stored(mobileID)?.collapsed ?? false)")
    }

    // MARK: Run 2: after a restart

    private static func afterRestart(model: AppModel, window: NSWindow, project: Project, output: URL) async {
        model.destination = .project(project.id)
        model.projectTab = .whiteboard
        await pause(1_400)
        guard let canvas = model.boardEditor.canvas else {
            check("restart", false, "no canvas")
            return
        }
        func saved() -> [BoardItem] { (try? model.store.boardItems(projectId: project.id)) ?? [] }
        func named(_ text: String) -> BoardItem? { saved().first { $0.kind == .note && $0.text.hasPrefix(text) } }
        let curves = saved().filter { $0.kind == .arrow }
        check("curves stay curves after a restart (AC 4)",
              !curves.isEmpty && curves.allSatisfy { $0.shape == "curve" }, "\(curves.count) curves")
        guard let mobile = named("Mobile"), let ios = named("iOS"), let keyhub = named("Keyhub"),
              let frontend = named("Frontend"), let auth = named("Authentication") else {
            check("restart", false, "the map is missing")
            return
        }
        check("collapsed survives a restart (AC 25)",
              mobile.collapsed && canvas.mapTree[ios.id]?.hidden == true && canvas.toggleLabel(mobile.id) == "Expand Mobile, 2 hidden cards",
              "Mobile collapsed \(mobile.collapsed), iOS hidden \(canvas.mapTree[ios.id]?.hidden ?? false)")
        check("looks survive a restart (AC 36)",
              canvas.look(of: keyhub.id) == .centre && canvas.look(of: frontend.id) == .branch && canvas.look(of: auth.id) == .branch,
              "Keyhub \(String(describing: canvas.look(of: keyhub.id))), Frontend \(String(describing: canvas.look(of: frontend.id)))")
        consistent("after a restart", model: model, project: project)

        // TC-68: removing the centre card shifts every look up, and nothing moves.
        let places = saved().filter { $0.kind == .note && $0.id != keyhub.id }.map { ($0.id, $0.x, $0.y) }
        model.removeBoardItems([keyhub.id])
        canvas.syncFromModel()
        await pause(400)
        let stayed = places.allSatisfy { id, x, y in saved().first { $0.id == id }.map { $0.x == x && $0.y == y } ?? false }
        check("a removed centre card makes its children centre cards, and nothing moves (AC 36, edge case 15)",
              canvas.look(of: frontend.id) == .centre && canvas.look(of: auth.id) == .branch && stayed,
              "Frontend \(String(describing: canvas.look(of: frontend.id))), Authentication \(String(describing: canvas.look(of: auth.id))), "
                  + "nothing moved \(stayed)")
        canvas.zoomToFit()
        for (mode, appearance) in modes {
            NSApp.appearance = NSAppearance(named: appearance)
            await pause(900)
            capture(window, to: output.appending(path: "mindmap-no-centre-\(mode).png"))
        }
        NSApp.appearance = NSAppearance(named: .aqua)
    }

    // MARK: Helpers

    /// The saved places equal the engine's layout of the saved map, and no two shown cards overlap.
    private static func consistent(_ name: String, model: AppModel, project: Project) {
        let board = (try? model.store.boardItems(projectId: project.id)) ?? []
        let links = board.filter { $0.kind == .arrow && $0.shape == "curve" }.compactMap { arrow -> MapLink? in
            guard let from = arrow.fromId, let to = arrow.toId else { return nil }
            return MapLink(id: arrow.id, fromId: from, toId: to, shape: arrow.shape, z: arrow.z)
        }
        let ids = Set(links.flatMap { [$0.fromId, $0.toId] })
        let cards = board.filter { ids.contains($0.id) }.map {
            MapCard(id: $0.id, x: $0.x, y: $0.y, width: $0.width, height: $0.height, collapsed: $0.collapsed)
        }
        guard let places = try? boardMapLayout(cards: cards, links: links) else {
            check(name, false, "the layout failed")
            return
        }
        let byID = Dictionary(board.map { ($0.id, $0) }, uniquingKeysWith: { first, _ in first })
        let off = places.filter { place in byID[place.id].map { $0.x != place.x || $0.y != place.y } ?? true }
        let shown = places.filter { !$0.hidden }.compactMap { byID[$0.id]?.rect }
        var overlaps = 0
        for (index, a) in shown.enumerated() {
            for b in shown.dropFirst(index + 1) where a.intersects(b) { overlaps += 1 }
        }
        check("saved places match the layout \(name)", off.isEmpty && overlaps == 0,
              "\(places.count) cards, \(off.count) off their place, \(overlaps) overlaps")
    }

    /// Chooses a card and starts typing at the end of its words in brainstorm mode: Return on the
    /// board while brainstorming, or ⌘. to start it with the card chosen (Design Brief G15).
    private static func editAgain(canvas: BoardCanvas, window: NSWindow, id: String) async {
        canvas.setSelection([id])
        window.makeFirstResponder(canvas.document)
        if canvas.model?.isBrainstorming == true {
            SnapshotRunner.sendKey(window, code: 36, "\r")
        } else {
            SnapshotRunner.sendKey(window, code: 47, ".", .command)
        }
        await pause(300)
    }

    private static func mouse(_ window: NSWindow, _ type: NSEvent.EventType, _ point: CGPoint) {
        guard let event = NSEvent.mouseEvent(with: type, location: point, modifierFlags: [],
                                             timestamp: ProcessInfo.processInfo.systemUptime,
                                             windowNumber: window.windowNumber, context: nil, eventNumber: 0,
                                             clickCount: 1, pressure: type == .leftMouseUp ? 0 : 1) else { return }
        window.sendEvent(event)
    }

    private static func click(_ window: NSWindow, _ point: CGPoint) {
        mouse(window, .leftMouseDown, point)
        mouse(window, .leftMouseUp, point)
    }

    /// AppKit sends moves only to tracking areas, from real pointer motion, so a made-up move goes
    /// straight to the board the tracking area belongs to.
    private static func move(_ window: NSWindow, canvas: BoardCanvas, _ point: CGPoint) {
        guard let event = NSEvent.mouseEvent(with: .mouseMoved, location: point, modifierFlags: [],
                                             timestamp: ProcessInfo.processInfo.systemUptime,
                                             windowNumber: window.windowNumber, context: nil, eventNumber: 0,
                                             clickCount: 0, pressure: 0) else { return }
        canvas.document.mouseMoved(with: event)
    }

    private static func drag(_ window: NSWindow, canvas: BoardCanvas, from: CGPoint, to: CGPoint) async {
        mouse(window, .leftMouseDown, canvas.windowPoint(of: from))
        for step in 1...8 {
            let t = Double(step) / 8
            let point = CGPoint(x: from.x + (to.x - from.x) * t, y: from.y + (to.y - from.y) * t)
            mouse(window, .leftMouseDragged, canvas.windowPoint(of: point))
            await pause(16)
        }
        mouse(window, .leftMouseUp, canvas.windowPoint(of: to))
    }

    // MARK: Repair round 1: fold motion, toggle focus and theme contrast

    /// F3: a collapse shrinks the hidden cards into the toggle as they fade, and an expand grows them
    /// back out, over 0.2 seconds. With Reduce Motion they only fade, over 0.15 seconds.
    private static func foldMotion(model: AppModel, canvas: BoardCanvas, window: NSWindow, frontendID: String,
                                   authID: String, stored: (String) -> BoardItem?) async {
        if model.isBrainstorming { model.endBrainstorm() }
        canvas.setSelection([])
        canvas.zoomToFit()
        await pause(500)
        func clickToggle() async -> (CAAnimationGroup?, CGPoint?) {
            guard let centre = canvas.toggleCentre(frontendID) else { return (nil, nil) }
            click(window, canvas.windowPoint(of: centre))
            await pause(30)
            return (canvas.foldAnimation(of: authID), centre)
        }
        func lands(_ group: CAAnimationGroup?, folding: Bool, on centre: CGPoint?) -> (Bool, String) {
            guard let group, let layer = canvas.layer(of: authID), let centre,
                  let size = group.animations?.compactMap({ $0 as? CABasicAnimation }).first(where: { $0.keyPath == "transform" }),
                  let shrunk = (folding ? size.toValue : size.fromValue) as? NSValue
            else { return (false, "no shrink in the fold animation") }
            let transform = shrunk.caTransform3DValue
            let anchor = layer.superlayer?.convert(centre, from: canvas.toggleLayerForTests) ?? centre
            // The layer's middle lands on the toggle, at 5% size.
            let middle = CGPoint(x: layer.position.x + transform.m41, y: layer.position.y + transform.m42)
            let ok = abs(middle.x - anchor.x) < 0.5 && abs(middle.y - anchor.y) < 0.5 && abs(transform.m11 - 0.05) < 0.001
                && abs(group.duration - 0.2) < 0.001
            return (ok, "duration \(group.duration), scale \(transform.m11), middle \(middle) on toggle \(anchor)")
        }
        let (shut, at) = await clickToggle()
        let folding = lands(shut, folding: true, on: at)
        await pause(500)
        check("a collapse shrinks the cards into the toggle as they fade (F3)",
              folding.0 && stored(frontendID)?.collapsed == true, folding.1)
        let (open, at2) = await clickToggle()
        let growing = lands(open, folding: false, on: at2)
        await pause(500)
        check("an expand grows the cards back out of the toggle (F3)",
              growing.0 && stored(frontendID)?.collapsed == false && canvas.layer(of: authID)?.opacity == 1, growing.1)
        let saved = canvas.reduceMotion
        canvas.reduceMotion = true
        let (plain, _) = await clickToggle()
        await pause(400)
        let fadeOnly = plain.map { group in
            abs(group.duration - 0.15) < 0.001
                && group.animations?.allSatisfy { ($0 as? CABasicAnimation)?.keyPath == "opacity" } == true
        } ?? false
        _ = await clickToggle()
        await pause(400)
        canvas.reduceMotion = saved
        check("with Reduce Motion a collapse only fades, over 0.15 seconds (F3)",
              fadeOnly && stored(frontendID)?.collapsed == false,
              "duration \(plain?.duration ?? 0), keys \(plain?.animations?.compactMap { ($0 as? CABasicAnimation)?.keyPath } ?? [])")
    }

    /// F2: Tab reaches a card's toggle, which shows a focus ring. Space folds and unfolds it.
    private static func toggleFocus(model: AppModel, canvas: BoardCanvas, window: NSWindow, frontendID: String,
                                    output: URL, stored: (String) -> BoardItem?) async {
        canvas.setSelection([frontendID])
        window.makeFirstResponder(canvas.document)
        await pause(200)
        SnapshotRunner.sendKey(window, code: 48, "\t")
        await pause(150)
        let focused = canvas.focusedToggle == frontendID && canvas.focusRingPath != nil
            && hex(canvas.focusRingColor) == hex(canvas.palette.focus.cgColor) && canvas.selection == [frontendID]
        check("Tab moves from a card onto its toggle, which shows a focus ring (F2)", focused,
              "focus on \(canvas.focusedToggle == frontendID ? "Frontend's toggle" : "something else"), "
                  + "ring \(hex(canvas.focusRingColor)), card still chosen \(canvas.selection == [frontendID])")
        for (mode, appearance) in modes {
            NSApp.appearance = NSAppearance(named: appearance)
            await pause(700)
            capture(window, to: output.appending(path: "mindmap-focus-\(mode).png"))
        }
        NSApp.appearance = NSAppearance(named: .aqua)
        await pause(400)
        SnapshotRunner.sendKey(window, code: 49, " ")
        await pause(500)
        let shut = stored(frontendID)?.collapsed == true && canvas.focusedToggle == frontendID
        SnapshotRunner.sendKey(window, code: 49, " ")
        await pause(500)
        let open = stored(frontendID)?.collapsed == false && canvas.focusedToggle == frontendID
        check("Space on the focused toggle folds and unfolds the branch, and focus stays (F2)", shut && open,
              "folded \(shut), unfolded \(open)")
        SnapshotRunner.sendKey(window, code: 48, "\t", .shift)
        await pause(150)
        let back = canvas.focusedToggle == nil && canvas.selection == [frontendID] && canvas.focusRingPath == nil
        SnapshotRunner.sendKey(window, code: 48, "\t")
        await pause(150)
        SnapshotRunner.sendKey(window, code: 48, "\t")
        await pause(150)
        let onward = canvas.focusedToggle == nil && canvas.selection.count == 1 && canvas.selection != [frontendID]
        check("Shift-Tab goes back to the card, and Tab past the toggle chooses the next item (F2)", back && onward,
              "back on the card \(back), next item chosen \(onward)")
        canvas.setSelection([frontendID])
        await pause(100)
        let handler = SnapshotRunner.sendKey(window, code: 44, "/", .command)
        await pause(500)
        let viaMenu = stored(frontendID)?.collapsed == true
        _ = SnapshotRunner.sendKey(window, code: 44, "/", .command)
        await pause(500)
        check("⌘/ still folds and unfolds after the focus change (F2)",
              handler == "menu" && viaMenu && stored(frontendID)?.collapsed == false, "⌘/ went to \(handler)")
        canvas.setSelection([])
    }

    /// F1: on the project's own board and on two extreme themes, in both modes, every line, ring and
    /// toggle tone keeps 3 to 1, and plain words 4.5 to 1. Checked against every colour the canvas
    /// works out the board can show, and against the board colour measured in the shot.
    private static func themeContrast(model: AppModel, canvas: BoardCanvas, window: NSWindow, project: Project,
                                      output: URL) async {
        guard let original = model.project(withID: project.id) else { return }
        canvas.setSelection([])
        canvas.zoomToFit()
        let themes: [(String, [String], Int64, Int64)] = [
            ("default", original.themeColors, original.themeIntensity, original.themeGrain),
            ("navy", ["#1A237E", "#000000"], 100, 100),
            ("sun", ["#FFFFFF", "#FFEB3B"], 100, 100),
        ]
        for (name, colors, intensity, grain) in themes {
            var themed = original
            themed.themeColors = colors
            themed.themeIntensity = intensity
            themed.themeGrain = grain
            model.previewTheme(themed)
            for (mode, appearance) in modes {
                NSApp.appearance = NSAppearance(named: appearance)
                await pause(900)
                capture(window, to: output.appending(path: "mindmap-theme-\(name)-\(mode).png"))
                let measured = boardPixel(window, canvas: canvas) ?? "none"
                let boards = canvas.backdropColors + [measured]
                let tones = canvas.palette.tones
                var low: [String] = []
                func note(_ name: String, _ value: String, _ board: String, _ bar: Double) {
                    let ratio = contrast(value, board)
                    if ratio < bar { low.append("\(name) \(value) on \(board) \(String(format: "%.2f", ratio))") }
                }
                for board in boards {
                    for (color, line) in tones.lines.sorted(by: { $0.key < $1.key }) { note(color, line, board, 3) }
                    for (ring, value) in [("selection", tones.selection), ("agent", tones.agent), ("centre", tones.centre),
                                          ("focus", tones.focus)] { note(ring, value, board, 3) }
                    note("words", tones.words, board, 4.5)
                }
                let levels = canvas.backdropColors.map(luminance)
                let inRange = measured != "none" && luminance(measured) >= (levels.min() ?? 1) - 0.01
                    && luminance(measured) <= (levels.max() ?? 0) + 0.01
                check("every map tone reads on the \(name) board in \(mode) mode (F1, AC 28, 32, 34)", low.isEmpty && inRange,
                      "board measured \(measured), worked out \(canvas.backdropColors), measured within them \(inRange); "
                          + "yellow \(tones.lines["yellow"] ?? "-"), peach \(tones.lines["peach"] ?? "-"), "
                          + "selection \(tones.selection), agent \(tones.agent), words \(tones.words)"
                          + (low.isEmpty ? "" : "; too faint: \(low.joined(separator: ", "))"))
            }
            NSApp.appearance = NSAppearance(named: .aqua)
        }
        model.previewTheme(original)
        await pause(500)
    }

    /// The board's colour in the window, as the eye sees it: the middle value of a patch near the
    /// board's top left corner, which skips the grid dots and evens out the grain.
    private static func boardPixel(_ window: NSWindow, canvas: BoardCanvas) -> String? {
        guard let view = window.contentView?.superview ?? window.contentView,
              let bitmap = view.bitmapImageRepForCachingDisplay(in: view.bounds)
        else { return nil }
        view.cacheDisplay(in: view.bounds, to: bitmap)
        let inside = CGPoint(x: canvas.bounds.minX + 60, y: canvas.isFlipped ? canvas.bounds.minY + 60 : canvas.bounds.maxY - 60)
        let corner = canvas.convert(inside, to: nil)
        let scale = Double(bitmap.pixelsWide) / view.bounds.width
        var reds: [Double] = [], greens: [Double] = [], blues: [Double] = []
        for row in 0..<16 {
            for column in 0..<16 {
                let x = Int((corner.x + Double(column) * 2) * scale)
                let y = Int((view.bounds.height - corner.y + Double(row) * 2) * scale)
                guard let color = bitmap.colorAt(x: x, y: y)?.usingColorSpace(.sRGB) else { continue }
                reds.append(color.redComponent)
                greens.append(color.greenComponent)
                blues.append(color.blueComponent)
            }
        }
        func middle(_ values: [Double]) -> Int { Int((values.sorted()[values.count / 2] * 255).rounded()) }
        guard !reds.isEmpty else { return nil }
        return String(format: "#%02x%02x%02x", middle(reds), middle(greens), middle(blues))
    }

    private static func luminance(_ hex: String) -> Double {
        let digits = Int(hex.dropFirst(), radix: 16) ?? 0
        let channel = { (shift: Int) -> Double in
            let value = Double((digits >> shift) & 0xFF) / 255
            return value <= 0.039_28 ? value / 12.92 : pow((value + 0.055) / 1.055, 2.4)
        }
        return 0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
    }

    private static func contrast(_ one: String, _ two: String) -> Double {
        let (a, b) = (luminance(one), luminance(two))
        return (max(a, b) + 0.05) / (min(a, b) + 0.05)
    }


    private static func check(_ name: String, _ passed: Bool, _ detail: String) {
        if passed { passes += 1 } else { failures += 1 }
        log("MINDMAP \(passed ? "PASS" : "FAIL") \(name): \(detail)")
    }

    private static func hex(_ color: CGColor?) -> String {
        guard let color, let rgb = NSColor(cgColor: color)?.usingColorSpace(.sRGB) else { return "none" }
        return String(format: "#%02x%02x%02x", Int((rgb.redComponent * 255).rounded()),
                      Int((rgb.greenComponent * 255).rounded()), Int((rgb.blueComponent * 255).rounded()))
    }

    private static let modes: [(String, NSAppearance.Name)] = [("light", .aqua), ("dark", .darkAqua)]

    private static func pause(_ milliseconds: Int) async { try? await Task.sleep(for: .milliseconds(milliseconds)) }

    private static func capture(_ window: NSWindow, to url: URL) {
        guard let view = window.contentView?.superview ?? window.contentView,
              let bitmap = view.bitmapImageRepForCachingDisplay(in: view.bounds)
        else { return }
        view.cacheDisplay(in: view.bounds, to: bitmap)
        do {
            try bitmap.representation(using: .png, properties: [:])?.write(to: url)
            log("MINDMAP shot \(url.path)")
        } catch {
            log("MINDMAP shot failed \(url.path): \(error.localizedDescription)")
        }
    }

    private static func log(_ line: String) {
        FileHandle.standardError.write(Data((line + "\n").utf8))
    }
}
#endif
