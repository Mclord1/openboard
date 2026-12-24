#if TEST_TOOLS
// Only in builds with test tools (./build.sh); shipped builds (--dmg) leave it out.
import AppKit
import OpenBoardCore

/// With `APP_SNAPSHOT=<folder>`, photographs every page in light and dark mode, then quits.
enum SnapshotRunner {
    static func runIfRequested(model: AppModel) async {
        guard let folder = ProcessInfo.processInfo.environment["APP_SNAPSHOT"] else { return }
        guard let store = ProcessInfo.processInfo.environment["APP_STORE"], Launch.isTemporary(store) else {
            log("SNAPSHOT refused: set APP_STORE to a path in /tmp")
            exit(1)
        }
        let output = URL(fileURLWithPath: folder, isDirectory: true)
        try? FileManager.default.createDirectory(at: output, withIntermediateDirectories: true)

        NSApp.activate()
        try? await Task.sleep(for: .milliseconds(800))
        guard let window = NSApp.windows.first(where: { $0.isVisible && $0.canBecomeMain }) else {
            log("SNAPSHOT no window")
            exit(1)
        }
        window.setContentSize(NSSize(width: 1500, height: 900))
        // Liquid Glass doesn't show in a cached window image, so the shots use solid cards.
        model.defaults.set(CardStyle.solid.rawValue, forKey: SettingKey.cardStyle)
        window.makeKeyAndOrderFront(nil)

        try? await Task.sleep(for: .milliseconds(300))
        logLights(window, "at launch")
        var pages = [SnapshotPage(name: "home", destination: .home)]
        if let project = model.projects.first {
            let destination = Destination.project(project.id)
            pages += [
                SnapshotPage(name: "overview", destination: destination, tab: .overview),
                SnapshotPage(name: "kanban", destination: destination),
                SnapshotPage(name: "kanban-inspector", destination: destination, selectsTask: true),
                SnapshotPage(name: "kanban-dragging", destination: destination, dragsTask: true),
                SnapshotPage(name: "kanban-filtered", destination: destination, priorities: [.urgent, .high]),
                SnapshotPage(name: "list", destination: destination, layout: .list),
                SnapshotPage(name: "labels", destination: destination, tab: .labels),
                SnapshotPage(name: "modules", destination: destination, tab: .modules),
                SnapshotPage(name: "search", destination: destination, searches: true),
                SnapshotPage(name: "whiteboard", destination: destination, tab: .whiteboard),
            ]
        }
        if model.projects.count > 1 {
            pages.append(SnapshotPage(name: "whiteboard-empty", destination: .project(model.projects[1].id), tab: .whiteboard))
        }

        for page in pages {
            for (mode, appearance) in modes {
                NSApp.appearance = NSAppearance(named: appearance)
                model.defaults.set(page.layout.rawValue, forKey: SettingKey.workLayout)
                model.destination = page.destination
                model.projectTab = page.tab
                model.priorityFilter = page.priorities
                model.isSearching = page.searches
                model.selectedTaskID = page.selectsTask ? firstInProgressTask(in: model)?.id : nil
                model.dragging = page.dragsTask ? sampleDrag(in: model) : nil
                try? await Task.sleep(for: .milliseconds(800))
                capture(window, to: output.appending(path: "\(page.name)-\(mode).png"))
            }
        }
        // Switching light and dark makes AppKit lay out the title bar again; the lights must stay put.
        logLights(window, "after light and dark")
        model.clearFilters()
        model.isSearching = false
        model.dragging = nil
        await captureSwipe(model: model, window: window, output: output)
        await checkNewProject(model: model, window: window, output: output)
        await checkSearch(model: model, window: window, output: output)
        model.defaults.set(WorkLayout.kanban.rawValue, forKey: SettingKey.workLayout)
        await checkDrops(model: model, window: window, output: output)
        await checkShortcuts(model: model, window: window)
        await checkProjectMenu(model: model, window: window, output: output)
        await checkOneAtATime(model: model, window: window)
        await checkProjectList(model: model, window: window, output: output)
        await checkReturnCreates(model: model, window: window)
        await captureLivePreview(model: model, window: window, output: output)
        await checkOpenInSheet(model: model, window: window, output: output)
        await checkWhiteboard(model: model, window: window, output: output)
        await checkBrainstormAndTidyUp(model: model, window: window, output: output)

        if let project = model.projects.first {
            model.destination = .project(project.id)
            model.projectTab = .workItems
            await captureSheets(window: window, output: output) {
                model.beginNewTask()
            } dismiss: {
                model.taskDraft = nil
            } name: { "new-work-item-\($0)" }
            await captureSheets(window: window, output: output) {
                model.projectBeingEdited = project
            } dismiss: {
                model.projectBeingEdited = nil
            } name: { "project-settings-\($0)" }
        }

        let settingsItem = NSApp.mainMenu?.items.first?.submenu?.items.first { $0.keyEquivalent == "," }
        if let settingsItem, let action = settingsItem.action {
            NSApp.sendAction(action, to: settingsItem.target, from: settingsItem)
        }
        try? await Task.sleep(for: .milliseconds(900))
        if let settings = NSApp.windows.first(where: { $0 !== window && $0.isVisible && $0.canBecomeKey }) {
            for (mode, appearance) in modes {
                NSApp.appearance = NSAppearance(named: appearance)
                for tab in SettingsTab.allCases {
                    model.defaults.set(tab.rawValue, forKey: SettingKey.settingsTab)
                    try? await Task.sleep(for: .milliseconds(600))
                    capture(settings, to: output.appending(path: "settings-\(tab.rawValue)-\(mode).png"))
                }
            }
        } else {
            log("SNAPSHOT no settings window")
        }
        log("SNAPSHOT done \(output.path)")
        exit(0)
    }

