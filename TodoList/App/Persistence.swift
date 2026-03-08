import CoreData

final class PersistenceController {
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

    let container: NSPersistentContainer

    init(inMemory: Bool = false) {
        let bundle = Bundle(for: PersistenceController.self)
        guard let modelURL = bundle.url(forResource: "TodoList", withExtension: "momd") ?? bundle.url(forResource: "TodoList", withExtension: "mom"),
              let model = NSManagedObjectModel(contentsOf: modelURL) else {
            fatalError("Failed to find data model in bundle: \(bundle)")
        }

        container = NSPersistentContainer(name: "TodoList", managedObjectModel: model)

        if let description = container.persistentStoreDescriptions.first {
            print("DEBUG: Core Data Store URL: \(description.url?.absoluteString ?? "unknown")")

            if inMemory {
                description.url = URL(fileURLWithPath: "/dev/null")
                print("DEBUG: Using in-memory store")
            }
        }

        container.loadPersistentStores { storeDescription, error in
            if let error = error as NSError? {
                print("⚠️ PersistenceController: failed to load store: \(error), \(error.userInfo)")
                NotificationCenter.default.post(
                    name: .persistentStoreLoadFailed,
                    object: error
                )
            }
        }

        container.viewContext.automaticallyMergesChangesFromParent = true
        container.viewContext.mergePolicy = NSMergeByPropertyObjectTrumpMergePolicy
    }

    // MARK: - Save Helper

    func save(context: NSManagedObjectContext? = nil) {
        let ctx = context ?? container.viewContext
        guard ctx.hasChanges else { return }
        do {
            try ctx.save()
            print("DEBUG: Core Data saved successfully")
        } catch {
            print("⚠️ CoreData save error: \(error)")
        }
    }
}

extension Notification.Name {
    static let persistentStoreLoadFailed = Notification.Name("PersistentStoreLoadFailed")
}
