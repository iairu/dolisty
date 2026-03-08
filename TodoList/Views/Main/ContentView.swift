import SwiftUI
import WebKit

struct ContentView: View {
    @StateObject private var bridge = JSBridge()

    @Environment(\.openURL) private var openURL

    var body: some View {
        Group {
            if let url = Bundle.main.url(forResource: "index", withExtension: "html", subdirectory: "WebDist") {
                #if os(iOS)
                WebViewContainerIOS(url: url, bridge: bridge)
                    .edgesIgnoringSafeArea(.all)
                #else
                WebViewContainer(url: url, bridge: bridge)
                    .frame(minWidth: 800, minHeight: 600)
                    .edgesIgnoringSafeArea(.all)
                #endif
            } else {
                VStack(spacing: 20) {
                    Image(systemName: "exclamationmark.triangle")
                        .font(.system(size: 48))
                        .foregroundColor(.orange)
                    Text("WebDist/index.html not found")
                        .font(.headline)
                    Text("Please rebuild the web assets")
                        .font(.subheadline)
                        .foregroundColor(.secondary)
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
        }
        .onReceive(NotificationCenter.default.publisher(for: NSNotification.Name("OpenQuickAdd"))) { _ in
            #if os(macOS)
            if let url = URL(string: "todolist://quick-add") {
                openURL(url)
            }
            #endif
        }
    }
}
