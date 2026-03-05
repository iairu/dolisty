import XCTest
import CoreData

final class DataHandlingTests: XCTestCase {
    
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

    func testCreateTask() throws {
        let task = TodoItem(context: context)
        task.id = UUID()
        task.title = "Test Task"
        task.isChecked = false
        task.priority = 1
        
        try context.save()
        
        // Fetch to verify
        let request: NSFetchRequest<TodoItem> = TodoItem.fetchRequest()
        let fetchedTasks = try context.fetch(request)
        
        XCTAssertEqual(fetchedTasks.count, 1)
        XCTAssertEqual(fetchedTasks.first?.title, "Test Task")
        XCTAssertEqual(fetchedTasks.first?.priority, 1)
        XCTAssertFalse(fetchedTasks.first!.isChecked)
    }

    func testCreateProject() throws {
        let project = Project(context: context)
        project.id = UUID()
        project.name = "My Test Project"
        project.color = "#FF0000"
        project.viewStyle = "Board"
        
        try context.save()
        
        let request: NSFetchRequest<Project> = Project.fetchRequest()
        let fetchedProjects = try context.fetch(request)
        
        XCTAssertEqual(fetchedProjects.count, 1)
        XCTAssertEqual(fetchedProjects.first?.name, "My Test Project")
    }

    func testTaskProjectRelationship() throws {
        let project = Project(context: context)
        project.id = UUID()
        project.name = "Relationship Project"
        
        let task = TodoItem(context: context)
        task.id = UUID()
        task.title = "Child Task"
        task.project = project
        
        try context.save()
        
        let request: NSFetchRequest<Project> = Project.fetchRequest()
        let fetchedProjects = try context.fetch(request)
        
        XCTAssertEqual(fetchedProjects.count, 1)
        
        let fetchedProject = fetchedProjects.first!
        XCTAssertEqual(fetchedProject.items?.count, 1)
        
        let fetchedTask = fetchedProject.items?.first { _ in true } as! TodoItem
        XCTAssertEqual(fetchedTask.title, "Child Task")
    }

    func testDeleteTask() throws {
        let task = TodoItem(context: context)
        task.id = UUID()
        task.title = "Task To Delete"
        try context.save()
        
        var request: NSFetchRequest<TodoItem> = TodoItem.fetchRequest()
        XCTAssertEqual(try context.fetch(request).count, 1)
        
        context.delete(task)
        try context.save()
        
        // Assert deletion
        XCTAssertEqual(try context.fetch(request).count, 0)
    }

    func testCreateSection() throws {
        let project = Project(context: context)
        project.id = UUID()
        project.name = "Section Project"
        
        let section = Section(context: context)
        section.id = UUID()
        section.name = "Test Section"
        section.project = project
        section.sortOrder = 0
        
        try context.save()
        
        let request: NSFetchRequest<Section> = Section.fetchRequest()
        let fetchedSections = try context.fetch(request)
        
        XCTAssertEqual(fetchedSections.count, 1)
        XCTAssertEqual(fetchedSections.first?.name, "Test Section")
        XCTAssertEqual(fetchedSections.first?.project?.name, "Section Project")
    }
}
