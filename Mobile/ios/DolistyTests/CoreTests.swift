import XCTest
@testable import DolistyiOS

/// The Rust core, through its Swift bindings, on the simulator.
final class CoreTests: XCTestCase {
    func testQuickAddRemindersAndPlaces() throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let core = Dolisty.open(dir: dir.path, deviceName: "Test iPhone", discovery: false)
        core.setLanguage(locale: "en")
        let id = try XCTUnwrap(core.add(text: "Dentist tomorrow 10am p1 #Health", listId: "inbox", parentId: nil))
        let task = try XCTUnwrap(core.task(id: id))
        XCTAssertEqual(task.title, "Dentist")
        XCTAssertEqual(task.priority, 1)
        XCTAssertEqual(task.projectName, "Health")
        XCTAssertTrue(core.alarms(hours: 48, limit: 64).contains { $0.taskId == id })
        _ = core.setLocation(id: id, place: Place(name: "Clinic", latitude: 48.15, longitude: 17.11, radius: 200, onLeave: false))
        XCTAssertEqual(core.geofences().first?.body, "Arriving at Clinic")
        XCTAssertEqual(normaliseSpoken(text: "call mom at 6 p.m. priority two."), "Call mom at 6pm p2")
    }
}
