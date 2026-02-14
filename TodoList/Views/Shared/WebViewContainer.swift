import SwiftUI
import WebKit

#if os(macOS)
struct WebViewContainer: NSViewRepresentable {
    let url: URL
    @ObservedObject var bridge: JSBridge
    
    func makeNSView(context: Context) -> WKWebView {
        let config = WKWebViewConfiguration()
        
        // Add Script Message Handler
        config.userContentController.add(context.coordinator, name: "nativeApp")
        
        let webView = WKWebView(frame: .zero, configuration: config)
        
        // Debugging
        // isInspectable requires macOS 13.3+ SDK which might not be available
        // if #available(macOS 13.3, iOS 16.4, *) {
        //    webView.isInspectable = true
        // }
        
        return webView
    }
    
    func updateNSView(_ nsView: WKWebView, context: Context) {
        let request = URLRequest(url: url)
        if nsView.url == nil {
            nsView.load(request)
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
                parent.bridge.handleMessage(body, webView: message.webView)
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
        let webView = WKWebView(frame: .zero, configuration: config)
        // if #available(iOS 16.4, *) {
        //     webView.isInspectable = true
        // }
        return webView
    }
    
    func updateUIView(_ uiView: WKWebView, context: Context) {
        let request = URLRequest(url: url)
        if uiView.url == nil {
            uiView.load(request)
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
                parent.bridge.handleMessage(body, webView: message.webView)
            }
        }
    }
}
#endif
