#if TEST_TOOLS
// Only in builds with test tools (./build.sh); shipped builds (--dmg) leave it out.
import Foundation
import OpenBoardCore

enum SeedData {
    private struct Seed {
        let title: String
        var priority: Priority = .noPriority
        var due: Int?
        var notes = ""
        var labels: [String] = []
        var kind: TaskKind = .task
        var module: String?
        var inSprint = false
    }

    private struct Planning {
        var modules: [String: Module] = [:]
    }

    static func fillIfEmpty(_ store: ProjectStore) throws {
        guard try store.projects(includeArchived: true).isEmpty else { return }

        let website = try store.createProject(name: "Personal Website")
        _ = try store.updateProject(project: copy(website) {
            $0.key = "WEB"; $0.icon = "globe"; $0.themeColors = ["#6E5BF0", "#C45BD8"]; $0.themeGrain = 25
        })
        _ = try store.createLane(projectId: website.id, name: "Review", status: .doing)
        let labels = [
            "Design": try store.createLabel(projectId: website.id, name: "Design", color: "pink"),
            "Bug": try store.createLabel(projectId: website.id, name: "Bug", color: "red"),
            "Content": try store.createLabel(projectId: website.id, name: "Content", color: "teal"),
        ]
        let planning = Planning(modules: [
            "Launch": try store.createModule(projectId: website.id, name: "Launch",
                                             description: "Everything the site needs before it goes public."),
            "Portfolio": try store.createModule(projectId: website.id, name: "Portfolio",
                                                description: "Case studies and project pages."),
            "Blog": try store.createModule(projectId: website.id, name: "Blog", description: "Posts, RSS, and the newsletter."),
        ])
        try fill(website, in: store, labels: labels, planning: planning, [
            .backlog: [
                Seed(title: "Dark mode for the blog", labels: ["Design"], kind: .feature, module: "Blog"),
                Seed(title: "Newsletter sign-up form", priority: .low, kind: .feature, module: "Blog"),
                Seed(title: "Write a post about the move to Rust", due: 12, labels: ["Content"], module: "Blog"),
            ],
            .todo: [
                Seed(title: "Fix the HTTPS redirect loop", priority: .urgent, due: -2, labels: ["Bug"], kind: .bug,
                     module: "Launch", inSprint: true),
                Seed(title: "Draft three case studies for the portfolio", priority: .medium, due: 5, labels: ["Content"],
                     module: "Portfolio", inSprint: true),
                Seed(title: "Compress hero images", priority: .low, kind: .improvement, module: "Launch", inSprint: true),
            ],
            .doing: [
                Seed(title: "Write the About page", priority: .high, due: 0,
                     notes: "Short bio, photo, and **links** to past work.\n\n- [x] Draft the bio\n- [ ] Pick a photo\n- Link the _portfolio_ and set `og:image`\n\n```yaml\nname: Release\non:\n  push:\n    tags: [\"v*\"]  # every version tag\n```", labels: ["Content"], module: "Launch", inSprint: true),
            ],
            .done: [
                Seed(title: "Pick a font pairing", labels: ["Design"], module: "Launch", inSprint: true),
                Seed(title: "Sketch the homepage layout", labels: ["Design", "Content"], kind: .feature, module: "Launch",
                     inSprint: true),
            ],
        ])
        guard let review = try store.lanes(projectId: website.id).first(where: { $0.name == "Review" }) else { return }
        let contact = try store.createTask(laneId: review.id, title: "Contact page copy", atTop: false)
        if let content = labels["Content"] {
            _ = try store.setTaskLabels(taskId: contact.id, labelIds: [content.id])
        }
        _ = try store.pinItem(kind: .task, itemId: contact.id)
        if let launch = planning.modules["Launch"] {
            _ = try store.pinItem(kind: .module, itemId: launch.id)
        }
        try fillBoard(of: website.id, in: store)

        let reading = try store.createProject(name: "Reading List")
        _ = try store.updateProject(project: copy(reading) {
            $0.key = "READ"; $0.icon = "book"; $0.themeColors = ["#3D8BF2", "#5FD3C6"]
        })
        try fill(reading, in: store, labels: [:], planning: Planning(), [
            .backlog: [Seed(title: "“Thinking in Systems”"), Seed(title: "“The Mom Test”")],
            .todo: [Seed(title: "Notes on “Deep Work”", priority: .medium, due: 1)],
            .doing: [Seed(title: "Finish “Shape Up”")],
            .done: [Seed(title: "“The Pragmatic Programmer”")],
        ])

        let move = try store.createProject(name: "Apartment Move")
        _ = try store.updateProject(project: copy(move) {
            $0.key = "HOME"; $0.icon = "house"; $0.themeColors = ["#F2A65A", "#E8736B"]; $0.themeMode = .dark
        })
        try fill(move, in: store, labels: [:], planning: Planning(), [
            .todo: [Seed(title: "Book the movers", priority: .high, due: 3), Seed(title: "Change mailing address", due: 14)],
            .backlog: [Seed(title: "Return the old keys")],
        ])
    }

