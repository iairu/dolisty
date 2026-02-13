import Foundation

struct SmartRecurrenceRenderer {
    
    // Converts "every Friday" -> "FREQ=WEEKLY;BYDAY=FR"
    static func parse(text: String) -> String? {
        let lower = text.lowercased()
        
        guard lower.contains("every") else { return nil }
        
        var parts: [String] = []
        
        // Frequency
        if lower.contains("day") || lower.contains("daily") {
            parts.append("FREQ=DAILY")
        } else if lower.contains("week") || lower.contains("weekly") {
            parts.append("FREQ=WEEKLY")
        } else if lower.contains("month") || lower.contains("monthly") {
            parts.append("FREQ=MONTHLY")
        } else if lower.contains("year") || lower.contains("yearly") {
            parts.append("FREQ=YEARLY")
        } else {
            // Default to weekly if a day is mentioned but no explicit frequency (e.g. "every Friday")
            if hasDayName(in: lower) {
                parts.append("FREQ=WEEKLY")
            }
        }
        
        // Days
        var days: [String] = []
        if lower.contains("monday") || lower.contains("mon") { days.append("MO") }
        if lower.contains("tuesday") || lower.contains("tue") { days.append("TU") }
        if lower.contains("wednesday") || lower.contains("wed") { days.append("WE") }
        if lower.contains("thursday") || lower.contains("thu") { days.append("TH") }
        if lower.contains("friday") || lower.contains("fri") { days.append("FR") }
        if lower.contains("saturday") || lower.contains("sat") { days.append("SA") }
        if lower.contains("sunday") || lower.contains("sun") { days.append("SU") }
        
        if !days.isEmpty {
            parts.append("BYDAY=\(days.joined(separator: ","))")
        }
        
        // Interval (e.g. "every 2nd day")
        // Simple regex for "every X [unit]"
        // This is a basic implementation. Robust NLP would need more complex parsing.
        
        return parts.isEmpty ? nil : parts.joined(separator: ";")
    }
    
    private static func hasDayName(in text: String) -> Bool {
        let days = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday", "mon", "tue", "wed", "thu", "fri", "sat", "sun"]
        return days.contains { text.contains($0) }
    }
}
