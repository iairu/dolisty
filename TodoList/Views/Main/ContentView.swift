import SwiftUI
import WebKit

struct ContentView: View {
    @StateObject private var bridge = JSBridge()
    
    @Environment(\.openWindow) private var openWindow
    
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
                Text("Error: WebDist/index.html not found.")
                    .toolbar {
                        ToolbarItem {
                            Button("Retry") {
                                // Trigger finding bundle again? (Needs state change usually)
                            }
                        }
                    }
            }
        }
        .onReceive(NotificationCenter.default.publisher(for: NSNotification.Name("OpenQuickAdd"))) { _ in
            #if os(macOS)
            openWindow(id: "quick-add")
            #endif
        }
    }
}
