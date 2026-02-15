import Foundation
import CoreData

@objc(HistoryEvent)
public class HistoryEvent: NSManagedObject, Identifiable {
    @nonobjc public class func fetchRequest() -> NSFetchRequest<HistoryEvent> {
        return NSFetchRequest<HistoryEvent>(entityName: "HistoryEvent")
    }

    @NSManaged public var id: UUID?
    @NSManaged public var entityID: String?
    @NSManaged public var field: String?
    @NSManaged public var oldValue: String?
    @NSManaged public var newValue: String?
    @NSManaged public var timestamp: Date?
    @NSManaged public var author: String?
    @NSManaged public var changeType: String?
}