    /// A small launch plan on the website's whiteboard: a section, notes, a shape, words, a pen line and arrows.
    static func fillBoard(of projectID: String, in store: ProjectStore) throws {
        func item(_ ref: String?, _ kind: BoardItemKind, _ x: Int64, _ y: Int64, _ width: Int64, _ height: Int64,
                  _ text: String, _ color: String, shape: String = "", points: [BoardPoint] = [],
                  from: String? = nil, to: String? = nil) -> NewBoardItem {
            NewBoardItem(refName: ref, kind: kind, x: x, y: y, width: width, height: height, text: text, color: color,
                         shape: shape, points: points, from: from, to: to)
        }
        let wave = (0...40).map { i in BoardPoint(x: Int64(i * 6), y: Int64(20 + 16 * sin(Double(i) / 3))) }
        _ = try store.addBoardItems(projectId: projectID, items: [
            item("week", .section, -40, -80, 820, 420, "Launch week", "blue"),
            item("copy", .note, 0, 0, 160, 120, "Write the About page", "yellow"),
            item("photos", .note, 220, 0, 160, 120, "Pick photos for the case studies", "pink"),
            item("check", .shape, 460, 10, 200, 96, "Check every link", "white", shape: "rounded"),
            item("ship", .shape, 470, 180, 180, 110, "Ship it", "green", shape: "diamond"),
            item(nil, .text, 0, 160, 320, 30, "Ideas for later", "ink"),
            item(nil, .note, 0, 205, 160, 120, "Dark mode for the blog", "purple"),
            item(nil, .pen, 860, 40, 260, 60, "", "purple", points: wave),
            item(nil, .arrow, 0, 0, 0, 0, "", "ink", from: "copy", to: "photos"),
            item(nil, .arrow, 0, 0, 0, 0, "then", "ink", from: "photos", to: "check"),
            item(nil, .arrow, 0, 0, 0, 0, "", "ink", from: "check", to: "ship"),
        ])
    }

    /// The spike board: 700 notes, 40 sections, 50 arrows and 10 pen lines of 4,000 points (800 items).
    static func fillBigBoard(of projectID: String, in store: ProjectStore) throws {
        let fills = ["yellow", "peach", "pink", "green", "blue", "purple", "white"]
        var notes: [NewBoardItem] = []
        for index in 0..<700 {
            let column = Int64(index % 35), row = Int64(index / 35)
            notes.append(NewBoardItem(
                refName: nil, kind: .note, x: column * 200, y: row * 170, width: 160, height: 120,
                text: "Note \(index + 1): an idea with a few words to wrap", color: fills[index % fills.count],
                shape: "", points: [], from: nil, to: nil))
        }
        var sections: [NewBoardItem] = []
        for index in 0..<40 {
            let column = Int64(index % 8), row = Int64(index / 8)
            sections.append(NewBoardItem(
                refName: nil, kind: .section, x: column * 875 - 20, y: row * 680 - 40, width: 860, height: 660,
                text: "Section \(index + 1)", color: fills[index % fills.count], shape: "", points: [], from: nil, to: nil))
        }
        var saved: [BoardItem] = []
        for chunk in stride(from: 0, to: sections.count + notes.count, by: 50) {
            let all = sections + notes
            saved += try store.addBoardItems(projectId: projectID, items: Array(all[chunk..<min(chunk + 50, all.count)]))
        }
        let savedNotes = saved.filter { $0.kind == .note }
        let arrows = (0..<50).map { index in
            NewBoardItem(refName: nil, kind: .arrow, x: 0, y: 0, width: 0, height: 0, text: index % 5 == 0 ? "next" : "",
                         color: "ink", shape: "", points: [], from: savedNotes[index * 13].id, to: savedNotes[index * 13 + 1].id)
        }
        _ = try store.addBoardItems(projectId: projectID, items: arrows)
        let pens = (0..<10).map { line in
            NewBoardItem(
                refName: nil, kind: .pen, x: Int64(line % 5) * 1_400, y: 4_200 + Int64(line / 5) * 500, width: 1_200, height: 400,
                text: "", color: "ink", shape: "",
                points: wavyLine(phase: Double(line)),
                from: nil, to: nil)
        }
        _ = try store.addBoardItems(projectId: projectID, items: pens)
    }

    /// 4,000 points across a 1,200 by 400 box.
    private static func wavyLine(phase: Double) -> [BoardPoint] {
        (0..<4_000).map { (i: Int) -> BoardPoint in
            let x = Double(i) * 0.3
            let y = 200.0 + 180.0 * sin(Double(i) / 40.0 + phase)
            return BoardPoint(x: Int64(x), y: Int64(y))
        }
    }

    private static func copy(_ project: Project, _ change: (inout Project) -> Void) -> Project {
        var copy = project
        change(&copy)
        return copy
    }

    private static func fill(
        _ project: Project,
        in store: ProjectStore,
        labels: [String: TaskLabel],
        planning: Planning,
        _ seeds: [TaskStatus: [Seed]]
    ) throws {
        let lanes = try store.lanes(projectId: project.id)
        for status in [TaskStatus.backlog, .todo, .doing, .done] {
            guard let lane = lanes.first(where: { $0.status == status }) else { continue }
            for seed in seeds[status] ?? [] {
                var task = try store.createTask(laneId: lane.id, title: seed.title, atTop: false)
                task.priority = seed.priority
                task.dueDate = seed.due.map(Day.string(daysFromToday:))
                task.notes = seed.notes
                task.kind = seed.kind
                task.moduleId = seed.module.flatMap { planning.modules[$0]?.id }
                _ = try store.updateTask(task: task)
                let ids = seed.labels.compactMap { labels[$0]?.id }
                if !ids.isEmpty {
                    _ = try store.setTaskLabels(taskId: task.id, labelIds: ids)
                }
            }
        }
    }
}
#endif
