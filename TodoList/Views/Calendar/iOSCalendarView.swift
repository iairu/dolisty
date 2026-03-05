import SwiftUI
#if os(iOS)
import UIKit

@available(iOS 16.0, *)
struct iOSCalendarView: UIViewRepresentable {
    func makeUIView(context: Context) -> UICalendarView {
        let calendarView = UICalendarView()
        calendarView.calendar = Calendar.current
        calendarView.locale = .current
        calendarView.fontDesign = .rounded
        calendarView.delegate = context.coordinator
        calendarView.selectionBehavior = UICalendarSelectionSingleDate(delegate: context.coordinator)
        return calendarView
    }
    
    func updateUIView(_ uiView: UICalendarView, context: Context) {
        // Update logic if needed
    }
    
    func makeCoordinator() -> Coordinator {
        Coordinator(self)
    }
    
    class Coordinator: NSObject, UICalendarViewDelegate, UICalendarSelectionSingleDateDelegate {
        var parent: iOSCalendarView
        
        init(_ parent: iOSCalendarView) {
            self.parent = parent
        }
        
        // MARK: - UICalendarSelectionSingleDateDelegate
        func dateSelection(_ selection: UICalendarSelectionSingleDate, didSelectDate dateComponents: DateComponents?) {
            // Handle date selection (update global state or fetch tasks)
            print("Selected date: \(String(describing: dateComponents))")
        }
        
        // MARK: - UICalendarViewDelegate
        func calendarView(_ calendarView: UICalendarView, decorationFor dateComponents: DateComponents) -> UICalendarView.Decoration? {
            // Retrieve tasks for this date from Core Data (need optimized fetch here)
            // For now, return nil
            return nil
        }
    }
}
#endif
