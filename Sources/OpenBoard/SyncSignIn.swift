#if TEST_TOOLS
import AppKit
import CryptoKit
import OpenBoardCore
import Security
import SwiftUI

/// Private pilot for task edits on a disposable, linked copy.
@Observable
final class SyncSignIn {
    struct Session: Codable {
        let deviceId: String
        let accessToken: String
        let refreshToken: String
    }

    struct Device: Decodable, Identifiable {
        let id: String
        let name: String
        let current: Bool
    }

    struct Attempt: Decodable {
        let attemptId: String
        let browserUrl: URL
        let expiresIn: Int
    }

    struct Completion: Decodable {
        let status: String
        let credentials: Session?
    }

    struct Conflict: Identifiable {
        let id: String
        let taskId: String
        let fields: [String]
        let original: [String: Any]
        let local: [String: Any]
        let shared: [String: Any]

        var localNotes: String { local["notes"] as? String ?? "" }
        var sharedNotes: String { shared["notes"] as? String ?? "" }
        var originalNotes: String { original["notes"] as? String ?? "" }

        func summary(_ value: [String: Any]) -> String {
            fields.filter { $0 != "notes" }.map { key in
                let name = key.replacingOccurrences(of: "_", with: " ").capitalized
                let text = value[key] as? String ?? "—"
                return "\(name): \(text)"
            }.joined(separator: "\n")
        }
    }

    struct StructureConflict: Identifiable {
        let id: String
        let message: String
    }

    private struct Cursor: Decodable {
        let generation: String
        let cursor: Int
    }

    private struct Devices: Decodable { let devices: [Device] }
    private struct RequestFailure: Error {
        let status: Int
        var code: String? = nil
    }
    private struct ErrorReply: Decodable {
        struct Detail: Decodable { let code: String }
        let error: Detail
    }

    let origin: URL
    private let store: ProjectStore
    private(set) var linked = false
    private(set) var pendingCount = 0
    private(set) var conflicts: [Conflict] = []
    private(set) var structureConflicts: [StructureConflict] = []
    private(set) var needsRecovery = false
    private(set) var lastSync: Date?
    private(set) var syncError: String?
    private let keychainAccount: String
    private(set) var session: Session?
    private(set) var devices: [Device] = []
    private(set) var busy = false
    private(set) var waitingForBrowser = false
    private(set) var error: String?
    @ObservationIgnored private var signInTask: Task<Void, Never>?

    static var testOrigin: URL? {
        guard let text = ProcessInfo.processInfo.environment["OPENBOARD_SYNC_TEST_ORIGIN"],
              let url = URL(string: text), let host = url.host, !host.isEmpty,
              url.user == nil, url.password == nil, url.query == nil, url.fragment == nil,
              url.path.isEmpty || url.path == "/" else { return nil }
        if url.scheme == "https" || (url.scheme == "http" && ["localhost", "127.0.0.1", "::1"].contains(host)) {
            return url
        }
        return nil
    }

    init(origin: URL, storePath: String, store: ProjectStore) {
        self.origin = origin
        self.store = store
        keychainAccount = Self.encodedDigest(origin.absoluteString + "\n" + storePath)
        var query = keychainItem
        query[kSecReturnData as String] = true
        var item: CFTypeRef?
        if SecItemCopyMatching(query as CFDictionary, &item) == errSecSuccess, let data = item as? Data {
            session = try? Self.decoder.decode(Session.self, from: data)
        }
        updateQueueDisplay()
    }

