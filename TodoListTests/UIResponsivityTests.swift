import XCTest
import CoreData

final class UIResponsivityTests: XCTestCase {
    
    var persistenceController: PersistenceController!
    var context: NSManagedObjectContext!

    override func setUpWithError() throws {
        // Use an in-memory store for isolated testing
        persistenceController = PersistenceController(inMemory: true)
        context = persistenceController.container.viewContext
    }

    override func tearDownWithError() throws {
        persistenceController = nil
        context = nil
    }

    func testMeasureTaskInsertion() throws {
        // Measure how long it takes to insert and save multiple tasks on the main thread
        // to ensure it doesn't freeze the UI
        measure {
            let exp = expectation(description: "UI Thread insertion")
            
            DispatchQueue.main.async {
                for i in 0..<100 {
                    let task = TodoItem(context: self.context)
                    task.id = UUID()
                    task.title = "Performance Task \(i)"
                    task.isChecked = false
                    task.priority = Int16(i % 4 + 1)
                }
                
                do {
                    try self.context.save()
                    exp.fulfill()
                } catch {
                    XCTFail("Failed to save context")
                }
            }
            
            wait(for: [exp], timeout: 2.0)
        }
    }
}