    /// ⌘P opens the list of all projects; typing filters it and Return slides to the match. Logs
    /// `PROJECTLIST` lines and saves `project-list-light/dark.png`.
    private static func checkProjectList(model: AppModel, window: NSWindow, output: URL) async {
        guard let last = model.projects.last else { return }
        press("p", [.command])
        try? await Task.sleep(for: .milliseconds(900))
        let popover = NSApp.windows.first { "\(type(of: $0))".contains("Popover") && $0.isVisible }
        log("PROJECTLIST ⌘P -> open \(model.isShowingProjectList), popover on screen \(popover != nil)")
        if let popover {
            for (mode, appearance) in modes {
                NSApp.appearance = NSAppearance(named: appearance)
                try? await Task.sleep(for: .milliseconds(400))
                capture(popover, to: output.appending(path: "project-list-\(mode).png"))
            }
            NSApp.appearance = NSAppearance(named: .aqua)
            if let editor = popover.firstResponder as? NSTextView {
                editor.insertText(last.name, replacementRange: editor.selectedRange())
                try? await Task.sleep(for: .milliseconds(300))
                editor.doCommand(by: #selector(NSResponder.insertNewline(_:)))
            }
        }
        try? await Task.sleep(for: .milliseconds(1000))
        log("PROJECTLIST typed '\(last.name)', Return -> list open \(model.isShowingProjectList), sidebar on \(model.spaceProject?.name ?? "-")")
        model.isShowingProjectList = false
        if let first = model.projects.first { model.pager.show(first.id, model: model) }
        try? await Task.sleep(for: .milliseconds(800))
    }

    /// Opening one thing over the window closes the other: ⌘K and ⌘N swap, and a sheet gives way to
    /// another sheet. Logs `MODAL` lines with what's open, in the model and on screen.
    private static func checkOneAtATime(model: AppModel, window: NSWindow) async {
        if let project = model.projects.first {
            model.destination = .project(project.id)
            model.projectTab = .workItems
        }
        func state(_ step: String) {
            let open = [
                model.isSearching ? "search" : nil,
                model.taskDraft != nil ? "new work item" : nil,
                model.isManagingProjects ? "manage projects" : nil,
            ].compactMap(\.self)
            // The sheets differ in width (New work item is 640 points), which tells which one is up.
            let sheet = window.attachedSheet.map { "\(Int($0.frame.width)) wide" } ?? "none"
            log("MODAL \(step) -> open \(open), sheet on screen: \(sheet)")
        }
        let steps: [(String, String, NSEvent.ModifierFlags)] = [
            ("⌘K", "k", [.command]),
            ("then ⌘N", "n", [.command]),
            ("then ⌘K", "k", [.command]),
            ("then ⌥⌘P", "p", [.command, .option]),
            ("then ⌘N", "n", [.command]),
            ("then ⌥⌘P", "p", [.command, .option]),
        ]
        for (step, key, modifiers) in steps {
            press(key, modifiers)
            try? await Task.sleep(for: .milliseconds(900))
            state(step)
        }
        model.isManagingProjects = false
        model.taskDraft = nil
        model.isSearching = false
        try? await Task.sleep(for: .milliseconds(600))
    }

    /// The task panel's notes with the caret on one line: that line shows its Markdown, the others
    /// show formatted. Logs a `MARKDOWN` line and saves `notes-editing-light/dark.png`.
    private static func captureLivePreview(model: AppModel, window: NSWindow, output: URL) async {
        guard let project = model.projects.first,
              let task = model.tasks(forProject: project.id).first(where: { $0.notes.contains("Pick a photo") }),
              let shortTask = model.tasks(forProject: project.id).first(where: { $0.id != task.id && $0.notes.isEmpty })
        else { return }
        var longTask = task
        longTask.notes += String(repeating: "\n\n**More details:** A long note should wrap within the task panel.", count: 16)
        model.createLabel(named: "A long label that must fit inside the task panel", color: "blue", in: project)
        let labelIDs = model.labels(forProject: project.id).map(\.id)
        guard model.attempt({ try model.store.setTaskLabels(taskId: task.id, labelIds: labelIDs) }) != nil else {
            log("MARKDOWN could not set test labels")
            return
        }
        model.save(longTask)
        model.destination = .project(project.id)
        model.projectTab = .workItems
        model.selectedTaskID = shortTask.id
        try? await Task.sleep(for: .milliseconds(400))
        model.selectedTaskID = task.id
        try? await Task.sleep(for: .milliseconds(900))
        func editors(in view: NSView) -> [MarkdownTextView] {
            (view as? MarkdownTextView).map { [$0] } ?? view.subviews.flatMap(editors(in:))
        }
        // The panel's notes: the editor holding the task's notes.
        guard let content = window.contentView,
              let notes = editors(in: content).first(where: { $0.string == longTask.notes })
        else {
            log("MARKDOWN no notes editor")
            return
        }
        window.makeFirstResponder(notes)
        let line = (notes.string as NSString).range(of: "Pick a photo")
        notes.setSelectedRange(NSRange(location: NSMaxRange(line), length: 0))
        try? await Task.sleep(for: .milliseconds(400))
        let hidden = notes.textStorage.map { storage in
            (0..<storage.length).filter { storage.attribute(.markdownHidden, at: $0, effectiveRange: nil) != nil }.count
        } ?? 0
        log("MARKDOWN caret on 'Pick a photo' -> focused \(notes.isFocused), \((notes.string as NSString).length) characters, hidden elsewhere \(hidden), editors \(editors(in: content).count)")
        // ```java``` on one line reads as inline code: backticks hidden, the word in code type.
        let sample = NSTextStorage(string: "```java```")
        MarkdownStyler.style(sample, active: nil)
        let hiddenTicks = (0..<sample.length).filter { sample.attribute(.markdownHidden, at: $0, effectiveRange: nil) != nil }.count
        let wordFont = sample.attribute(.font, at: 3, effectiveRange: nil) as? NSFont
        log("MARKDOWN ```java``` -> hidden backticks \(hiddenTicks), word in code type \(wordFont?.isFixedPitch == true)")
        for (mode, appearance) in modes {
            NSApp.appearance = NSAppearance(named: appearance)
            try? await Task.sleep(for: .milliseconds(500))
            capture(window, to: output.appending(path: "notes-editing-\(mode).png"))
        }
        if let scroll = notes.enclosingScrollView, let container = notes.textContainer,
           let layout = notes.layoutManager {
            let fits = scroll.contentSize.height >= layout.usedRect(for: container).height
            log("MARKDOWN long notes fit editor \(fits), width \(Int(scroll.contentSize.width))")
        }
        let windowSize = window.contentLayoutRect.size
        window.setContentSize(NSSize(width: 1100, height: windowSize.height))
        try? await Task.sleep(for: .milliseconds(400))
        if let scroll = notes.enclosingScrollView {
            log("MARKDOWN narrow window editor width \(Int(scroll.contentSize.width))")
        }
        window.setContentSize(windowSize)
        NSApp.appearance = NSAppearance(named: .aqua)
        window.makeFirstResponder(nil)
        model.selectedTaskID = shortTask.id
        try? await Task.sleep(for: .milliseconds(400))
        log("MARKDOWN switched back to short notes \(notes.string == shortTask.notes)")
        model.selectedTaskID = nil
        try? await Task.sleep(for: .milliseconds(400))
    }

    /// Opens a work item in the large sheet, adds to its title, and saves with Return. Logs an `EDIT`
    /// line and saves `edit-work-item-light/dark.png`.
    private static func checkOpenInSheet(model: AppModel, window: NSWindow, output: URL) async {
        guard let project = model.projects.first,
              let task = model.tasks(forProject: project.id).first(where: { $0.notes.contains("Pick a photo") })
        else { return }
        model.destination = .project(project.id)
        model.projectTab = .workItems
        model.selectedTaskID = task.id
        try? await Task.sleep(for: .milliseconds(500))
        press("o", [.command])
        try? await Task.sleep(for: .milliseconds(900))
        guard let sheet = window.attachedSheet else {
            log("EDIT no sheet")
            return
        }
        for (mode, appearance) in modes {
            NSApp.appearance = NSAppearance(named: appearance)
            try? await Task.sleep(for: .milliseconds(500))
            capture(sheet, to: output.appending(path: "edit-work-item-\(mode).png"))
        }
        NSApp.appearance = NSAppearance(named: .aqua)
        func key(_ characters: String, code: UInt16 = 0) {
            for type in [NSEvent.EventType.keyDown, .keyUp] {
                if let event = NSEvent.keyEvent(
                    with: type, location: .zero, modifierFlags: [], timestamp: ProcessInfo.processInfo.systemUptime,
                    windowNumber: sheet.windowNumber, context: nil, characters: characters,
                    charactersIgnoringModifiers: characters, isARepeat: false, keyCode: code
                ) { sheet.sendEvent(event) }
            }
        }
        // The title is focused with its text selected: move to the end, then type.
        key(String(UnicodeScalar(NSDownArrowFunctionKey)!), code: 125)
        for character in " now" { key(String(character)) }
        key("\r", code: 36)
        try? await Task.sleep(for: .milliseconds(900))
        let saved = model.tasks.first { $0.id == task.id }?.title ?? ""
        log("EDIT ⌘O, typed, Return -> title '\(saved)', sheet open \(window.attachedSheet != nil)")
        model.selectedTaskID = nil
        try? await Task.sleep(for: .milliseconds(400))
    }

    /// Types a title into the New work item sheet and presses Return: the work item is created and
    /// the sheet closes. Logs a `CREATE` line.
    private static func checkReturnCreates(model: AppModel, window: NSWindow) async {
        model.beginNewTask()
        try? await Task.sleep(for: .milliseconds(900))
        guard let sheet = window.attachedSheet else {
            log("CREATE no sheet")
            return
        }
        let title = "Typed in the sheet"
        func key(_ characters: String, code: UInt16 = 0) {
            for type in [NSEvent.EventType.keyDown, .keyUp] {
                if let event = NSEvent.keyEvent(
                    with: type, location: .zero, modifierFlags: [], timestamp: ProcessInfo.processInfo.systemUptime,
                    windowNumber: sheet.windowNumber, context: nil, characters: characters,
                    charactersIgnoringModifiers: characters, isARepeat: false, keyCode: code
                ) { sheet.sendEvent(event) }
            }
        }
        for character in title { key(String(character)) }
        key("\r", code: 36)
        try? await Task.sleep(for: .milliseconds(900))
        let created = model.tasks.contains { $0.title == title }
        log("CREATE Return in the title -> created \(created), sheet open \(window.attachedSheet != nil)")
        if let task = model.tasks.first(where: { $0.title == title }) {
            model.taskPendingDeletion = nil
            model.deleteTask(task)
        }
        model.taskDraft = nil
        try? await Task.sleep(for: .milliseconds(400))
    }

    /// Opens ⌘K the way the menu does, logs what holds the keyboard, then searches a few queries.
    private static func checkSearch(model: AppModel, window: NSWindow, output: URL) async {
        NSApp.appearance = NSAppearance(named: .aqua)
        model.destination = .home
        try? await Task.sleep(for: .milliseconds(400))
        press("k", [.command])
        try? await Task.sleep(for: .milliseconds(600))
        log("SEARCH open: \(model.isSearching), first responder: \(window.firstResponder.map { "\(type(of: $0))" } ?? "none")")
        for (index, query) in ["about", "READ-3", "page about", "movers", "sprint", "launch content"].enumerated() {
            model.searchQuery = query
            try? await Task.sleep(for: .milliseconds(400))
            let found = model.searchAll(query)
            log("SEARCH '\(query)': projects \(found.projects.map(\.name)), tasks \(found.tasks.map { "\(model.identifier(of: $0)) \($0.title)" }), modules \(found.modules.map(\.name))")
            capture(window, to: output.appending(path: "search-\(index)-light.png"))
        }
        NSApp.appearance = NSAppearance(named: .darkAqua)
        model.searchQuery = "page"
        try? await Task.sleep(for: .milliseconds(500))
        capture(window, to: output.appending(path: "search-results-dark.png"))
        NSApp.appearance = NSAppearance(named: .aqua)
        model.isSearching = false
        try? await Task.sleep(for: .milliseconds(300))
    }

    /// Presses the navigation shortcuts through the main menu and logs what each one changed.
    private static func checkShortcuts(model: AppModel, window: NSWindow) async {
        guard model.projects.count > 2 else { return }
        model.destination = .project(model.projects[0].id)
        try? await Task.sleep(for: .milliseconds(500))
        let right = String(UnicodeScalar(UInt16(NSRightArrowFunctionKey)).map(Character.init) ?? " ")
        let left = String(UnicodeScalar(UInt16(NSLeftArrowFunctionKey)).map(Character.init) ?? " ")
        let name = { model.spaceProject?.name ?? "-" }
        press(right, [.command, .option], keyCode: 124)
        try? await Task.sleep(for: .milliseconds(800))
        log("SHORTCUT next project -> \(name())")
        press(left, [.command, .option], keyCode: 123)
        try? await Task.sleep(for: .milliseconds(800))
        log("SHORTCUT previous project -> \(name())")
        press("3", [.control])
        try? await Task.sleep(for: .milliseconds(800))
        log("SHORTCUT ⌃3 -> \(name())")
        press("n", [.command])
        try? await Task.sleep(for: .milliseconds(500))
        log("SHORTCUT new work item -> sheet \(model.taskDraft != nil)")
        model.taskDraft = nil
        try? await Task.sleep(for: .milliseconds(500))
        let before = sidebarWidth(model)
        press("s", [.command])
        try? await Task.sleep(for: .milliseconds(800))
        log("SHORTCUT toggle sidebar -> sidebar width \(before) -> \(sidebarWidth(model))")
        press("s", [.command])
        try? await Task.sleep(for: .milliseconds(800))
        log("SHORTCUT toggle sidebar again -> \(sidebarWidth(model))")
        model.destination = .home
        try? await Task.sleep(for: .milliseconds(500))
        model.destination = .project(model.projects[0].id)
        model.projectTab = .workItems
        try? await Task.sleep(for: .milliseconds(500))
        press("1", [.command])
        try? await Task.sleep(for: .milliseconds(400))
        log("SHORTCUT ⌘1 after Home -> \(model.projectTab)")
        model.selectedTaskID = model.tasks.first { $0.status == .todo }?.id
        try? await Task.sleep(for: .milliseconds(400))
        press("]", [.command])
        try? await Task.sleep(for: .milliseconds(400))
        log("SHORTCUT ⌘] with a task selected -> \(model.selectedTask.map { "\($0.status)" } ?? "-")")
        model.selectedTaskID = nil
    }

    /// Rename in place, the icon popover, and Manage Projects with an archived project, through the
    /// Project menu's shortcuts.
    private static func checkProjectMenu(model: AppModel, window: NSWindow, output: URL) async {
        guard model.projects.count > 2 else { return }
        NSApp.appearance = NSAppearance(named: .aqua)
        let first = model.projects[0]
        model.destination = .project(first.id)
        try? await Task.sleep(for: .milliseconds(600))
        press("r", [.control, .command])
        try? await Task.sleep(for: .milliseconds(500))
        log("PROJECTMENU ⌃⌘R -> renaming \(model.renamingProjectID == first.id)")
        capture(window, to: output.appending(path: "project-rename-light.png"))
        model.renamingProjectID = nil
        try? await Task.sleep(for: .milliseconds(300))
        press("i", [.control, .command])
        try? await Task.sleep(for: .milliseconds(700))
        log("PROJECTMENU ⌃⌘I -> icon popover \(model.iconEditorProjectID == first.id)")
        if let popover = NSApp.windows.first(where: { "\(type(of: $0))".contains("Popover") && $0.isVisible }) {
            capture(popover, to: output.appending(path: "project-icon-light.png"))
        }
        model.iconEditorProjectID = nil
        try? await Task.sleep(for: .milliseconds(400))

        let archived = model.projects[2]
        model.archiveProject(archived)
        try? await Task.sleep(for: .milliseconds(300))
        press("p", [.option, .command])
        try? await Task.sleep(for: .milliseconds(900))
        log("PROJECTMENU ⌥⌘P -> manage \(model.isManagingProjects), sidebar \(model.projects.map(\.name)), archived \(model.allProjects().filter(\.archived).map(\.name))")
        if let sheet = window.attachedSheet {
            capture(sheet, to: output.appending(path: "manage-projects-light.png"))
        } else {
            log("SNAPSHOT no manage projects sheet")
        }
        model.restoreProject(archived)
        try? await Task.sleep(for: .milliseconds(300))
        log("PROJECTMENU restore -> sidebar \(model.projects.map(\.name))")
        model.isManagingProjects = false
        try? await Task.sleep(for: .milliseconds(500))
        model.destination = .project(first.id)
        model.projectTab = .workItems
        log("PINS \(first.name) -> \(model.pinnedItems(forProject: first.id).map { "\($0.pin.kind)" })")
        model.defaults.set("modules", forKey: SettingKey.foldedSidebarSections)
        for (mode, appearance) in modes {
            NSApp.appearance = NSAppearance(named: appearance)
            try? await Task.sleep(for: .milliseconds(600))
            capture(window, to: output.appending(path: "sidebar-pins-dots-\(mode).png"))
        }
        model.defaults.set("", forKey: SettingKey.foldedSidebarSections)
        NSApp.appearance = NSAppearance(named: .aqua)
        await checkArcLayout(model: model, window: window, output: output)
        await checkAgentEdits(model: model)
        if let json = model.exportProjectJSON(first) {
            log("PROJECTMENU export one project -> \(json.components(separatedBy: "\"key\": ").count - 1) project key(s), \(json.count) bytes")
        }
    }