    func signIn() {
        guard !busy else { return }
        busy = true
        error = nil
        signInTask = Task {
            defer {
                busy = false
                waitingForBrowser = false
                signInTask = nil
            }
            do {
                let verifier = Self.encodedDigest(UUID().uuidString + UUID().uuidString)
                let attempt: Attempt = try await json(
                    "v1/auth/attempts",
                    body: ["device_name": Host.current().localizedName ?? "Mac", "verifier_digest": Self.encodedDigest(verifier)]
                )
                try Task.checkCancellation()
                let browserUrl = attempt.browserUrl
                guard browserUrl.scheme == origin.scheme, browserUrl.host == origin.host, browserUrl.port == origin.port,
                      browserUrl.user == nil, browserUrl.password == nil, browserUrl.path == "/v1/auth/google/start",
                      NSWorkspace.shared.open(browserUrl) else {
                    throw RequestFailure(status: 0)
                }
                waitingForBrowser = true
                let deadline = ContinuousClock.now + .seconds(min(300, max(0, attempt.expiresIn)))
                while ContinuousClock.now < deadline {
                    let result: Completion = try await json(
                        "v1/auth/finish", body: ["attempt_id": attempt.attemptId, "verifier": verifier]
                    )
                    if result.status == "complete", let credentials = result.credentials {
                        do {
                            try Task.checkCancellation()
                            try save(credentials)
                        } catch {
                            // A device session may have been issued just as the owner cancelled.
                            _ = try? await request("v1/auth/sign-out", method: "POST", access: credentials.accessToken)
                            throw error
                        }
                        waitingForBrowser = false
                        try await loadDevices()
                        return
                    }
                    guard result.status == "pending" else { break }
                    try await Task.sleep(for: .seconds(2))
                }
                error = "Sign-in expired. Try again."
            } catch is CancellationError {
                error = nil
            } catch {
                if !Task.isCancelled {
                    self.error = "Could not sign in. Check that you are using the Google account configured for OpenBoard."
                }
            }
        }
    }

    func cancel() {
        signInTask?.cancel()
    }

    func refreshDevices() async {
        guard !busy, session != nil else { return }
        busy = true
        defer { busy = false }
        error = nil
        do {
            try await loadDevices()
        } catch {
            handle(error)
        }
    }

    func remove(_ device: Device) async {
        guard !busy, !device.current else { return }
        busy = true
        defer { busy = false }
        error = nil
        do {
            guard UUID(uuidString: device.id) != nil else { throw RequestFailure(status: 0) }
            _ = try await authorized("v1/devices/\(device.id)/revoke", method: "POST")
            try await loadDevices()
        } catch {
            handle(error)
        }
    }

    func signOut() async {
        guard !busy, session != nil else { return }
        busy = true
        defer { busy = false }
        error = nil
        do {
            _ = try await authorized("v1/auth/sign-out", method: "POST")
        } catch {
            if (error as? RequestFailure)?.status != 401 {
                self.error = "Signed out on this Mac. If needed, remove this device from another connected Mac."
            }
        }
        clear()
    }

    var syncStatus: String {
        if linked && session == nil { return "Sync access lost" }
        if needsRecovery { return "Review server recovery" }
        if !conflicts.isEmpty || !structureConflicts.isEmpty { return "Changes to review" }
        if syncError != nil { return "Sync paused" }
        if pendingCount > 0 { return "Pending sync" }
        if linked { return lastSync == nil ? "Waiting to sync" : "Up to date" }
        return session == nil ? "Off" : "Signed in"
    }

    func linkEmptyStore() async -> Bool {
        guard !busy, session != nil, !linked else { return false }
        busy = true
        defer { busy = false }
        error = nil
        do {
            let data = try await authorized("v1/sync/snapshot", method: "GET")
            try store.syncPilotLink(snapshot: String(decoding: data, as: UTF8.self))
            updateQueueDisplay()
            return true
        } catch let failure as RequestFailure {
            handle(failure)
        } catch {
            self.error = error.userMessage
        }
        return false
    }

    /// The pilot sends only a task's head edit. It pulls before retrying, and the core
    /// keeps a pending edit or conflict in SQLite across app and network interruptions.
    func syncOnce() async -> Bool {
        updateQueueDisplay()
        guard linked, !busy, session != nil, !needsRecovery else { return false }
        busy = true
        defer { busy = false; updateQueueDisplay() }
        do {
            let start = try linkedCursor()
            try await pull(after: start)
            for record in try pendingRecords(forPush: true) where record["conflict"] is NSNull {
                try Task.checkCancellation()
                guard let mutation = record["mutation"] as? [String: Any],
                      let mutationId = mutation["id"] as? String else { throw RequestFailure(status: 0) }
                let data = try JSONSerialization.data(withJSONObject: mutation)
                let receipt: [String: Any]
                do {
                    let reply = try await authorized("v1/sync/push", method: "POST", body: data)
                    guard let object = try JSONSerialization.jsonObject(with: reply) as? [String: Any] else {
                        throw RequestFailure(status: 0)
                    }
                    receipt = object
                } catch let failure as RequestFailure where failure.status == 422 || failure.code == "sync_dependency_missing" {
                    receipt = [
                        "duplicate": false,
                        "outcome": ["status": "stale_structure",
                                    "message": "The service could not apply this change. The draft is still saved on this Mac."],
                    ]
                }
                let completion = try JSONSerialization.data(withJSONObject: ["mutation_id": mutationId, "receipt": receipt])
                try store.syncPilotReceipt(completion: String(decoding: completion, as: UTF8.self))
            }
            try await pull(after: linkedCursor())
            lastSync = Date()
            syncError = nil
            return start.cursor != (try linkedCursor().cursor)
        } catch is CancellationError {
            return false
        } catch let failure as RequestFailure {
            if failure.status == 401 { handle(failure) }
            if failure.code == "generation_changed" { needsRecovery = true }
            syncError = needsRecovery ? "The shared dataset changed. Pending work is still saved here." :
                "Sync could not reach the service or finish this batch. Pending work is still saved here."
        } catch {
            syncError = error.userMessage
        }
        return false
    }

