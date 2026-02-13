import SwiftUI

#if os(macOS)
struct MacCalendarGrid: View {
    @State private var currentMonth = Date()
    
    // Grid columns (7 days)
    private let columns = Array(repeating: GridItem(.flexible()), count: 7)
    
    var body: some View {
        VStack {
            // Month Header
            HStack {
                Button(action: { changeMonth(by: -1) }) {
                    Image(systemName: "chevron.left")
                }
                Spacer()
                Text(currentMonth, formatter: monthFormatter)
                    .font(.title)
                Spacer()
                Button(action: { changeMonth(by: 1) }) {
                    Image(systemName: "chevron.right")
                }
            }
            .padding()
            
            // Days Header
            LazyVGrid(columns: columns) {
                ForEach(Calendar.current.shortWeekdaySymbols, id: \.self) { day in
                    Text(day).font(.caption).bold()
                }
            }
            
            // Days Grid
            LazyVGrid(columns: columns) {
                ForEach(daysInMonth(), id: \.self) { date in
                    if let date = date {
                        VStack {
                            Text("\(Calendar.current.component(.day, from: date))")
                                .padding(8)
                                .background(isToday(date) ? Color.red : Color.clear)
                                .clipShape(Circle())
                                .foregroundColor(isToday(date) ? .white : .primary)
                            
                            // Task dots would go here
                            Circle().fill(Color.gray).frame(width: 4, height: 4).opacity(0) // Placeholder
                        }
                        .frame(height: 60)
                        .background(Color.gray.opacity(0.1))
                        .cornerRadius(4)
                    } else {
                        // Empty cell
                        Color.clear.frame(height: 60)
                    }
                }
            }
        }
        .padding()
    }
    
    private func changeMonth(by value: Int) {
        if let newDate = Calendar.current.date(byAdding: .month, value: value, to: currentMonth) {
            currentMonth = newDate
        }
    }
    
    private var monthFormatter: DateFormatter {
        let f = DateFormatter()
        f.dateFormat = "MMMM yyyy"
        return f
    }
    
    private func daysInMonth() -> [Date?] {
        // Logic to generate dates including padding
        guard let range = Calendar.current.range(of: .day, in: .month, for: currentMonth),
              let firstDay = Calendar.current.date(from: Calendar.current.dateComponents([.year, .month], from: currentMonth)) else {
            return []
        }
        
        let weekday = Calendar.current.component(.weekday, from: firstDay) // 1 = Sunday
        
        var dates: [Date?] = Array(repeating: nil, count: weekday - 1)
        
        for day in 1...range.count {
            if let date = Calendar.current.date(byAdding: .day, value: day - 1, to: firstDay) {
                dates.append(date)
            }
        }
        return dates
    }
    
    private func isToday(_ date: Date) -> Bool {
        Calendar.current.isDateInToday(date)
    }
}
#endif