    /// Commands in ⌘K, renaming a task on its card, emoji icons, glass cards, the sidebar on the right,
    /// and the hidden sidebar peeking in.
    private static func checkArcLayout(model: AppModel, window: NSWindow, output: URL) async {
        guard let first = model.projects.first else { return }
        model.destination = .project(first.id)
        model.projectTab = .workItems
        try? await Task.sleep(for: .milliseconds(500))
        guard let task = model.tasks.first(where: { $0.status == .todo }) else { return }

        model.selectedTaskID = task.id
        model.isSearching = true
        model.searchQuery = "move in prog"
        try? await Task.sleep(for: .milliseconds(500))
        let found = PaletteCommand.available(in: model).filter { $0.matches(["move", "in", "prog"]) }
        log("COMMAND 'move in prog' -> \(found.map(\.title))")
        capture(window, to: output.appending(path: "command-bar-light.png"))
        model.isSearching = false
        found.first?.run(model)
        try? await Task.sleep(for: .milliseconds(400))
        log("COMMAND ran -> \(model.identifier(of: task)) now \(model.selectedTask.map { "\($0.status)" } ?? "-")")
        if let moved = model.selectedTask, let back = model.lanes.first(where: { $0.id == task.laneId }) {
            model.moveTask(moved.id, to: back, at: 0)
        }

        model.selectedTaskID = nil
        model.clickTitle(of: task)
        model.clickTitle(of: task)
        try? await Task.sleep(for: .milliseconds(500))
        log("RENAME click twice -> renaming \(model.renamingTaskID == task.id)")
        capture(window, to: output.appending(path: "task-rename-light.png"))
        model.renameTask(task, to: task.title + " (renamed)")
        try? await Task.sleep(for: .milliseconds(300))
        log("RENAME saved -> \(model.tasks.first { $0.id == task.id }?.title ?? "-")")
        log("HISTORY \(model.identifier(of: task)) -> \(model.history(of: task).map { "\($0.field): \($0.oldValue) -> \($0.newValue)" })")
        model.selectedTaskID = task.id
        try? await Task.sleep(for: .milliseconds(500))
        capture(window, to: output.appending(path: "task-panel-light.png"))
        model.renameTask(model.tasks.first { $0.id == task.id } ?? task, to: task.title)
        model.selectedTaskID = nil

        var emoji = first
        emoji.icon = "🚀"
        model.updateProject(emoji)
        model.defaults.set(CardStyle.glass.rawValue, forKey: SettingKey.cardStyle)
        for (mode, appearance) in modes {
            NSApp.appearance = NSAppearance(named: appearance)
            try? await Task.sleep(for: .milliseconds(600))
            capture(window, to: output.appending(path: "glass-cards-\(mode).png"))
        }
        model.defaults.set(CardStyle.solid.rawValue, forKey: SettingKey.cardStyle)
        model.updateProject(first)
        NSApp.appearance = NSAppearance(named: .aqua)
        model.isSidebarVisible = false
        try? await Task.sleep(for: .milliseconds(500))
        capture(window, to: output.appending(path: "sidebar-hidden-light.png"))
        model.isSidebarVisible = true
        try? await Task.sleep(for: .milliseconds(400))
    }

