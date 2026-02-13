import SwiftUI

class HapticManager {
    static let shared = HapticManager()
    
    private init() {}
    
    enum NotificationType {
        case success, warning, error
    }
    
    enum ImpactStyle {
        case light, medium, heavy, rigid, soft
    }
    
    func notification(type: NotificationType) {
        #if os(iOS)
        let generator = UINotificationFeedbackGenerator()
        let feedbackType: UINotificationFeedbackGenerator.FeedbackType
        switch type {
        case .success: feedbackType = .success
        case .warning: feedbackType = .warning
        case .error: feedbackType = .error
        }
        generator.notificationOccurred(feedbackType)
        #endif
    }
    
    func impact(style: ImpactStyle) {
        #if os(iOS)
        let styleType: UIImpactFeedbackGenerator.FeedbackStyle
        switch style {
        case .light: styleType = .light
        case .medium: styleType = .medium
        case .heavy: styleType = .heavy
        case .rigid: styleType = .rigid
        case .soft: styleType = .soft
        }
        let generator = UIImpactFeedbackGenerator(style: styleType)
        generator.impactOccurred()
        #endif
    }
    
    func selection() {
        #if os(iOS)
        let generator = UISelectionFeedbackGenerator()
        generator.selectionChanged()
        #endif
    }
}
