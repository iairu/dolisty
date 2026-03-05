import SwiftUI

struct CalendarView: View {
    @State private var selectedDate = Date()

    var body: some View {
        #if os(iOS)
        if #available(iOS 16.0, *) {
            iOSCalendarView()
        } else {
            DatePicker("Select Date", selection: $selectedDate, displayedComponents: .date)
                .datePickerStyle(.graphical)
                .padding()
        }
        #else
        MacCalendarGrid()
        #endif
    }
}