    /// Runs the bundled `openboard` command against this store, the way an agent would, and checks
    /// that the app shows the new task without being told.
    private static func checkAgentEdits(model: AppModel) async {
        guard let project = model.projects.first else { return }
        model.destination = .project(project.id)
        model.projectTab = .workItems
        try? await Task.sleep(for: .milliseconds(400))
        let cli = Bundle.main.bundleURL.appending(path: "Contents/Helpers/openboard")
        let process = Process()
        process.executableURL = cli
        process.arguments = ["--store", model.storePath, "add", project.key, "Added by an agent", "--status", "doing"]
        process.standardOutput = FileHandle.nullDevice
        do {
            try process.run()
            process.waitUntilExit()
        } catch {
            log("AGENT could not run \(cli.path): \(error.localizedDescription)")
            return
        }
        try? await Task.sleep(for: .milliseconds(1800))
        let shown = model.tasks.first { $0.title == "Added by an agent" }
        log("AGENT cli exit \(process.terminationStatus) -> app shows it: \(shown.map { "\(model.identifier(of: $0)) \($0.status)" } ?? "no")")
        guard let shown else { return }

        // Archive it, see it in the archive sheet, then restore it.
        model.selectedTaskID = shown.id
        try? await Task.sleep(for: .milliseconds(300))
        if let task = model.selectedTask { model.archiveTask(task) }
        try? await Task.sleep(for: .milliseconds(500))
        let archived = model.archivedTasks(forProject: project.id).contains { $0.id == shown.id }
        log("ARCHIVE menu -> off the board \(!model.tasks.contains { $0.id == shown.id }), in archive \(archived)")
        model.archiveProjectID = project.id
        try? await Task.sleep(for: .milliseconds(800))
        if let window = NSApp.windows.first(where: { $0.isVisible && $0.canBecomeMain }), let sheet = window.attachedSheet {
            capture(sheet, to: URL(fileURLWithPath: ProcessInfo.processInfo.environment["APP_SNAPSHOT"] ?? "/tmp")
                .appending(path: "archived-items-light.png"))
        } else {
            log("SNAPSHOT no archive sheet")
        }
        model.archiveProjectID = nil
        try? await Task.sleep(for: .milliseconds(400))
        model.restoreTask(shown)
        log("ARCHIVE restore -> back on the board \(model.tasks.contains { $0.id == shown.id })")
        model.deleteTask(shown)
    }

    /// The whiteboard: ⌘5, zoom limits, ⇧⌘0, ⌘0, each board's own place, an agent's note showing within
    /// 2 seconds without moving the view, and the clash message. Logs `BOARD` lines and saves
    /// `whiteboard-selected-*.png` and `whiteboard-message-*.png`.
    private static func checkWhiteboard(model: AppModel, window: NSWindow, output: URL) async {
        guard model.projects.count > 1 else { return }
        let web = model.projects[0], other = model.projects[1]
        model.destination = .project(web.id)
        model.projectTab = .workItems
        window.makeFirstResponder(nil)
        try? await Task.sleep(for: .milliseconds(400))
        press("5", .command)
        try? await Task.sleep(for: .milliseconds(900))
        log("BOARD ⌘5 -> tab \(model.projectTab.title), items \(model.boardItems.count)")
        guard let canvas = model.boardEditor.canvas else {
            log("BOARD no canvas")
            return
        }
        func zoom() -> String { String(format: "%.2f", canvas.scrollView.magnification) }

        canvas.zoom(to: 0.01)
        try? await Task.sleep(for: .milliseconds(500))
        log("BOARD zoom to 1% -> \(zoom()) (limit 0.10)")
        canvas.zoom(to: 10)
        try? await Task.sleep(for: .milliseconds(500))
        log("BOARD zoom to 1000% -> \(zoom()) (limit 4.00)")
        press("-", .command)
        try? await Task.sleep(for: .milliseconds(500))
        log("BOARD ⌘- -> \(zoom())")
        // A real ⇧⌘0 on a US keyboard types ")" on key code 29. The window offers it to its views
        // before the menu, as AppKit does with a real key press.
        if let event = NSEvent.keyEvent(with: .keyDown, location: .zero, modifierFlags: [.command, .shift],
                                        timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: window.windowNumber,
                                        context: nil, characters: ")", charactersIgnoringModifiers: ")", isARepeat: false,
                                        keyCode: 29) {
            let handled = window.performKeyEquivalent(with: event) || (NSApp.mainMenu?.performKeyEquivalent(with: event) ?? false)
            log("KEY ⇧⌘0 (key code 29): handled \(handled)")
        }
        try? await Task.sleep(for: .milliseconds(600))
        let fit = canvas.viewport
        log(String(format: "BOARD ⇧⌘0 -> %@, zoom %.2f centre %.0f,%.0f", model.destination == .home ? "went home (wrong)" : "stayed",
                   fit.zoom, fit.centerX, fit.centerY))
        model.destination = .project(web.id)
        try? await Task.sleep(for: .milliseconds(600))
        guard let canvas = model.boardEditor.canvas else { return }

        // Each board keeps its own place.
        canvas.setViewport(BoardViewport(centerX: 300, centerY: 120, zoom: 1.5))
        canvas.zoomSettled()
        try? await Task.sleep(for: .milliseconds(900))
        model.destination = .project(other.id)
        try? await Task.sleep(for: .milliseconds(700))
        model.destination = .project(web.id)
        try? await Task.sleep(for: .milliseconds(900))
        if let back = model.boardEditor.canvas?.viewport {
            log(String(format: "BOARD place after switching projects -> zoom %.2f centre %.0f,%.0f (set 1.50 300,120)",
                       back.zoom, back.centerX, back.centerY))
        }
        guard let canvas = model.boardEditor.canvas else { return }

        // Select a note and photograph the selection and the dock.
        if let note = model.boardItems.first(where: { $0.kind == .note }) {
            canvas.setViewport(BoardViewport(centerX: 380, centerY: 160, zoom: 1))
            canvas.zoomSettled()
            canvas.setSelection([note.id])
            canvas.publishSelectionFrame()
            for (mode, appearance) in modes {
                NSApp.appearance = NSAppearance(named: appearance)
                try? await Task.sleep(for: .milliseconds(900))
                capture(window, to: output.appending(path: "whiteboard-selected-\(mode).png"))
            }
            NSApp.appearance = NSAppearance(named: .aqua)
            canvas.setSelection([])
            canvas.publishSelectionFrame()
        }

        // An agent adds a note: it shows within 2 seconds, and the view stays where it was.
        let before = canvas.viewport
        let cli = Bundle.main.bundleURL.appending(path: "Contents/Helpers/openboard")
        func agent(_ arguments: [String]) -> Int32 {
            let process = Process()
            process.executableURL = cli
            process.arguments = ["--store", model.storePath] + arguments
            process.standardOutput = FileHandle.nullDevice
            do {
                try process.run()
                process.waitUntilExit()
                return process.terminationStatus
            } catch {
                log("BOARD could not run \(cli.path): \(error.localizedDescription)")
                return -1
            }
        }
        let added = agent(["board", "add", web.key, "note", "--text", "Added by an agent", "--x", "220", "--y", "200",
                           "--width", "160", "--height", "120", "--color", "green"])
        let clock = Date()
        var shown: BoardItem?
        while Date().timeIntervalSince(clock) < 3 {
            shown = model.boardItems.first { $0.text == "Added by an agent" }
            if shown != nil { break }
            try? await Task.sleep(for: .milliseconds(50))
        }
        let after = canvas.viewport
        log(String(format: "BOARD agent add exit %d -> shown %@ after %.1fs, ring %@, view moved %@", added,
                   shown == nil ? "no" : "yes", Date().timeIntervalSince(clock),
                   shown.map { model.boardChangedElsewhere.contains($0.id) ? "yes" : "no" } ?? "-",
                   abs(after.centerX - before.centerX) + abs(after.centerY - before.centerY) + abs(after.zoom - before.zoom) > 0.5
                       ? "yes" : "no"))

        // A clash: the agent edits the note first, then the app saves with the old version.
        if let note = shown {
            _ = agent(["board", "edit", web.key, note.id, "--version", "\(note.version)", "--text", "Edited by the agent"])
            _ = model.updateBoardItems([BoardItemChange(item: note, text: "Edited in the app", color: nil, shape: nil)])
            try? await Task.sleep(for: .milliseconds(400))
            let now = model.boardItems.first { $0.id == note.id }?.text ?? "gone"
            log("BOARD clash -> message \"\(model.boardMessage?.text ?? "none")\", board shows \"\(now)\"")
            for (mode, appearance) in modes {
                NSApp.appearance = NSAppearance(named: appearance)
                try? await Task.sleep(for: .milliseconds(700))
                capture(window, to: output.appending(path: "whiteboard-message-\(mode).png"))
            }
            NSApp.appearance = NSAppearance(named: .aqua)
            model.removeBoardItems([note.id])
        }

        press("0", .command)
        try? await Task.sleep(for: .milliseconds(400))
        log("BOARD ⌘0 -> \(model.destination == .home ? "home" : "not home")")
    }

