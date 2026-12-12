import AppKit
import SwiftUI

/// Chrome-style toolbar: navigation, omnibox, page menu.
struct BrowserToolbar: View {
    @ObservedObject var session: BrowserSession
    @FocusState.Binding var omniboxFocused: Bool

    var body: some View {
        HStack(spacing: 10) {
            if let tab = session.activeTab {
                NavigationControls(tab: tab)
            } else {
                NoTabNavigationControls()
            }

            Omnibox(session: session, isFocused: $omniboxFocused)

            Menu {
                Button("New Tab") {
                    session.newTab()
                }
                Button("Close Tab") {
                    session.closeActiveTab()
                }
                .disabled(session.activeTab == nil)
                Divider()
                Button("Open Location") {
                    session.focusOmnibox()
                }
                Divider()
                Button("About Zip") {
                    NSApplication.shared.orderFrontStandardAboutPanel(nil)
                }
            } label: {
                Image(systemName: "ellipsis")
                    .font(.system(size: 13, weight: .semibold))
                    .frame(width: 26, height: 26)
                    .contentShape(Rectangle())
            }
            .menuStyle(.borderlessButton)
            .menuIndicator(.hidden)
            .frame(width: 26)
            .help("Customize and control Zip")
        }
        .padding(.horizontal, 10)
        .frame(height: 44)
    }
}

/// Back, forward, reload and home for one tab.
///
/// Each button follows the state the engine reports. Reload resets the
/// document; page loading arrives in milestone M1.
struct NavigationControls: View {
    @ObservedObject var tab: BrowserTab

    var body: some View {
        HStack(spacing: 10) {
            NavigationButton(
                systemName: "chevron.backward",
                help: "Back (⌘[)",
                action: tab.goBack
            )
            .disabled(!tab.canGoBack)

            NavigationButton(
                systemName: "chevron.forward",
                help: "Forward (⌘])",
                action: tab.goForward
            )
            .disabled(!tab.canGoForward)

            NavigationButton(
                systemName: "arrow.clockwise",
                help: "Reload (⌘R)",
                action: tab.reload
            )
            .disabled(!tab.isOpen)

            NavigationButton(systemName: "house", help: "Go to about:blank") {
                tab.navigate(to: "about:blank")
            }
            .disabled(!tab.isOpen)
        }
    }
}

/// The same controls, disabled, when no tab is open.
struct NoTabNavigationControls: View {
    var body: some View {
        HStack(spacing: 10) {
            ForEach(
                ["chevron.backward", "chevron.forward", "arrow.clockwise", "house"],
                id: \.self
            ) { systemName in
                NavigationButton(systemName: systemName, help: "No open tab") {}
                    .disabled(true)
            }
        }
    }
}

/// A fixed-size toolbar button.
struct NavigationButton: View {
    let systemName: String
    let help: String
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            Image(systemName: systemName)
                .font(.system(size: 13, weight: .medium))
                .frame(width: 28, height: 28)
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .help(help)
    }
}
