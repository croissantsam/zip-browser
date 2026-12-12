import CZip
import Combine
import Foundation

/// Copies a string returned by the C ABI and releases the Rust buffer.
func takeString(_ string: zip_string) -> String {
    defer { zip_string_free(string) }
    guard let data = string.data, string.len > 0 else {
        return ""
    }
    let bytes = UnsafeRawPointer(data).assumingMemoryBound(to: UInt8.self)
    return String(
        decoding: UnsafeBufferPointer(start: bytes, count: string.len),
        as: UTF8.self
    )
}

/// C callback: the engine reports a new page URL for `userData`.
///
/// The engine gives the string to the callee, so it is freed here.
func tabURLChanged(_ userData: UnsafeMutableRawPointer?, _ url: zip_string) {
    let text = takeString(url)
    guard let userData else {
        return
    }
    let tab = Unmanaged<BrowserTab>.fromOpaque(userData).takeUnretainedValue()
    tab.didChangeURL(to: text)
}

/// One tab and its engine page.
///
/// The tab owns the page handle. It mirrors the URL and title the engine
/// reports and forwards navigation. It holds no document state of its own.
final class BrowserTab: ObservableObject, Identifiable {
    let id = UUID()

    /// The page URL the engine reports.
    @Published private(set) var url = ""

    /// The page title the engine reports. Empty until loading lands.
    @Published private(set) var title = ""

    /// True when the engine reports an older history entry.
    @Published private(set) var canGoBack = false

    /// True when the engine reports a newer history entry.
    @Published private(set) var canGoForward = false

    private var page: OpaquePointer?

    /// True while the tab owns a live page handle.
    var isOpen: Bool {
        page != nil
    }

    /// The text the tab strip shows.
    ///
    /// A document title wins once the engine reports one.
    var label: String {
        if !title.isEmpty {
            return title
        }
        if !url.isEmpty {
            return shortened(url)
        }
        return "New Tab"
    }

    deinit {
        close()
    }

    /// Takes ownership of an open page handle.
    func attach(page: OpaquePointer) {
        self.page = page
        url = readURL() ?? ""
        refreshHistoryState()
    }

    /// Navigates the page to `newURL`.
    ///
    /// Surrounding whitespace is removed; empty text is ignored.
    func navigate(to newURL: String) {
        let text = newURL.trimmingCharacters(in: .whitespacesAndNewlines)
        guard let page, !text.isEmpty else {
            return
        }
        let status = text.withCString { zip_page_navigate(page, $0) }
        if status != ZIP_STATUS_OK {
            let message = "zip: navigation rejected (status \(status))\n"
            FileHandle.standardError.write(Data(message.utf8))
        }
        refreshHistoryState()
    }

    /// Moves back one history entry. Does nothing when there is none.
    func goBack() {
        guard let page else {
            return
        }
        _ = zip_page_go_back(page)
        refreshHistoryState()
    }

    /// Moves forward one history entry. Does nothing when there is none.
    func goForward() {
        guard let page else {
            return
        }
        _ = zip_page_go_forward(page)
        refreshHistoryState()
    }

    /// Reloads the document. The URL and history stay the same.
    func reload() {
        guard let page else {
            return
        }
        _ = zip_page_reload(page)
        refreshHistoryState()
    }

    /// Releases the page. Safe to call twice.
    func close() {
        guard let page else {
            return
        }
        zip_page_close(page)
        self.page = nil
    }

    func didChangeURL(to newURL: String) {
        url = newURL
        refreshHistoryState()
    }

    private func refreshHistoryState() {
        guard let page else {
            canGoBack = false
            canGoForward = false
            return
        }
        canGoBack = zip_page_can_go_back(page)
        canGoForward = zip_page_can_go_forward(page)
    }

    private func readURL() -> String? {
        guard let page else {
            return nil
        }
        var out = zip_string()
        guard zip_page_url(page, &out) == ZIP_STATUS_OK else {
            return nil
        }
        return takeString(out)
    }

    /// Drops the scheme, the way the tab strip shows a URL.
    private func shortened(_ url: String) -> String {
        for prefix in ["https://", "http://"] where url.hasPrefix(prefix) {
            return String(url.dropFirst(prefix.count))
        }
        return url
    }
}