    /// Brainstorm mode and Tidy Up, driven by real key events. Logs `BOARD PASS` or `BOARD FAIL` lines and
    /// saves `whiteboard-brainstorm-*.png`, `whiteboard-tidy-before-*.png` and `whiteboard-tidy-after-*.png`.
    private static func checkBrainstormAndTidyUp(model: AppModel, window: NSWindow, output: URL) async {
        guard let web = model.projects.first else { return }
        func verdict(_ name: String, _ passed: Bool, _ detail: String) {
            log("BOARD \(passed ? "PASS" : "FAIL") \(name): \(detail)")
        }
        func saved() -> [BoardItem] { (try? model.store.boardItems(projectId: model.boardProjectID ?? web.id)) ?? [] }
        func stored(_ id: String) -> BoardItem? { saved().first { $0.id == id } }
        func pause(_ milliseconds: Int) async { try? await Task.sleep(for: .milliseconds(milliseconds)) }
        func note(_ text: String, _ x: Int64, _ y: Int64) -> NewBoardItem {
            NewBoardItem(refName: nil, kind: .note, x: x, y: y, width: 160, height: 120, text: text, color: "blue",
                         shape: "", points: [], from: nil, to: nil)
        }
        func shoot(_ name: String) async {
            for (mode, appearance) in modes {
                NSApp.appearance = NSAppearance(named: appearance)
                await pause(800)
                capture(window, to: output.appending(path: "\(name)-\(mode).png"))
            }
            NSApp.appearance = NSAppearance(named: .aqua)
        }

        model.destination = .project(web.id)
        model.projectTab = .whiteboard
        await pause(900)
        guard let canvas = model.boardEditor.canvas else {
            verdict("brainstorm", false, "no canvas")
            return
        }
        func typing() -> BoardTextView? { canvas.editing?.view }

        // 1. ⌘. with nothing chosen: a new note in the middle takes the typing. Esc stops typing and
        //    removes the empty note. Esc again leaves (TC-25).
        canvas.setViewport(BoardViewport(centerX: 3_200, centerY: 3_150, zoom: 1))
        canvas.zoomSettled()
        canvas.setSelection([])
        window.makeFirstResponder(canvas.document)
        let countBefore = saved().count
        var handler = sendKey(window, code: 47, ".", .command)
        await pause(500)
        let middleNote = canvas.editing.flatMap { stored($0.id) }
        let entered = model.isBrainstorming && middleNote != nil
        _ = sendKey(window, code: 53, "\u{1b}")
        await pause(200)
        let removedEmpty = saved().count == countBefore && canvas.editing == nil && model.isBrainstorming
        _ = sendKey(window, code: 53, "\u{1b}")
        await pause(500)
        verdict("enter and leave (TC-25)", entered && removedEmpty && !model.isBrainstorming,
                "⌘. went to \(handler), brainstorming after ⌘. \(entered), empty note gone after Esc \(removedEmpty), "
                    + "left after second Esc \(!model.isBrainstorming)")

        // 2. A chosen note takes the typing at the end of its words. "Book venue" has no parent, so Return
        //    acts like Tab: it saves and adds a card 48 points right, joined by a curve, in one add call.
        //    Shift-Return breaks the line. Tab adds a card 48 points right of that one. Esc on the empty new
        //    card removes it and its curve (TC-26, TC-27, mind map rules).
        guard let first = model.addBoardItems([note("Book venue", 3_000, 3_000)])?.first else {
            verdict("brainstorm keys", false, "could not add a note")
            return
        }
        canvas.syncFromModel()
        canvas.setSelection([first.id])
        handler = sendKey(window, code: 47, ".", .command)
        await pause(500)
        let caretAtEnd = typing().map { $0.selectedRange().location == ($0.string as NSString).length } ?? false
        verdict("chosen note takes typing at its end (G15)", canvas.editing?.id == first.id && caretAtEnd,
                "typing in the chosen note \(canvas.editing?.id == first.id), caret at end \(caretAtEnd), ⌘. went to \(handler)")
        typing()?.insertText(" today", replacementRange: typing()?.selectedRange() ?? NSRange())
        var adds = model.boardAddCount
        _ = sendKey(window, code: 36, "\r")
        await pause(400)
        let below = canvas.editing.flatMap { stored($0.id) }
        let firstSaved = stored(first.id)
        let gapBelow = below.flatMap { card in firstSaved.map { card.x - ($0.x + $0.width) } } ?? -1
        let firstCurve = saved().first { $0.kind == .arrow && $0.fromId == first.id && $0.toId == below?.id }
        verdict("Return on a card with no parent adds a child to the right (TC-26)",
                below != nil && gapBelow == 48 && firstSaved?.text == "Book venue today"
                    && model.boardAddCount - adds == 1 && firstCurve?.shape == "curve",
                "words saved \"\(firstSaved?.text ?? "-")\", new card at \(below.map { "\($0.x),\($0.y)" } ?? "none"), "
                    + "gap \(gapBelow) (want 48), curve \(firstCurve?.shape ?? "none"), add calls \(model.boardAddCount - adds)")
        guard let second = below else { return }
        typing()?.insertText("Launch party", replacementRange: typing()?.selectedRange() ?? NSRange())
        _ = sendKey(window, code: 36, "\r", .shift)
        typing()?.insertText("Friday 6pm", replacementRange: typing()?.selectedRange() ?? NSRange())
        await pause(100)
        let stillInSecond = canvas.editing?.id == second.id && (typing()?.string.contains("\n") ?? false)
        adds = model.boardAddCount
        _ = sendKey(window, code: 48, "\t")
        await pause(400)
        let right = canvas.editing.flatMap { stored($0.id) }
        let secondSaved = stored(second.id)
        let arrow = saved().first { $0.kind == .arrow && $0.fromId == second.id && $0.toId == right?.id }
        let gapRight = right.flatMap { card in secondSaved.map { card.x - ($0.x + $0.width) } } ?? -1
        verdict("Shift-Return and Tab (TC-27)",
                stillInSecond && secondSaved?.text == "Launch party\nFriday 6pm" && gapRight == 48
                    && arrow?.shape == "curve" && model.boardAddCount - adds == 1,
                "line break kept \(secondSaved?.text.contains("\n") ?? false), new card gap \(gapRight) (want 48), "
                    + "curve saved \(arrow?.shape == "curve"), add calls for card and curve \(model.boardAddCount - adds)")
        await shoot("whiteboard-brainstorm")
        let countWithEmpty = saved().count
        _ = sendKey(window, code: 53, "\u{1b}")
        await pause(300)
        let emptyGone = right.map { stored($0.id) == nil } ?? false
        let arrowGone = arrow.map { stored($0.id) == nil } ?? false
        verdict("empty new card goes with its curve (AC 8)", emptyGone && arrowGone && saved().count == countWithEmpty - 2,
                "note gone \(emptyGone), arrow gone \(arrowGone), items \(countWithEmpty) -> \(saved().count)")
        _ = sendKey(window, code: 53, "\u{1b}")
        await pause(500)

        // 3. ⌘. while typing leaves brainstorm and keeps the words: the menu item wins over the text
        //    view's Cancel (TC-36, edge case 5).
        canvas.setSelection([first.id])
        _ = sendKey(window, code: 47, ".", .command)
        await pause(500)
        typing()?.insertText(" again", replacementRange: typing()?.selectedRange() ?? NSRange())
        let wasTyping = canvas.editing?.id == first.id
        handler = sendKey(window, code: 47, ".", .command)
        await pause(500)
        verdict("⌘. while typing leaves (TC-36)",
                wasTyping && handler == "menu" && !model.isBrainstorming && stored(first.id)?.text == "Book venue today again",
                "typing first \(wasTyping), ⌘. went to \(handler), brainstorming \(model.isBrainstorming), "
                    + "words \"\(stored(first.id)?.text ?? "-")\"")

        // 4. Outside brainstorm, Tab moves the choice and adds nothing (TC-36, G18). "Book venue" now has
        //    a child, so the first Tab stops on its fold toggle, as on any button (Shield F2).
        canvas.setSelection([first.id])
        window.makeFirstResponder(canvas.document)
        let countBeforeTab = saved().count
        _ = sendKey(window, code: 48, "\t")
        await pause(200)
        let onToggle = canvas.focusedToggle == first.id && canvas.selection == [first.id]
        _ = sendKey(window, code: 48, "\t")
        await pause(200)
        verdict("Tab outside brainstorm moves the choice", saved().count == countBeforeTab && onToggle
                    && canvas.focusedToggle == nil && !canvas.selection.contains(first.id),
                "items \(countBeforeTab) -> \(saved().count), first Tab on the toggle \(onToggle), "
                    + "then choice moved \(!canvas.selection.contains(first.id))")
        model.removeBoardItems([first.id, second.id])

        // 5. A board at 799 items refuses Tab, which needs a note and an arrow (TC-28). Then ⌃1 changes
        //    project, which ends brainstorm first and saves the words (edge case 3).
        if let full = try? model.store.createProject(name: "Full board") {
            model.reload()
            var made = 0
            while made < 799 {
                let batch = (made..<min(made + 50, 799)).map { index in
                    note("Idea \(index)", Int64(index % 40) * 200, Int64(index / 40) * 160)
                }
                _ = try? model.store.addBoardItems(projectId: full.id, items: batch)
                made += batch.count
            }
            model.destination = .project(full.id)
            model.projectTab = .whiteboard
            await pause(1_500)
            if let canvas = model.boardEditor.canvas, let target = model.boardItems.first(where: { $0.text == "Idea 0" }) {
                canvas.setViewport(BoardViewport(centerX: 80, centerY: 60, zoom: 1))
                canvas.setSelection([target.id])
                _ = sendKey(window, code: 47, ".", .command)
                await pause(500)
                typing()?.insertText(" plus", replacementRange: typing()?.selectedRange() ?? NSRange())
                adds = model.boardAddCount
                _ = sendKey(window, code: 48, "\t")
                await pause(400)
                let count = (try? model.store.boardItems(projectId: full.id).count) ?? -1
                verdict("full board refuses Tab (TC-28)",
                        count == 799 && model.boardMessage?.text == AppModel.boardFullMessage && canvas.editing?.id == target.id,
                        "items \(count) (want 799), message \"\(model.boardMessage?.text ?? "none")\", "
                            + "still typing in the note \(canvas.editing?.id == target.id), add calls \(model.boardAddCount - adds)")
                typing()?.insertText(" more", replacementRange: typing()?.selectedRange() ?? NSRange())
                if let index = model.projects.firstIndex(where: { $0.id == web.id }), index < 9 {
                    press("\(index + 1)", .control)
                    await pause(700)
                    let words = (try? model.store.boardItems(projectId: full.id))?.first { $0.id == target.id }?.text ?? "-"
                    verdict("⌃\(index + 1) ends brainstorm first (edge case 3)",
                            !model.isBrainstorming && model.destination == .project(web.id) && words == "Idea 0 plus more",
                            "brainstorming \(model.isBrainstorming), on the first project \(model.destination == .project(web.id)), "
                                + "words \"\(words)\"")
                }
            } else {
                verdict("full board refuses Tab (TC-28)", false, "the full board did not open")
            }
            try? model.store.deleteProject(id: full.id)
            model.reload()
        }

        // 6. Tidy Up: greyed out for one note, or one note and a section (TC-30). Seven scattered notes
        //    make 3 columns 24 points apart from the old top-left, each at its cell's top-left (TC-29).
        model.destination = .project(web.id)
        model.projectTab = .whiteboard
        await pause(900)
        guard let canvas = model.boardEditor.canvas else { return }
        let jitter: [Int64] = [40, 310, 0, 520, 150, 260, 90]
        let scattered = (0..<7).map { note("Step \($0 + 1)", 6_000 + jitter[$0], 6_000 + Int64($0) * 200) }
        let section = NewBoardItem(refName: nil, kind: .section, x: 5_500, y: 5_800, width: 300, height: 200, text: "Ideas",
                                   color: "white", shape: "", points: [], from: nil, to: nil)
        guard let steps = model.addBoardItems(scattered), let box = model.addBoardItems([section])?.first else { return }
        let joined = model.addBoardItems([NewBoardItem(refName: nil, kind: .arrow, x: 0, y: 0, width: 0, height: 0, text: "",
                                                       color: "ink", shape: "", points: [], from: steps[0].id, to: steps[1].id)])
        canvas.syncFromModel()
        canvas.setSelection([steps[0].id])
        let oneGreyed = !model.canTidyUpBoard
        canvas.setSelection([steps[0].id, box.id])
        verdict("Tidy Up greyed out (TC-30)", oneGreyed && !model.canTidyUpBoard,
                "one note greyed \(oneGreyed), one note and a section greyed \(!model.canTidyUpBoard)")
        canvas.setViewport(BoardViewport(centerX: 6_250, centerY: 6_650, zoom: 0.55))
        canvas.zoomSettled()
        canvas.setSelection(Set(steps.map(\.id) + [box.id]))
        canvas.publishSelectionFrame()
        model.boardMessage = nil
        await shoot("whiteboard-tidy-before")
        press("t", [.control, .option])
        await pause(900)
        let left = steps.map(\.x).min() ?? 0
        var misplaced: [String] = []
        for (index, step) in steps.enumerated() {
            let want = (left + Int64(index % 3) * 184, 6_000 + Int64(index / 3) * 144)
            let now = stored(step.id)
            if now?.x != want.0 || now?.y != want.1 { misplaced.append("\(step.text) at \(now?.x ?? 0),\(now?.y ?? 0) want \(want.0),\(want.1)") }
        }
        let sectionStayed = stored(box.id).map { $0.x == box.x && $0.y == box.y } ?? false
        verdict("Tidy Up 7 notes (TC-29)", misplaced.isEmpty && sectionStayed,
                misplaced.isEmpty ? "3 columns, 24 points apart from \(left),6000, section stayed \(sectionStayed)"
                    : misplaced.joined(separator: "; "))
        canvas.setViewport(BoardViewport(centerX: 6_250, centerY: 6_300, zoom: 0.8))
        canvas.zoomSettled()
        canvas.publishSelectionFrame()
        await shoot("whiteboard-tidy-after")
        model.removeBoardItems(steps.map(\.id) + [box.id] + (joined?.map(\.id) ?? []))

        // 7. A clash moves nothing: the engine moves "Step 2" 40 points right before the save. The second
        //    Tidy Up then makes 2 columns (TC-37).
        let trio = (0..<3).map { note("Step \($0 + 1)", 8_000 + [0, 300, 120][$0], 8_000 + Int64($0) * 220) }
        guard let three = model.addBoardItems(trio) else { return }
        canvas.syncFromModel()
        canvas.setSelection(Set(three.map(\.id)))
        _ = try? model.store.updateBoardItems(changes: [BoardItemChange(moving: three[1],
                                                                        to: CGPoint(x: Double(three[1].x + 40), y: Double(three[1].y)))])
        let beforeClash = three.compactMap { stored($0.id) }.map { "\($0.x),\($0.y)" }
        press("t", [.control, .option])
        await pause(500)
        let afterClash = three.compactMap { stored($0.id) }.map { "\($0.x),\($0.y)" }
        verdict("Tidy Up clash moves nothing (TC-37)",
                beforeClash == afterClash && model.boardMessage?.text == AppModel.boardClashMessage,
                "places \(beforeClash) -> \(afterClash), message \"\(model.boardMessage?.text ?? "none")\"")
        await pause(400)
        press("t", [.control, .option])
        await pause(900)
        let now = three.compactMap { stored($0.id) }
        let trioLeft = min(three[0].x, three[1].x + 40, three[2].x)
        let wanted = (0..<3).map { "\(trioLeft + Int64($0 % 2) * 184),\(8_000 + Int64($0 / 2) * 144)" }
        verdict("second Tidy Up makes 2 columns (TC-37)", now.map { "\($0.x),\($0.y)" } == wanted,
                "places \(now.map { "\($0.x),\($0.y)" }) want \(wanted)")
        model.removeBoardItems(three.map(\.id))
        model.boardMessage = nil
    }

