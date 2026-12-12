import AppKit
import SwiftUI

@main
struct ZipShellApp: App {
    @NSApplicationDelegateAdaptor(ShellDelegate.self) private var delegate
    @StateObject private var session = BrowserSession()

    var body: some Scene {
        WindowGroup {
            BrowserWindowView(session: session)
                .frame(minWidth: 900, minHeight: 600)
        }
        .windowStyle(.hiddenTitleBar)
        .commands {
            ShellCommands(session: session)
        }
    }
}

/// macOS lifecycle for the shell.
final class ShellDelegate: NSObject, NSApplicationDelegate {
    func applicationDidFinishLaunching(_ notification: Notification) {
        // `--smoke` checks the C ABI and exits, so CI needs no window server.
        if CommandLine.arguments.contains("--smoke") {
            exit(Smoke.run())
        }

        NSApplication.shared.setActivationPolicy(.regular)
        NSApplication.shared.activate(ignoringOtherApps: true)
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
        true
    }
}

/// Menu bar commands.
///
/// The shortcuts mirror Chrome: new tab, open location, close tab.
struct ShellCommands: Commands {
    let session: BrowserSession

    var body: some Commands {
        CommandGroup(replacing: .newItem) {
            Button("New Tab") {
                session.newTab()
            }
            .keyboardShortcut("t")

            Button("Open Location") {
                session.focusOmnibox()
            }
            .keyboardShortcut("l")
        }

        CommandGroup(after: .newItem) {
            Button("Back") {
                session.activeTab?.goBack()
            }
            .keyboardShortcut("[")

            Button("Forward") {
                session.activeTab?.goForward()
            }
            .keyboardShortcut("]")

            Button("Reload") {
                session.activeTab?.reload()
            }
            .keyboardShortcut("r")

            Divider()

            Button("Close Tab") {
                session.closeActiveTab()
            }
            .keyboardShortcut("w")
        }
    }
}
