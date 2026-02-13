import SwiftUI

struct CalendarView: View {
    var body: some View {
        #if os(iOS)
        iOSCalendarView()
        #else
        MacCalendarGrid()
        #endif
    }
}
