import CoreData
import CloudKit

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

    let container: NSPersistentCloudKitContainer

    init(inMemory: Bool = false) {
        let bundle = Bundle(for: PersistenceController.self)
        guard let modelURL = bundle.url(forResource: "TodoList", withExtension: "momd") ?? bundle.url(forResource: "TodoList", withExtension: "mom"),
              let model = NSManagedObjectModel(contentsOf: modelURL) else {
            fatalError("Failed to find data model in bundle: \(bundle)")
        }
        
        container = NSPersistentCloudKitContainer(name: "TodoList", managedObjectModel: model)
        
        if let description = container.persistentStoreDescriptions.first {
            print("DEBUG: Core Data Store URL: \(description.url?.absoluteString ?? "unknown")")
            // Enable persistent history tracking for CloudKit sync
            description.setOption(true as NSNumber, forKey: NSPersistentHistoryTrackingKey)
            // Receive remote change notifications for real-time sync
            description.setOption(true as NSNumber, forKey: NSPersistentStoreRemoteChangeNotificationPostOptionKey)
            
            if inMemory {
                description.url = URL(fileURLWithPath: "/dev/null")
                print("DEBUG: Using in-memory store")
            }
        }
        
        container.loadPersistentStores { storeDescription, error in
            if let error = error as NSError? {
                // Log error but don't crash — CloudKit fails gracefully (e.g. no network)
                print("⚠️ PersistenceController: failed to load store: \(error), \(error.userInfo)")
                // Post a notification so UI can show an offline badge if desired
                NotificationCenter.default.post(
                    name: .persistentStoreLoadFailed,
                    object: error
                )
            }
        }
        
        // Auto-merge changes that arrive from CloudKit or other contexts
        container.viewContext.automaticallyMergesChangesFromParent = true
        // Last-write-wins per property (safest for concurrent edits)
        container.viewContext.mergePolicy = NSMergeByPropertyObjectTrumpMergePolicy
        
        // Listen for remote CloudKit changes and refresh UI
        NotificationCenter.default.addObserver(
            self,
            selector: #selector(handleRemoteChange(_:)),
            name: .NSPersistentStoreRemoteChange,
            object: container.persistentStoreCoordinator
        )
    }
    
    /// Called when CloudKit pushes a remote change. Merges history into the view context.
    @objc private func handleRemoteChange(_ notification: Notification) {
        container.viewContext.perform {
            self.mergeCloudKitHistory()
        }
    }

    /// Processes persistent history transactions from CloudKit and merges them into the view context.
    func mergeCloudKitHistory() {
        let context = container.newBackgroundContext()
        context.performAndWait {
            let request = NSPersistentHistoryChangeRequest.fetchHistory(after: lastHistoryToken)
            guard
                let result = try? context.execute(request) as? NSPersistentHistoryResult,
                let transactions = result.result as? [NSPersistentHistoryTransaction],
                !transactions.isEmpty
            else { return }
            
            // Merge into the view context on the main queue
            let objectIDs = transactions.flatMap { $0.changes?.compactMap { $0.changedObjectID } ?? [] }
            DispatchQueue.main.async {
                objectIDs.forEach { self.container.viewContext.refresh(
                    self.container.viewContext.object(with: $0),
                    mergeChanges: true
                )}
            }
            
            // Advance our history token
            lastHistoryToken = transactions.last?.token
        }
    }

    // MARK: - History Token persistence
    
    private let historyTokenKey = "persistentHistoryToken"
    
    private var lastHistoryToken: NSPersistentHistoryToken? {
        get {
            guard let data = UserDefaults.standard.data(forKey: historyTokenKey) else { return nil }
            return try? NSKeyedUnarchiver.unarchivedObject(ofClass: NSPersistentHistoryToken.self, from: data)
        }
        set {
            guard let token = newValue,
                  let data = try? NSKeyedArchiver.archivedData(withRootObject: token, requiringSecureCoding: true)
            else { return }
            UserDefaults.standard.set(data, forKey: historyTokenKey)
        }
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
