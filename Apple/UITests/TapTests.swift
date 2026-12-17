import XCTest

/// Taps through the iPhone app the way a person would: a task in every
/// view of a list (list, board, calendar, matrix, timeline), a subtask
/// and a mind map node, and every page under the lists. Each step checks
/// that the task (or page) really opened and that going back leaves the
/// screen working, and saves a screenshot (to $SCREENSHOT_DIR when CI sets
/// it, and as an attachment of the test).
final class TapTests: XCTestCase {
    private var app: XCUIApplication!
    private let task = "Review pull requests"

    override func setUp() {
        continueAfterFailure = true
        app = XCUIApplication()
        app.launchArguments = ["-DolistyDemo"]
        app.launch()
        // Dolisty opens on Today.
        XCTAssertTrue(app.navigationBars["Today"].waitForExistence(timeout: 20), "Today did not open")
    }

    // MARK: A task in each view of Today

    func testListView() { openTask(in: "List") }
    func testBoardView() { openTask(in: "Board") }
    func testMatrixView() { openTask(in: "Matrix") }
    func testTimelineView() { openTask(in: "Timeline") }

    func testCalendarMonth() {
        show("Calendar")
        let month = app.segmentedControls.buttons["Month"]
        if month.waitForExistence(timeout: 5) { month.tap() }
        shot("calendar-month")
        tapTask(task, view: "calendar-month")
    }

    func testCalendarWeek() {
        show("Calendar")
        let week = app.segmentedControls.buttons["Week"]
        XCTAssertTrue(week.waitForExistence(timeout: 5), "No Week switch in the calendar")
        week.tap()
        shot("calendar-week")
        tapTask(task, view: "calendar-week")
        app.segmentedControls.buttons["Month"].tap()
    }

    // MARK: Inside a task

    func testSubtaskAndMindMap() {
        show("List")
        let parent = "Finish the quarterly report"
        XCTAssertTrue(open(parent), "Tapping \"\(parent)\" in the list did not open it")
        shot("task-details")

        // A subtask under it opens too.
        let sub = "Write the summary"
        let row = app.staticTexts[sub].firstMatch
        for _ in 0..<5 where !(row.exists && row.isHittable) { app.swipeUp() }
        if row.exists && row.isHittable {
            row.tap()
            XCTAssertTrue(waitForTitle(sub), "Tapping the subtask \"\(sub)\" did not open it")
            shot("subtask")
            back()
        } else {
            XCTFail("The subtask \"\(sub)\" is not on the task screen")
        }
        for _ in 0..<5 where !app.segmentedControls.buttons["Mind map"].isHittable { app.swipeDown() }

        // The mind map, and a tap on a subtask's node.
        app.segmentedControls.buttons["Mind map"].tap()
        sleep(1)
        shot("mindmap")
        let node = app.staticTexts[sub].firstMatch
        if node.waitForExistence(timeout: 5) {
            node.tap()
            sleep(1)
            XCTAssertTrue(waitForTitle(sub), "Tapping the \"\(sub)\" node in the mind map did not open it")
            shot("mindmap-node")
            if app.buttons["Close"].exists { app.buttons["Close"].tap() }
        } else {
            XCTFail("No \"\(sub)\" node in the mind map")
        }
        sleep(1)
        shot("mindmap-after")
        let details = app.segmentedControls.buttons["Details"]
        if details.exists && details.isHittable { details.tap() }
    }

    // MARK: The pages under the lists

