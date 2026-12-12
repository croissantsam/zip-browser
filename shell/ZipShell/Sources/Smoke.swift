import CZip
import Foundation

/// Runs the engine through the C ABI without opening a window.
///
/// `./build.sh --smoke` runs this. It proves that the shell links against the
/// Rust library, that tabs open and close, and that navigation reaches the
/// tab that owns the page.
enum Smoke {
    static func run() -> Int32 {
        guard zip_abi_version() == ZIP_ABI_VERSION else {
            report("unexpected ABI version \(zip_abi_version())")
            return 1
        }

        let session = BrowserSession()
        guard let tab = session.activeTab else {
            report("no tab opened")
            return 1
        }

        guard tab.url == "about:blank" else {
            report("new tab is at \(tab.url), expected about:blank")
            return 1
        }

        tab.navigate(to: "https://example.com/")
        guard tab.url == "https://example.com/" else {
            report("navigation did not reach the shell")
            return 1
        }

        guard tab.canGoBack else {
            report("back is disabled after navigation")
            return 1
        }

        tab.goBack()
        guard tab.url == "about:blank", tab.canGoForward else {
            report("back did not move the page")
            return 1
        }

        tab.goForward()
        guard tab.url == "https://example.com/" else {
            report("forward did not move the page")
            return 1
        }

        tab.reload()
        guard tab.url == "https://example.com/" else {
            report("reload changed the URL")
            return 1
        }

        session.newTab()
        guard session.tabs.count == 2 else {
            report("second tab did not open")
            return 1
        }

        session.closeActiveTab()
        guard session.tabs.count == 1, session.activeTab?.url == "https://example.com/" else {
            report("closing a tab did not select the remaining tab")
            return 1
        }

        print("smoke: ok (abi \(zip_abi_version()), tabs \(session.tabs.count))")
        return 0
    }

    private static func report(_ message: String) {
        FileHandle.standardError.write(Data("smoke: \(message)\n".utf8))
    }
}
