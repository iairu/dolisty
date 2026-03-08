import SwiftUI
import WebKit

#if os(macOS)
struct WebViewContainer: NSViewRepresentable {
    let url: URL
    @ObservedObject var bridge: JSBridge

    func makeNSView(context: Context) -> WKWebView {
        let config = WKWebViewConfiguration()
        
        // Enable localStorage persistence
        config.websiteDataStore = .default()
        config.preferences.setValue(true, forKey: "allowFileAccessFromFileURLs")
        config.preferences.setValue(true, forKey: "localStorageEnabled")
        config.preferences.setValue(true, forKey: "offlineWebApplicationCachingEnabled")
        
        // Add Script Message Handler
        config.userContentController.add(context.coordinator, name: "nativeApp")

        let webView = WKWebView(frame: .zero, configuration: config)

        // Enable Developer Extras for debugging
        config.preferences.setValue(true, forKey: "developerExtrasEnabled")

        return webView
    }
    
    func updateNSView(_ nsView: WKWebView, context: Context) {
        if nsView.url == nil {
            if url.isFileURL {
                nsView.loadFileURL(url, allowingReadAccessTo: url.deletingLastPathComponent())
            } else {
                let request = URLRequest(url: url)
                nsView.load(request)
            }
        }
    }
    
    func makeCoordinator() -> Coordinator {
        Coordinator(self)
    }
    
    class Coordinator: NSObject, WKScriptMessageHandler {
        var parent: WebViewContainer
        
        init(_ parent: WebViewContainer) {
            self.parent = parent
        }
        
        func userContentController(_ userContentController: WKUserContentController, didReceive message: WKScriptMessage) {
            if message.name == "nativeApp", let body = message.body as? [String: Any] {
                Task { @MainActor in
                    parent.bridge.handleMessage(body, webView: message.webView)
                }
            }
        }
    }
}
#endif

// iOS Support
#if os(iOS)
import UIKit
struct WebViewContainerIOS: UIViewRepresentable {
    let url: URL
    @ObservedObject var bridge: JSBridge
    
    func makeUIView(context: Context) -> WKWebView {
        let config = WKWebViewConfiguration()
        config.userContentController.add(context.coordinator, name: "nativeApp")
        config.preferences.setValue(true, forKey: "allowFileAccessFromFileURLs")
        let webView = WKWebView(frame: .zero, configuration: config)
        return webView
    }
    
    func updateUIView(_ uiView: WKWebView, context: Context) {
        if uiView.url == nil {
            if url.isFileURL {
                uiView.loadFileURL(url, allowingReadAccessTo: url.deletingLastPathComponent())
            } else {
                let request = URLRequest(url: url)
                uiView.load(request)
            }
        }
    }
    
    func makeCoordinator() -> Coordinator {
        Coordinator(self)
    }
    
    class Coordinator: NSObject, WKScriptMessageHandler {
        var parent: WebViewContainerIOS
        
        init(_ parent: WebViewContainerIOS) {
            self.parent = parent
        }
        
        func userContentController(_ userContentController: WKUserContentController, didReceive message: WKScriptMessage) {
            if message.name == "nativeApp", let body = message.body as? [String: Any] {
                Task { @MainActor in
                    parent.bridge.handleMessage(body, webView: message.webView)
                }
            }
        }
    }
}
#endif
