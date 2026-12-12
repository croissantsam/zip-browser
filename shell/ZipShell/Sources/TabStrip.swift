import SwiftUI

/// The Chrome-style tab strip.
///
/// The strip scrolls sideways when tabs overflow the window width, so the
/// tab bar never clips a tab without a way to reach it.
struct TabStrip: View {
    @ObservedObject var session: BrowserSession

    var body: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            HStack(spacing: 2) {
                ForEach(session.tabs) { tab in
                    TabChip(
                        tab: tab,
                        isActive: tab.id == session.activeTabID,
                        select: { session.selectTab(id: tab.id) },
                        close: { session.closeTab(id: tab.id) }
                    )
                }

                Button {
                    session.newTab()
                } label: {
                    Image(systemName: "plus")
                        .font(.system(size: 12, weight: .medium))
                        .frame(width: 28, height: 28)
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .foregroundStyle(.secondary)
                .help("New Tab (⌘T)")
            }
            .padding(.horizontal, 2)
        }
        .padding(.leading, 76)
        .padding(.trailing, 8)
        .frame(height: 38)
    }
}

/// One tab: icon, label and close button.
struct TabChip: View {
    @ObservedObject var tab: BrowserTab
    let isActive: Bool
    let select: () -> Void
    let close: () -> Void

    @State private var hovering = false

    var body: some View {
        HStack(spacing: 6) {
            Image(systemName: "globe")
                .font(.system(size: 11))
                .foregroundStyle(.secondary)

            Text(tab.label)
                .font(.system(size: 12))
                .lineLimit(1)
                .truncationMode(.tail)

            Spacer(minLength: 2)

            Button(action: close) {
                Image(systemName: "xmark")
                    .font(.system(size: 9, weight: .bold))
                    .frame(width: 16, height: 16)
                    .background(
                        Circle().fill(
                            hovering ? Color(nsColor: .quaternaryLabelColor) : Color.clear
                        )
                    )
            }
            .buttonStyle(.plain)
            .foregroundStyle(.secondary)
            .opacity(hovering || isActive ? 1 : 0)
            .help("Close Tab (⌘W)")
        }
        .padding(.horizontal, 10)
        .frame(height: 30)
        .frame(minWidth: 120, maxWidth: 220)
        .background(
            RoundedRectangle(cornerRadius: 8)
                .fill(isActive ? Color(nsColor: .textBackgroundColor) : Color.clear)
        )
        .contentShape(Rectangle())
        .onTapGesture(perform: select)
        .onHover { hovering = $0 }
        .help(tab.url.isEmpty ? "New Tab" : tab.url)
    }
}