    /// Sends a key press in the order AppKit uses: the window's views get key equivalents first, then the
    /// main menu, then the focused view. Returns who took it: "view", "menu" or "keyDown".
    @discardableResult
    static func sendKey(_ window: NSWindow, code: UInt16, _ characters: String, _ modifiers: NSEvent.ModifierFlags = []) -> String {
        guard let event = NSEvent.keyEvent(
            with: .keyDown, location: .zero, modifierFlags: modifiers, timestamp: ProcessInfo.processInfo.systemUptime,
            windowNumber: window.windowNumber, context: nil, characters: characters, charactersIgnoringModifiers: characters,
            isARepeat: false, keyCode: code
        ) else { return "none" }
        if modifiers.contains(.command) || modifiers.contains(.control) {
            func update(_ menu: NSMenu) {
                menu.delegate?.menuNeedsUpdate?(menu)
                menu.update()
                for item in menu.items { if let submenu = item.submenu { update(submenu) } }
            }
            NSApp.mainMenu.map(update)
            if window.performKeyEquivalent(with: event) { return "view" }
            if NSApp.mainMenu?.performKeyEquivalent(with: event) == true { return "menu" }
        }
        window.sendEvent(event)
        return "keyDown"
    }

    /// Width of the sidebar, or 0 when it is hidden.
    private static func sidebarWidth(_ model: AppModel) -> Int {
        return model.isSidebarVisible ? Int(model.defaults.double(forKey: SettingKey.sidebarWidth)) : 0
    }

