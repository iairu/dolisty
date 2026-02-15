import Foundation
import CoreData

@objc(Project)
public class Project: NSManagedObject, Identifiable {
    @nonobjc public class func fetchRequest() -> NSFetchRequest<Project> {
        return NSFetchRequest<Project>(entityName: "Project")
    }

    @NSManaged public var color: String?
    @NSManaged public var isFavorite: Bool
    @NSManaged public var name: String?
    @NSManaged public var viewStyle: String?
    @NSManaged public var id: UUID?
    @NSManaged public var sortOrder: Int16
    
    @NSManaged public var items: Set<TodoItem>?

    @NSManaged public var sections: Set<Section>?

    @NSManaged public var hlc_timestamp: Int64
    @NSManaged public var updatedAt: Date?
}

// Generated accessors for items
extension Project {
    @objc(addItemsObject:)
    @NSManaged public func addToItems(_ value: TodoItem)

    @objc(removeItemsObject:)
    @NSManaged public func removeFromItems(_ value: TodoItem)

    @objc(addItems:)
    @NSManaged public func addToItems(_ values: NSSet)

    @objc(removeItems:)
    @NSManaged public func removeFromItems(_ values: NSSet)
}

// Generated accessors for sections
extension Project {
    @objc(addSectionsObject:)
    @NSManaged public func addToSections(_ value: Section)

    @objc(removeSectionsObject:)
    @NSManaged public func removeFromSections(_ value: Section)

    @objc(addSections:)
    @NSManaged public func addToSections(_ values: NSSet)

    @objc(removeSections:)
    @NSManaged public func removeFromSections(_ values: NSSet)
}
