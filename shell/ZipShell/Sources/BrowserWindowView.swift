import SwiftUI

/// The window: tab strip, toolbar and page surface.
///
/// The layout follows Chrome: one row of tabs over one row of controls, then
/// the page area. The window title stays hidden; the traffic lights sit over
/// the tab strip.
struct BrowserWindowView: View {
    @ObservedObject var session: BrowserSession
    @FocusState private var omniboxFocused: Bool

    var body: some View {
        VStack(spacing: 0) {
            TabStrip(session: session)
            BrowserToolbar(session: session, omniboxFocused: $omniboxFocused)
            Divider()
            pageSurface
        }
        .background(Color(nsColor: .windowBackgroundColor))
        .navigationTitle(session.activeTab?.label ?? "Zip")
        .onChange(of: session.omniboxFocusRequest) { _, _ in
            omniboxFocused = true
        }
    }

    @ViewBuilder
    private var pageSurface: some View {
        if session.activeTab?.isOpen == true {
            PageSurface()
                .frame(maxWidth: .infinity, maxHeight: .infinity)
        } else {
            NoTabsView(session: session)
        }
    }
}

/// Shown when every tab is closed.
struct NoTabsView: View {
    @ObservedObject var session: BrowserSession

    var body: some View {
        VStack(spacing: 14) {
            Text("Zip")
                .font(.system(size: 28, weight: .semibold))
            Button("New Tab") {
                session.newTab()
            }
            .keyboardShortcut("t")
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}
