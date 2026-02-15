import Foundation
import CoreData

@objc(Section)
public class Section: NSManagedObject, Identifiable {
    @nonobjc public class func fetchRequest() -> NSFetchRequest<Section> {
        return NSFetchRequest<Section>(entityName: "Section")
    }

    @NSManaged public var name: String?
    @NSManaged public var sortOrder: Int16
    @NSManaged public var id: UUID?
    
    @NSManaged public var items: Set<TodoItem>?

    @NSManaged public var project: Project?
    
    @NSManaged public var hlc_timestamp: Int64
    @NSManaged public var updatedAt: Date?
}

// Generated accessors for items
extension Section {
    @objc(addItemsObject:)
    @NSManaged public func addToItems(_ value: TodoItem)

    @objc(removeItemsObject:)
    @NSManaged public func removeFromItems(_ value: TodoItem)

    @objc(addItems:)
    @NSManaged public func addToItems(_ values: NSSet)

    @objc(removeItems:)
    @NSManaged public func removeFromItems(_ values: NSSet)
}
