import Foundation
import CoreData

@objc(TodoItem)
public class TodoItem: NSManagedObject, Identifiable {
    @nonobjc public class func fetchRequest() -> NSFetchRequest<TodoItem> {
        return NSFetchRequest<TodoItem>(entityName: "TodoItem")
    }

    @NSManaged public var createdDate: Date?
    @NSManaged public var dueDate: Date?
    @NSManaged public var id: UUID?
    @NSManaged public var isChecked: Bool
    @NSManaged public var isRecurring: Bool
    @NSManaged public var recurrenceRule: String?
    @NSManaged public var kanbanOrder: Double
    @NSManaged public var notes: String?
    @NSManaged public var priority: Int16
    @NSManaged public var title: String?
    
    @NSManaged public var attachments: Set<Attachment>?
    @NSManaged public var children: Set<TodoItem>?
    @NSManaged public var labels: Set<Label>?
    @NSManaged public var parent: TodoItem?
    @NSManaged public var project: Project?

    @NSManaged public var section: Section?

    @NSManaged public var hlc_timestamp: Int64
    @NSManaged public var updatedAt: Date?
}

// Generated accessors for attachments
extension TodoItem {
    @objc(addAttachmentsObject:)
    @NSManaged public func addToAttachments(_ value: Attachment)

    @objc(removeAttachmentsObject:)
    @NSManaged public func removeFromAttachments(_ value: Attachment)

    @objc(addAttachments:)
    @NSManaged public func addToAttachments(_ values: NSSet)

    @objc(removeAttachments:)
    @NSManaged public func removeFromAttachments(_ values: NSSet)
}

extension TodoItem {
    // Helper to return children sorted by order/date
    public var childrenSorted: [TodoItem] {
        let set = children ?? []
        return set.sorted { 
            if $0.kanbanOrder != $1.kanbanOrder {
                return $0.kanbanOrder < $1.kanbanOrder
            }
            return ($0.createdDate ?? Date()) < ($1.createdDate ?? Date())
        }
    }
}

// Generated accessors for children
extension TodoItem {
    @objc(addChildrenObject:)
    @NSManaged public func addToChildren(_ value: TodoItem)

    @objc(removeChildrenObject:)
    @NSManaged public func removeFromChildren(_ value: TodoItem)

    @objc(addChildren:)
    @NSManaged public func addToChildren(_ values: NSSet)

    @objc(removeChildren:)
    @NSManaged public func removeFromChildren(_ values: NSSet)
}

// Generated accessors for labels
extension TodoItem {
    @objc(addLabelsObject:)
    @NSManaged public func addToLabels(_ value: Label)

    @objc(removeLabelsObject:)
    @NSManaged public func removeFromLabels(_ value: Label)

    @objc(addLabels:)
    @NSManaged public func addToLabels(_ values: NSSet)

    @objc(removeLabels:)
    @NSManaged public func removeFromLabels(_ values: NSSet)
}