    func exportRecovery(saved: Bool) {
        do {
            let content = try store.syncPilotRecoveryCopy(saved: saved)
            let panel = NSSavePanel()
            panel.nameFieldStringValue = "OpenBoard Sync Recovery.json"
            guard panel.runModal() == .OK, let url = panel.url else { return }
            try Data(content.utf8).write(to: url, options: .atomic)
        } catch {
            syncError = error.userMessage
        }
    }

    func adoptRecoveredCopy() async -> Bool {
        guard needsRecovery, !busy, session != nil else { return false }
        busy = true
        defer { busy = false; updateQueueDisplay() }
        do {
            let data = try await authorized("v1/sync/snapshot", method: "GET")
            try store.syncPilotRecover(snapshot: String(decoding: data, as: UTF8.self))
            needsRecovery = false
            syncError = nil
            return true
        } catch {
            syncError = error.userMessage
            return false
        }
    }

    func keepSharedStructure(_ conflict: StructureConflict) -> Bool {
        do {
            try store.syncPilotKeepSharedStructure(mutationId: conflict.id)
            updateQueueDisplay()
            return true
        } catch {
            syncError = error.userMessage
            return false
        }
    }

    func resolve(_ conflict: Conflict, useLocal: Bool, mergedNotes: String? = nil) -> Bool {
        do {
            var choice: [String: Any] = ["mutation_id": conflict.id, "use_local": useLocal, "expected": conflict.shared]
            if let mergedNotes { choice["merged_notes"] = mergedNotes }
            let data = try JSONSerialization.data(withJSONObject: choice)
            try store.syncPilotResolve(resolution: String(decoding: data, as: UTF8.self))
            updateQueueDisplay()
            return true
        } catch {
            syncError = error.userMessage
            return false
        }
    }

    private func linkedCursor() throws -> Cursor {
        try Self.decoder.decode(Cursor.self, from: Data(try store.syncPilotState().utf8))
    }

    private func pendingRecords(forPush: Bool = false) throws -> [[String: Any]] {
        let pending = try forPush ? store.syncPilotPendingForPush() : store.syncPilotPending()
        let data = Data(pending.utf8)
        guard let records = try JSONSerialization.jsonObject(with: data) as? [[String: Any]] else {
            throw RequestFailure(status: 0)
        }
        return records
    }

    private func updateQueueDisplay() {
        linked = (try? linkedCursor()) != nil
        guard linked, let records = try? pendingRecords() else { return }
        pendingCount = (try? Int(store.syncPilotPendingCount())) ?? records.count
        structureConflicts = records.compactMap { row in
            guard let mutation = row["mutation"] as? [String: Any], let id = mutation["id"] as? String,
                  let issue = row["conflict"] as? [String: Any], let status = issue["status"] as? String,
                  status != "conflict" else { return nil }
            let message = issue["message"] as? String ?? (status == "deleted" ?
                "The shared item was deleted. Your edit is still saved here." : "The shared item identity changed.")
            return StructureConflict(id: id, message: message)
        }
        conflicts = records.compactMap { row in
            guard let mutation = row["mutation"] as? [String: Any],
                  let action = mutation["action"] as? [String: Any],
                  let id = mutation["id"] as? String, let taskId = action["task_id"] as? String,
                  let issue = row["conflict"] as? [String: Any], let fields = issue["fields"] as? [String],
                  let original = action["original"] as? [String: Any],
                  let proposed = action["proposed"] as? [String: Any],
                  let shared = issue["current"] as? [String: Any] else { return nil }
            return Conflict(id: id, taskId: taskId, fields: fields, original: original, local: proposed, shared: shared)
        }
    }

