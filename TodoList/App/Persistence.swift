import CoreData

struct PersistenceController {
    static let shared = PersistenceController()

    static var preview: PersistenceController = {
        let result = PersistenceController(inMemory: true)
        let viewContext = result.container.viewContext
        
        // Create sample data for preview
        let newProject = Project(context: viewContext)
        newProject.id = UUID()
        newProject.name = "Inbox"
        newProject.viewStyle = "List"
        newProject.isFavorite = false
        
        for i in 0..<5 {
            let newItem = TodoItem(context: viewContext)
            newItem.id = UUID()
            newItem.title = "Task \(i)"
            newItem.createdDate = Date()
            newItem.isChecked = false
            newItem.priority = Int16(i % 4 + 1)
            newItem.project = newProject
        }
        
        do {
            try viewContext.save()
        } catch {
            let nsError = error as NSError
            fatalError("Unresolved error \(nsError), \(nsError.userInfo)")
        }
        return result
    }()

    let container: NSPersistentCloudKitContainer

    init(inMemory: Bool = false) {
        print("DEBUG: Initializing PersistenceController...")
        container = NSPersistentCloudKitContainer(name: "TodoList")
        print("DEBUG: Container initialized. Name: \(container.name)")
        
        if let description = container.persistentStoreDescriptions.first {
            print("DEBUG: Found store description: \(description)")
            // Enable persistent history tracking for robust sync
            description.setOption(true as NSNumber, forKey: NSPersistentHistoryTrackingKey)
            description.setOption(true as NSNumber, forKey: NSPersistentStoreRemoteChangeNotificationPostOptionKey)
            
            if inMemory {
                description.url = URL(fileURLWithPath: "/dev/null")
            }
        } else {
            print("DEBUG: No persistent store description found!")
        }
        
        container.loadPersistentStores(completionHandler: { (storeDescription, error) in
            if let error = error as NSError? {
                // Replace this implementation with code to handle the error appropriately.
                // fatalError() causes the application to generate a crash log and terminate. You should not use this function in a shipping application, although it may be useful during development.

                /*
                 Typical reasons for an error here include:
                 * The parent directory does not exist, cannot be created, or disallows writing.
                 * The persistent store is not accessible, due to permissions or data protection when the device is locked.
                 * The device is out of space.
                 * The store could not be migrated to the current model version.
                 Check the error message to determine what the actual problem is.
                 */
                // fatalError("Unresolved error \(error), \(error.userInfo)")
                print("Unresolved error \(error), \(error.userInfo)")
            }
        })
        
        // Automerge changes from parent context or cloud
        container.viewContext.automaticallyMergesChangesFromParent = true
        container.viewContext.mergePolicy = NSMergeByPropertyObjectTrumpMergePolicy
    }
}
