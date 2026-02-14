import Foundation
import CoreData

@objc(Attachment)
public class Attachment: NSManagedObject, Identifiable {
    @nonobjc public class func fetchRequest() -> NSFetchRequest<Attachment> {
        return NSFetchRequest<Attachment>(entityName: "Attachment")
    }

    @NSManaged public var id: UUID?
    @NSManaged public var filePath: String?
    @NSManaged public var type: String?
    @NSManaged public var createdDate: Date?
    
    @NSManaged public var item: TodoItem?
}