    /// Sends a key press through the main menu, as the keyboard would.
    static func press(_ key: String, _ modifiers: NSEvent.ModifierFlags, keyCode: UInt16 = 0) {
        // A real Shift key press carries the shifted character ("A" for ⇧⌘A).
        let typed = modifiers.contains(.shift) ? key.uppercased() : key
        // The app may not be frontmost while another app has focus; the visible main window still takes the key.
        guard let window = NSApp.keyWindow ?? NSApp.mainWindow ?? NSApp.windows.first(where: { $0.isVisible && $0.canBecomeMain }),
              let event = NSEvent.keyEvent(
                  with: .keyDown, location: .zero, modifierFlags: modifiers, timestamp: ProcessInfo.processInfo.systemUptime,
                  windowNumber: window.windowNumber, context: nil, characters: typed, charactersIgnoringModifiers: typed,
                  isARepeat: false, keyCode: keyCode
              )
        else { return }
        // AppKit updates menus before matching a real key press; SwiftUI refreshes its items then.
        func update(_ menu: NSMenu) {
            menu.delegate?.menuNeedsUpdate?(menu)
            menu.update()
            for item in menu.items { if let submenu = item.submenu { update(submenu) } }
        }
        NSApp.mainMenu.map(update)
        let handled = NSApp.mainMenu?.performKeyEquivalent(with: event) ?? false
        log("KEY \(modifiers.contains(.control) ? "⌃" : "")\(modifiers.contains(.option) ? "⌥" : "")\(modifiers.contains(.shift) ? "⇧" : "")\(modifiers.contains(.command) ? "⌘" : "")\(key): handled \(handled)")
    }

    /// Holds the sidebar halfway between the first two projects, so the shot shows both pages and the
    /// blended theme, then the second project after the slide settles.
    /// The "+" page past the last project, the New Project form with a theme, Cancel, and Create.
    private static func checkNewProject(model: AppModel, window: NSWindow, output: URL) async {
        guard let last = model.projects.last else { return }
        let pager = model.pager
        for (mode, appearance) in modes {
            NSApp.appearance = NSAppearance(named: appearance)
            model.destination = .project(last.id)
            try? await Task.sleep(for: .milliseconds(500))
            pager.pose(neighbor: SpacePager.draftID, side: 1, offset: -pager.width * 0.55)
            try? await Task.sleep(for: .milliseconds(400))
            capture(window, to: output.appending(path: "new-project-plus-\(mode).png"))
            pager.pose(neighbor: nil, side: 1, offset: 0)
            model.beginNewProject()
            try? await Task.sleep(for: .milliseconds(800))
            model.projectDraft?.name = "Garden Plans"
            model.projectDraft?.icon = "leaf"
            model.projectDraft?.color = "green"
            try? await Task.sleep(for: .milliseconds(300))
            capture(window, to: output.appending(path: "new-project-\(mode).png"))
            model.themeEditorProjectID = SpacePager.draftID
            try? await Task.sleep(for: .milliseconds(600))
            if var draft = model.projectDraft {
                draft.themeColors = ["#3FA34D", "#C9D84B"]
                draft.themeGrain = 30
                model.previewTheme(draft)
            }
            try? await Task.sleep(for: .milliseconds(500))
            capture(window, to: output.appending(path: "new-project-theme-\(mode).png"))
            model.themeEditorProjectID = nil
            try? await Task.sleep(for: .milliseconds(300))
            log("NEWPROJECT \(mode) key \(model.draftKey), page \(pager.currentID(model: model) ?? "-")")
            model.cancelNewProject()
            try? await Task.sleep(for: .milliseconds(900))
            log("NEWPROJECT \(mode) cancel -> draft \(model.projectDraft != nil), page \(model.spaceProject?.name ?? "-")")
        }
        NSApp.appearance = NSAppearance(named: .aqua)
        let before = model.projects.count
        model.beginNewProject()
        try? await Task.sleep(for: .milliseconds(800))
        model.projectDraft?.name = "Garden Plans"
        model.draftKeyEdited = true
        model.projectDraft?.key = "GRD"
        model.projectDraft?.themeColors = ["#3FA34D"]
        model.createDraftProject()
        try? await Task.sleep(for: .milliseconds(600))
        let made = model.spaceProject
        log("NEWPROJECT create -> projects \(before) -> \(model.projects.count), open \(made?.name ?? "-") \(made?.key ?? "-") \(made?.themeColors ?? []), draft \(model.projectDraft != nil)")
        capture(window, to: output.appending(path: "new-project-created-light.png"))
        if let made { model.deleteProject(made) }
        try? await Task.sleep(for: .milliseconds(400))
    }

