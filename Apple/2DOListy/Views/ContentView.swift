import SwiftUI
import WebKit

struct ContentView: View {
    @StateObject private var bridge = JSBridge()

    var body: some View {
        Group {
            if let url = Bundle.main.url(forResource: "index", withExtension: "html", subdirectory: "WebDist") {
                #if os(iOS)
                WebViewContainerIOS(url: url, bridge: bridge)
                    .edgesIgnoringSafeArea(.all)
                #else
                WebViewContainer(url: url, bridge: bridge)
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
    }
}