    private func pull(after start: Cursor) async throws {
        var after = start.cursor
        for _ in 0..<12 {
            let page = try await authorized("v1/sync/pull", method: "GET", query: [
                URLQueryItem(name: "generation", value: start.generation),
                URLQueryItem(name: "after", value: String(after)),
            ])
            let next = try Self.decoder.decode(Cursor.self, from: page)
            try store.syncPilotApply(page: String(decoding: page, as: UTF8.self))
            if next.cursor == after { return }
            after = next.cursor
        }
        // Continue the bounded catch-up on the next timer tick rather than pushing against a stale base.
        throw RequestFailure(status: 0)
    }

    private func loadDevices() async throws {
        let data = try await authorized("v1/devices", method: "GET")
        devices = try Self.decoder.decode(Devices.self, from: data).devices
    }

    private func authorized(_ path: String, method: String, body: Data? = nil, query: [URLQueryItem] = []) async throws -> Data {
        guard let session else { throw RequestFailure(status: 401) }
        do {
            return try await request(path, method: method, access: session.accessToken, body: body, query: query)
        } catch let failure as RequestFailure where failure.status == 401 {
            let renewed: Session = try await json("v1/auth/refresh", body: ["refresh_token": session.refreshToken])
            try save(renewed)
            return try await request(path, method: method, access: renewed.accessToken, body: body, query: query)
        }
    }

    private func json<T: Decodable>(_ path: String, body: [String: String]) async throws -> T {
        let data = try await request(path, method: "POST", body: JSONEncoder().encode(body))
        return try Self.decoder.decode(T.self, from: data)
    }

    private func request(_ path: String, method: String, access: String? = nil, body: Data? = nil, query: [URLQueryItem] = []) async throws -> Data {
        let endpoint = origin.appending(path: path).appending(queryItems: query)
        var request = URLRequest(url: endpoint)
        request.httpMethod = method
        request.timeoutInterval = 10
        request.httpBody = body
        if body != nil { request.setValue("application/json", forHTTPHeaderField: "Content-Type") }
        if let access { request.setValue("Bearer \(access)", forHTTPHeaderField: "Authorization") }
        let (data, response) = try await Self.network.data(for: request)
        let status = (response as? HTTPURLResponse)?.statusCode ?? 0
        guard (200..<300).contains(status) else {
            let code = (try? Self.decoder.decode(ErrorReply.self, from: data))?.error.code
            throw RequestFailure(status: status, code: code)
        }
        return data
    }

    private func handle(_ error: Error) {
        if (error as? RequestFailure)?.status == 401 {
            clear()
            self.error = "Sync access has ended. Your work is still saved on this Mac."
        } else {
            self.error = "The sync server is unavailable. Your work is still saved on this Mac."
        }
    }

    private var keychainItem: [String: Any] {
        [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: "OpenBoard.Sync.Pilot",
            kSecAttrAccount as String: keychainAccount,
        ]
    }

    private func save(_ session: Session) throws {
        let data = try Self.encoder.encode(session)
        let status = SecItemUpdate(keychainItem as CFDictionary, [kSecValueData: data] as CFDictionary)
        if status == errSecItemNotFound {
            var item = keychainItem
            item[kSecValueData as String] = data
            guard SecItemAdd(item as CFDictionary, nil) == errSecSuccess else { throw RequestFailure(status: 0) }
        } else if status != errSecSuccess {
            throw RequestFailure(status: 0)
        }
        self.session = session
    }

    private func clear() {
        let outcome = SecItemDelete(keychainItem as CFDictionary)
        if outcome != errSecSuccess && outcome != errSecItemNotFound {
            error = "OpenBoard could not remove the saved session from Keychain."
        }
        session = nil
        devices = []
    }

    private static func encodedDigest(_ input: String) -> String {
        Data(SHA256.hash(data: Data(input.utf8))).base64EncodedString()
            .replacingOccurrences(of: "+", with: "-")
            .replacingOccurrences(of: "/", with: "_")
            .replacingOccurrences(of: "=", with: "")
    }

    private static let encoder: JSONEncoder = {
        let encoder = JSONEncoder()
        encoder.keyEncodingStrategy = .convertToSnakeCase
        return encoder
    }()

    private static let decoder: JSONDecoder = {
        let decoder = JSONDecoder()
        decoder.keyDecodingStrategy = .convertFromSnakeCase
        return decoder
    }()

    private static let network = URLSession(
        configuration: .ephemeral,
        delegate: NoRedirects(),
        delegateQueue: nil
    )
}

