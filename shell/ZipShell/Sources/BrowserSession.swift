import CZip
import Combine
import Foundation

/// The engine and the open tabs of one window.
///
/// One session owns the engine handle. A new tab opens one page on it; closing
/// a tab releases that page. The session is single-threaded: create it and use
/// it on the main thread.
final class BrowserSession: ObservableObject {
    private var engine: OpaquePointer?

    /// Open tabs, left to right.
    @Published private(set) var tabs: [BrowserTab] = []

    /// The tab whose page the window shows.
    @Published private(set) var activeTabID: UUID?

    /// Counts requests to focus the omnibox. The window watches it.
    @Published private(set) var omniboxFocusRequest = 0

    init() {
        engine = zip_engine_create()
        newTab()
    }

    deinit {
        for tab in tabs {
            tab.close()
        }
        tabs.removeAll()
        if let engine {
            zip_engine_destroy(engine)
        }
    }

    /// The tab the window shows, or nil when no tab is open.
    var activeTab: BrowserTab? {
        guard let activeTabID else {
            return nil
        }
        return tabs.first { $0.id == activeTabID }
    }

    /// Opens a new tab at `about:blank` and makes it active.
    ///
    /// Does nothing when the engine could not be created.
    func newTab() {
        guard let engine else {
            return
        }

        // The tab exists before the page so the callback can point at it.
        let tab = BrowserTab()
        var callbacks = zip_callbacks()
        callbacks.user_data = Unmanaged.passUnretained(tab).toOpaque()
        callbacks.url_changed = tabURLChanged

        var status: zip_status = ZIP_STATUS_OK
        let page = zip_engine_open_page(engine, nil, callbacks, &status)
        guard let page, status == ZIP_STATUS_OK else {
            return
        }

        tab.attach(page: page)
        tabs.append(tab)
        activeTabID = tab.id
    }

    /// Makes `id` the active tab.
    func selectTab(id: UUID) {
        guard tabs.contains(where: { $0.id == id }) else {
            return
        }
        activeTabID = id
    }

    /// Closes `id` and releases its page.
    func closeTab(id: UUID) {
        guard let index = tabs.firstIndex(where: { $0.id == id }) else {
            return
        }
        let tab = tabs.remove(at: index)
        tab.close()

        guard activeTabID == id else {
            return
        }
        guard !tabs.isEmpty else {
            activeTabID = nil
            return
        }
        let next = index < tabs.count ? index : tabs.count - 1
        activeTabID = tabs[next].id
    }

    /// Closes the active tab.
    func closeActiveTab() {
        guard let activeTabID else {
            return
        }
        closeTab(id: activeTabID)
    }

    /// Navigates the active tab to `text`.
    ///
    /// The engine records the URL. The document stays empty until page loading
    /// lands in milestone M1.
    func navigateActiveTab(to text: String) {
        activeTab?.navigate(to: text)
    }

    /// Asks the window to put the keyboard focus in the omnibox.
    func focusOmnibox() {
        omniboxFocusRequest += 1
    }
}