    private static func captureSwipe(model: AppModel, window: NSWindow, output: URL) async {
        guard model.projects.count > 1 else { return }
        let pager = model.pager
        for (mode, appearance) in modes {
            NSApp.appearance = NSAppearance(named: appearance)
            model.destination = .project(model.projects[0].id)
            model.projectTab = .workItems
            try? await Task.sleep(for: .milliseconds(500))
            pager.pose(neighbor: model.projects[1].id, side: 1, offset: -pager.width * 0.5)
            try? await Task.sleep(for: .milliseconds(400))
            capture(window, to: output.appending(path: "swipe-halfway-\(mode).png"))
            pager.pose(neighbor: nil, side: 1, offset: 0)
            pager.show(model.projects[1].id, model: model)
            try? await Task.sleep(for: .milliseconds(110))
            capture(window, to: output.appending(path: "swipe-sliding-\(mode).png"))
            try? await Task.sleep(for: .milliseconds(800))
            capture(window, to: output.appending(path: "swipe-settled-\(mode).png"))
            if let project = model.spaceProject {
                model.editTheme(of: project)
                try? await Task.sleep(for: .milliseconds(900))
                capture(window, to: output.appending(path: "theme-editor-window-\(mode).png"))
                if let popover = NSApp.windows.first(where: { "\(type(of: $0))".contains("Popover") && $0.isVisible }) {
                    capture(popover, to: output.appending(path: "theme-editor-\(mode).png"))
                } else {
                    log("SNAPSHOT no theme editor popover")
                }
                model.themeEditorProjectID = nil
                try? await Task.sleep(for: .milliseconds(400))
            }
            if model.projects.count > 2 {
                pager.show(model.projects[2].id, model: model)
                try? await Task.sleep(for: .milliseconds(900))
                capture(window, to: output.appending(path: "swipe-third-\(mode).png"))
            }
        }
    }

    /// Drives drags through the board's drag controller and logs how far each landed card ends up from
    /// where the lifted card settled. More than a point shows as a jump on release.
    private static func checkDrops(model: AppModel, window: NSWindow, output: URL) async {
        guard let project = model.projects.first else { return }
        NSApp.appearance = NSAppearance(named: .aqua)
        model.destination = .project(project.id)
        model.projectTab = .workItems
        try? await Task.sleep(for: .milliseconds(800))
        guard let todo = model.lanes.first(where: { $0.status == .todo }),
              let doing = model.lanes.first(where: { $0.status == .doing })
        else { return }
        await checkDrop("across", from: todo, at: 0, to: doing, slot: 1, model: model, window: window, output: output)
        await checkDrop("within", from: todo, at: 0, to: todo, slot: 2, model: model, window: window, output: output)
        await checkDrop("cancel", from: todo, at: 1, to: nil, slot: 0, model: model, window: window, output: output)
    }

    private static func checkDrop(
        _ name: String, from source: Lane, at index: Int, to lane: Lane?, slot: Int,
        model: AppModel, window: NSWindow, output: URL
    ) async {
        let drag = model.boardDrag
        let cards = model.visibleTasks(in: source)
        guard cards.indices.contains(index), let start = drag.geometry.cards[cards[index].id] else {
            log("DROP \(name): no card")
            return
        }
        let task = cards[index]
        let grab = CGPoint(x: start.midX, y: start.midY)
        func destination() -> CGPoint {
            guard let lane, let laneFrame = drag.geometry.lanes[lane.id] else {
                return CGPoint(x: grab.x, y: window.frame.height + 200)
            }
            let others = model.visibleTasks(in: lane).filter { $0.id != task.id }
            let y = others.indices.contains(slot)
                ? (drag.geometry.cards[others[slot].id]?.minY ?? laneFrame.midY) + 4
                : laneFrame.maxY - 40
            return CGPoint(x: laneFrame.midX, y: y)
        }
        for step in 1...12 {
            let end = destination()
            let t = CGFloat(step) / 12
            let point = CGPoint(x: grab.x + (end.x - grab.x) * t, y: grab.y + (end.y - grab.y) * t)
            drag.update(task, location: point, start: grab, model: model)
            try? await Task.sleep(for: .milliseconds(40))
        }
        try? await Task.sleep(for: .milliseconds(400))
        drag.update(task, location: destination(), start: grab, model: model)
        try? await Task.sleep(for: .milliseconds(100))
        capture(window, to: output.appending(path: "drop-\(name)-1-held.png"))
        drag.end(task, model: model)
        let landing = drag.pointer.landing
        try? await Task.sleep(for: .milliseconds(90))
        capture(window, to: output.appending(path: "drop-\(name)-2-gliding.png"))
        try? await Task.sleep(for: .milliseconds(700))
        capture(window, to: output.appending(path: "drop-\(name)-3-landed.png"))
        let landed = drag.geometry.cards[task.id]?.origin
        let gap = landing.flatMap { landing in landed.map { hypot($0.x - landing.x, $0.y - landing.y) } }
        let lane = model.tasks.first { $0.id == task.id }.flatMap { moved in model.lanes.first { $0.id == moved.laneId } }
        log("DROP \(name): glide ended at \(landing.map { "\($0)" } ?? "-"), card at \(landed.map { "\($0)" } ?? "-"), "
            + "gap \(gap.map { String(format: "%.2f", $0) } ?? "-") pt, lane \(lane?.name ?? "-"), still dragging: \(model.dragging != nil)")
    }

    private static let modes: [(String, NSAppearance.Name)] = [("light", .aqua), ("dark", .darkAqua)]

    private struct SnapshotPage {
        let name: String
        let destination: Destination
        var tab: ProjectTab = .workItems
        var layout: WorkLayout = .kanban
        var selectsTask = false
        var dragsTask = false
        var searches = false
        var priorities: Set<Priority> = []
    }

    private static func captureSheets(
        window: NSWindow,
        output: URL,
        present: () -> Void,
        dismiss: () -> Void,
        name: (String) -> String
    ) async {
        for (mode, appearance) in modes {
            NSApp.appearance = NSAppearance(named: appearance)
            present()
            try? await Task.sleep(for: .milliseconds(900))
            if let sheet = window.attachedSheet {
                capture(sheet, to: output.appending(path: "\(name(mode)).png"))
            }
            dismiss()
            try? await Task.sleep(for: .milliseconds(500))
        }
    }

    /// A to-do card lifted over the first in-progress lane, so the shot shows both outlines.
    private static func sampleDrag(in model: AppModel) -> DraggedTask? {
        guard let lane = model.lanes.first(where: { $0.status == .doing }),
              let task = model.tasks.first(where: { $0.status == .todo && $0.projectId == lane.projectId })
        else { return nil }
        return DraggedTask(taskID: task.id, height: 96, target: DropTarget(laneID: lane.id, slot: 1))
    }

    private static func firstInProgressTask(in model: AppModel) -> TaskItem? {
        model.tasks.first { $0.status == .doing } ?? model.tasks.first
    }

    private static func capture(_ window: NSWindow, to url: URL) {
        guard let view = window.contentView?.superview ?? window.contentView,
              let bitmap = view.bitmapImageRepForCachingDisplay(in: view.bounds)
        else { return }
        view.cacheDisplay(in: view.bounds, to: bitmap)
        do {
            try bitmap.representation(using: .png, properties: [:])?.write(to: url)
            log("SNAPSHOT \(url.path)")
        } catch {
            log("SNAPSHOT failed \(url.path): \(error.localizedDescription)")
        }
    }

    /// Logs `WINDOW` with where the traffic lights sit: the close button's center from the window's
    /// top left, and the sidebar button's center, which should share its line.
    static func logLights(_ window: NSWindow, _ step: String) {
        guard let close = window.standardWindowButton(.closeButton), let superview = close.superview else { return }
        let frame = superview.convert(close.frame, to: nil)
        let height = window.frame.height
        var chain: [String] = []
        var view: NSView? = close
        while let current = view { chain.append("\(type(of: current)) \(Int(current.frame.minY)),\(Int(current.frame.height))\(current.isFlipped ? "f" : "")"); view = current.superview }
        log("WINDOW chain \(chain.joined(separator: " < "))")
        log("WINDOW \(step): close button center x \(Int(frame.midX)) y \(Int(height - frame.midY)) from the top left, hidden \(close.isHidden), toolbar \(window.toolbar != nil) style \(window.toolbarStyle.rawValue) restorable \(window.isRestorable)")
    }

    private static func log(_ line: String) {
        FileHandle.standardError.write(Data((line + "\n").utf8))
    }
}
#endif