private final class NoRedirects: NSObject, URLSessionTaskDelegate, Sendable {
    nonisolated func urlSession(
        _ session: URLSession, task: URLSessionTask,
        willPerformHTTPRedirection response: HTTPURLResponse, newRequest request: URLRequest,
        completionHandler: @escaping @Sendable (URLRequest?) -> Void
    ) {
        completionHandler(nil)
    }
}

struct SyncSignInSettings: View {
    let signIn: SyncSignIn
    let onLinked: () -> Void
    @ViewState private var deviceToRemove: SyncSignIn.Device?
    @ViewState private var structureToDiscard: SyncSignIn.StructureConflict?
    @ViewState private var confirmRecovery = false

    var body: some View {
        Section {
            if signIn.waitingForBrowser {
                LabeledContent("Status", value: "Waiting for Google")
                Text("Finish signing in in your browser. OpenBoard will pick up when you return.")
                    .foregroundStyle(.secondary)
                Button("Cancel") { signIn.cancel() }
            } else if signIn.session != nil {
                LabeledContent("Status", value: signIn.syncStatus)
                if signIn.linked {
                    LabeledContent("Pending changes", value: String(signIn.pendingCount))
                    if let last = signIn.lastSync { LabeledContent("Last sync", value: last.formatted()) }
                    if signIn.needsRecovery {
                        Text("The server was restored. Your pending edits are still on this Mac.")
                            .foregroundStyle(.secondary)
                        Button("Export Current Recovery Copy…") { signIn.exportRecovery(saved: false) }
                        Button("Use Restored Server Copy…") { confirmRecovery = true }
                    }
                    ForEach(signIn.structureConflicts) { issue in
                        LabeledContent(issue.message) {
                            Button("Keep Shared Version…") { structureToDiscard = issue }
                        }
                    }
                    Button("Export Saved Recovery Copy…") { signIn.exportRecovery(saved: true) }
                } else {
                    Button("Download Pilot Copy") {
                        Task { if await signIn.linkEmptyStore() { onLinked() } }
                    }
                    .disabled(signIn.busy)
                }
                ForEach(signIn.devices) { device in
                    LabeledContent(device.name) {
                        if device.current {
                            Text("This Mac").foregroundStyle(.secondary)
                        } else {
                            Button("Remove…") { deviceToRemove = device }
                                .disabled(signIn.busy)
                        }
                    }
                }
                Button("Sign Out") { Task { await signIn.signOut() } }
                    .disabled(signIn.busy)
            } else {
                LabeledContent("Status", value: "Off")
                Button("Sign in with Google") { signIn.signIn() }
                    .disabled(signIn.busy)
            }
            if let error = signIn.error ?? signIn.syncError {
                Text(error).foregroundStyle(.secondary)
            }
        } header: {
            Text("Sync pilot")
        } footer: {
            Text("Sync is available in an empty, disposable store. Labels, modules, and lane setup remain read-only.")
                .foregroundStyle(.secondary)
        }
        .task { await signIn.refreshDevices() }
        .confirmationDialog("Use restored server copy?", isPresented: $confirmRecovery) {
            Button("Save Recovery Copy and Use Server Version") {
                Task { if await signIn.adoptRecoveredCopy() { onLinked() } }
            }
            Button("Cancel", role: .cancel) {}
        } message: {
            Text("OpenBoard keeps the current workspace and pending edits in a recovery copy. It will not replay them automatically.")
        }
        .confirmationDialog("Keep the shared version?", isPresented: Binding(
            get: { structureToDiscard != nil },
            set: { if !$0 { structureToDiscard = nil } }
        ), presenting: structureToDiscard) { issue in
            Button("Save Draft and Keep Shared") {
                if signIn.keepSharedStructure(issue) { onLinked() }
            }
            Button("Cancel", role: .cancel) {}
        } message: { _ in
            Text("Local changes for this item will be saved in a recovery copy before the shared version is shown.")
        }
        .alert("Remove this device?", isPresented: Binding(
            get: { deviceToRemove != nil },
            set: { if !$0 { deviceToRemove = nil } }
        ), presenting: deviceToRemove) { device in
            Button("Remove Device", role: .destructive) { Task { await signIn.remove(device) } }
            Button("Cancel", role: .cancel) {}
        } message: { device in
            Text("\(device.name) will lose server access. Work already on that Mac stays there.")
        }
    }
}
#endif
