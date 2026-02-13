import Foundation

struct NLPResult {
    var title: String
    var date: Date?
    var priority: Int16?
    var projectQuery: String?
    var labelQueries: [String]
    var recurrenceRule: String?
}

class NLPParser {
    static let shared = NLPParser()
    
    // Regex patterns
    private let projectRegex = try! NSRegularExpression(pattern: "#(\\w+)", options: .caseInsensitive)
    private let labelRegex = try! NSRegularExpression(pattern: "@(\\w+)", options: .caseInsensitive)
    private let priorityRegex = try! NSRegularExpression(pattern: "(?:^|\\s)p([1-4])(?:\\s|$)", options: .caseInsensitive)
    
    func parse(_ input: String) -> NLPResult {
        var workingText = input
        var result = NLPResult(title: "", date: nil, priority: nil, projectQuery: nil, labelQueries: [], recurrenceRule: nil)
        
        // 1. Extract Project (#)
        if let match = projectRegex.firstMatch(in: workingText, options: [], range: NSRange(workingText.startIndex..., in: workingText)) {
            if let range = Range(match.range(at: 1), in: workingText) {
                result.projectQuery = String(workingText[range])
            }
            // Remove the match from processing text (e.g. " #Work")
            if let fullRange = Range(match.range(at: 0), in: workingText) {
                workingText.replaceSubrange(fullRange, with: "")
            }
        }
        
        // 2. Extract Labels (@)
        let labelMatches = labelRegex.matches(in: workingText, options: [], range: NSRange(workingText.startIndex..., in: workingText))
        // Process in reverse to avoid index invalidation
        for match in labelMatches.reversed() {
            if let range = Range(match.range(at: 1), in: workingText) {
                result.labelQueries.append(String(workingText[range]))
            }
            if let fullRange = Range(match.range(at: 0), in: workingText) {
                workingText.replaceSubrange(fullRange, with: "")
            }
        }
        
        // 3. Extract Priority (p1-p4)
        if let match = priorityRegex.firstMatch(in: workingText, options: [], range: NSRange(workingText.startIndex..., in: workingText)) {
            if let range = Range(match.range(at: 1), in: workingText), let pVal = Int16(workingText[range]) {
                result.priority = pVal
            }
            if let fullRange = Range(match.range(at: 0), in: workingText) {
                workingText.replaceSubrange(fullRange, with: "")
            }
        }
        
        // 4. Extract Date (NSDataDetector)
        // Note: Simple detector for now. "Smart Recurrence" logic would go here for complex rules.
        do {
            let detector = try NSDataDetector(types: NSTextCheckingResult.CheckingType.date.rawValue)
            let matches = detector.matches(in: workingText, options: [], range: NSRange(workingText.startIndex..., in: workingText))
            
            if let firstDateMatch = matches.first, let date = firstDateMatch.date {
                result.date = date
                // Heuristic: remove the detected date string from title
                 if let range = Range(firstDateMatch.range, in: workingText) {
                     workingText.replaceSubrange(range, with: "")
                 }
            }
        } catch {
            print("Date detection failed: \(error)")
        }
        
        // 5. Cleanup
        result.title = workingText.trimmingCharacters(in: .whitespacesAndNewlines)
        
        return result
    }
}