    func testPages() {
        back() // to the lists
        XCTAssertTrue(app.navigationBars["Dolisty"].waitForExistence(timeout: 5) || app.staticTexts["Inbox"].exists, "Back from Today did not show the lists")
        shot("lists")
        for page in ["Inbox", "Upcoming", "Focus", "Habits", "Karma & Activity", "Statistics", "Templates", "History Log", "Assistant"] {
            let row = app.staticTexts[page].firstMatch
            for _ in 0..<6 where !(row.exists && row.isHittable) { app.swipeUp() }
            guard row.exists && row.isHittable else {
                XCTFail("No \"\(page)\" in the lists")
                continue
            }
            row.tap()
            XCTAssertTrue(app.navigationBars[page].waitForExistence(timeout: 5), "Tapping \"\(page)\" did not open it")
            sleep(1)
            shot("page-" + page.lowercased().replacingOccurrences(of: " ", with: "-").replacingOccurrences(of: "&", with: "and"))
            back()
            XCTAssertTrue(app.navigationBars["Dolisty"].waitForExistence(timeout: 5) || app.staticTexts["Inbox"].exists, "Back from \"\(page)\" did not show the lists")
        }
        for _ in 0..<6 { app.swipeDown() }
        let settings = app.navigationBars.buttons["Settings"]
        XCTAssertTrue(settings.waitForExistence(timeout: 5), "No Settings button")
        settings.tap()
        XCTAssertTrue(app.navigationBars["Settings"].waitForExistence(timeout: 5), "Settings did not open")
        shot("settings")
        // Each section of Settings opens.
        let cells = app.cells
        let count = min(cells.count, 12)
        for i in 0..<count {
            let cell = cells.element(boundBy: i)
            guard cell.exists && cell.isHittable else { continue }
            let label = cell.label
            cell.tap()
            sleep(1)
            if !app.navigationBars["Settings"].exists {
                shot("settings-\(i)")
                back()
                XCTAssertTrue(app.navigationBars["Settings"].waitForExistence(timeout: 5), "Back from the Settings section \"\(label)\" did not show Settings")
            }
        }
    }

    // MARK: Helpers

    /// Switch Today to a view (List, Board, Calendar, Matrix, Timeline).
    private func show(_ mode: String) {
        let button = app.buttons[mode].firstMatch
        XCTAssertTrue(button.waitForExistence(timeout: 5), "No \(mode) switch")
        button.tap()
        sleep(1)
    }

    private func openTask(in mode: String) {
        show(mode)
        shot(mode.lowercased())
        tapTask(task, view: mode.lowercased())
    }

    /// Tap a task, check it opened, go back and check the view still works.
    private func tapTask(_ title: String, view: String) {
        XCTAssertTrue(open(title), "Tapping \"\(title)\" in the \(view) view did not open it")
        shot(view + "-task")
        back()
        XCTAssertTrue(app.navigationBars["Today"].waitForExistence(timeout: 5), "Back from the task did not return to Today (\(view))")
        XCTAssertTrue(app.buttons["List"].waitForExistence(timeout: 3), "The view switch is gone after going back (\(view))")
        sleep(1)
        shot(view + "-after")
        // A second tap opens it again.
        XCTAssertTrue(open(title), "Tapping \"\(title)\" a second time in the \(view) view did not open it")
        back()
    }

    /// Find a task on screen (scrolling to it if needed), tap it and wait for its screen.
    private func open(_ title: String) -> Bool {
        let text = app.staticTexts[title].firstMatch
        guard text.waitForExistence(timeout: 5) else {
            XCTFail("\"\(title)\" is not on screen")
            return false
        }
        // Scroll towards it: sideways on a board, down in a list.
        var tries = 0
        while !text.isHittable && tries < 6 {
            let screen = app.windows.firstMatch.frame
            if text.frame.maxX > screen.maxX {
                app.scrollViews.firstMatch.swipeLeft()
            } else {
                app.swipeUp()
            }
            tries += 1
        }
        guard text.isHittable else {
            XCTFail("\"\(title)\" cannot be tapped")
            return false
        }
        text.tap()
        return waitForTitle(title)
    }

    /// The task screen is up, with this title in its title field.
    private func waitForTitle(_ title: String) -> Bool {
        guard app.navigationBars["Task"].waitForExistence(timeout: 5) else { return false }
        let field = app.textFields.matching(NSPredicate(format: "value == %@", title)).firstMatch
        return field.waitForExistence(timeout: 3)
    }

    private func back() {
        let bar = app.navigationBars.firstMatch
        let button = bar.buttons.element(boundBy: 0)
        if button.exists { button.tap() }
        sleep(1)
    }

    private func shot(_ name: String) {
        let png = XCUIScreen.main.screenshot().pngRepresentation
        let attachment = XCTAttachment(data: png, uniformTypeIdentifier: "public.png")
        attachment.name = name
        attachment.lifetime = .keepAlways
        add(attachment)
        if let dir = ProcessInfo.processInfo.environment["SCREENSHOT_DIR"], !dir.isEmpty {
            let file = "\(dir)/\(String(describing: type(of: self)))-\(name).png"
            try? png.write(to: URL(fileURLWithPath: file))
        }
    }
}
