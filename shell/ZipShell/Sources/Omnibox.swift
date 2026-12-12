import SwiftUI

/// Chrome-style address field.
///
/// The field shows the URL the engine reports. It does not pretend to load:
/// submitting records the URL in the engine, and the document stays empty
/// until page loading lands in milestone M1.
struct Omnibox: View {
    @ObservedObject var session: BrowserSession
    @FocusState.Binding var isFocused: Bool

    @State private var text = ""

    var body: some View {
        HStack(spacing: 6) {
            Image(systemName: "lock")
                .font(.system(size: 10))
                .foregroundStyle(.secondary)

            TextField("Search or enter address", text: $text)
                .textFieldStyle(.plain)
                .font(.system(size: 13))
                .focused($isFocused)
                .onSubmit {
                    session.navigateActiveTab(to: text)
                    isFocused = false
                }
        }
        .padding(.horizontal, 10)
        .frame(height: 28)
        .background(
            Capsule().fill(Color(nsColor: .textBackgroundColor))
        )
        .overlay(
            Capsule().strokeBorder(Color(nsColor: .separatorColor), lineWidth: 1)
        )
        .onAppear {
            syncText()
        }
        .onChange(of: session.activeTabID) { _, _ in
            syncText()
        }
        .onChange(of: session.activeTab?.url) { _, _ in
            guard !isFocused else {
                return
            }
            syncText()
        }
    }

    private func syncText() {
        text = session.activeTab?.url ?? ""
    }
}
