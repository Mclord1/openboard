#if TEST_TOOLS
import SwiftUI

struct SyncConflictReview: View {
    let conflict: SyncSignIn.Conflict
    let pilot: SyncSignIn
    let close: () -> Void
    @ViewState private var editingMerge = false
    @ViewState private var confirmingDiscard = false
    @ViewState private var merged = ""
    @ViewState private var failed = false

    private var latest: SyncSignIn.Conflict {
        pilot.conflicts.first { $0.id == conflict.id } ?? conflict
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            Text("Review Task Conflict").font(.title2.bold())
            Text("Both versions are saved. Choose which changes to sync.")
                .foregroundStyle(.secondary)
            HStack(alignment: .top, spacing: 12) {
                version("This Mac", values: latest.local)
                version("Shared Version", values: latest.shared)
            }
            DisclosureGroup("Show Original") { version("Original", values: latest.original) }
            if editingMerge {
                Text("Combined Notes").font(.headline)
                TextEditor(text: $merged)
                    .frame(minHeight: 105)
                    .accessibilityLabel("Combined Notes")
            }
            if failed, let error = pilot.syncError {
                Text(error).foregroundStyle(.secondary)
            }
            HStack {
                Button("Decide Later", action: close).glassButton().keyboardShortcut(.cancelAction)
                Spacer()
                Button("Keep Shared Version") { confirmingDiscard = true }.glassButton()
                Button("Use This Mac's Version") { resolve(useLocal: true) }.glassButton()
                if latest.fields.contains("notes") {
                    Button(editingMerge ? "Save Combined Notes" : "Merge Notes…") {
                        if editingMerge {
                            resolve(useLocal: true, mergedNotes: merged)
                        } else {
                            merged = latest.localNotes
                            editingMerge = true
                        }
                    }
                    .glassButton(prominent: true)
                }
            }
        }
        .padding(22)
        .frame(width: 740)
        .confirmationDialog("Discard this Mac's conflicting edit?", isPresented: $confirmingDiscard) {
            Button("Keep Shared Version", role: .destructive) { resolve(useLocal: false) }
        }
    }

    private func version(_ title: String, values: [String: Any]) -> some View {
        GlassGroup {
            VStack(alignment: .leading, spacing: 6) {
                Text(title).font(.headline)
                let fields = latest.summary(values)
                if !fields.isEmpty { Text(fields).textSelection(.enabled) }
                if latest.fields.contains("notes") {
                    ScrollView {
                        Text(values["notes"] as? String ?? "")
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .textSelection(.enabled)
                    }
                    .frame(minHeight: 55, maxHeight: 150)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(12)
        }
    }

    private func resolve(useLocal: Bool, mergedNotes: String? = nil) {
        if pilot.resolve(latest, useLocal: useLocal, mergedNotes: mergedNotes) { close() }
        else { failed = true }
    }
}
#endif
