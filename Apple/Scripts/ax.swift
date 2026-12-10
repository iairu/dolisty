// Drives the running Mac app the way a person would, for CI: finds an
// element by its text in the accessibility tree and clicks it with a real
// mouse event at its place on screen.
//
//   ax click "Water the plants"         a click on the first match
//   ax click "Water the plants" 2       a double click
//   ax rclick "Water the plants"        a right click
//   ax has "Water the plants"           exit 0 if it is on screen
//   ax value task-title                 the value of the element with this identifier
//   ax tree                             every element with a text (debugging)
//
// Matches an element whose value, title, description or identifier is the
// text. Build with: swiftc -O ax.swift -o ax
import AppKit
import ApplicationServices
import CoreGraphics
import Foundation

let args = Array(CommandLine.arguments.dropFirst())
guard let command = args.first else {
    FileHandle.standardError.write("usage: ax click|rclick|has|tree [text] [count]\n".data(using: .utf8)!)
    exit(2)
}
let text = args.count > 1 ? args[1] : ""
let count = args.count > 2 ? Int(args[2]) ?? 1 : 1

if !AXIsProcessTrusted() {
    print("ax: this process may not use accessibility")
}

guard let app = NSRunningApplication.runningApplications(withBundleIdentifier: "app.dolisty.mac").first else {
    print("ax: Dolisty is not running")
    exit(3)
}
app.activate(options: [.activateIgnoringOtherApps])
usleep(300_000)
let root = AXUIElementCreateApplication(app.processIdentifier)

func attr(_ e: AXUIElement, _ name: String) -> AnyObject? {
    var value: AnyObject?
    return AXUIElementCopyAttributeValue(e, name as CFString, &value) == .success ? value : nil
}

func string(_ e: AXUIElement, _ name: String) -> String? {
    attr(e, name) as? String
}

func frame(_ e: AXUIElement) -> CGRect? {
    guard let p = attr(e, kAXPositionAttribute), let s = attr(e, kAXSizeAttribute) else { return nil }
    var point = CGPoint.zero
    var size = CGSize.zero
    AXValueGetValue(p as! AXValue, .cgPoint, &point)
    AXValueGetValue(s as! AXValue, .cgSize, &size)
    return CGRect(origin: point, size: size)
}

func texts(_ e: AXUIElement) -> [String] {
    [kAXValueAttribute, kAXTitleAttribute, kAXDescriptionAttribute, kAXIdentifierAttribute]
        .compactMap { string(e, $0) }
        .filter { !$0.isEmpty }
}

/// Every element, depth first, with its depth.
func walk(_ e: AXUIElement, _ depth: Int = 0, _ visit: (AXUIElement, Int) -> Bool) -> Bool {
    if visit(e, depth) { return true }
    guard depth < 60, let children = attr(e, kAXChildrenAttribute) as? [AXUIElement] else { return false }
    for c in children where walk(c, depth + 1, visit) { return true }
    return false
}

func find(_ wanted: String) -> (AXUIElement, CGRect)? {
    var found: (AXUIElement, CGRect)?
    _ = walk(root) { e, _ in
        guard texts(e).contains(wanted), let f = frame(e), f.width > 0, f.height > 0 else { return false }
        found = (e, f)
        return true
    }
    return found
}

func post(_ type: CGEventType, _ point: CGPoint, _ button: CGMouseButton, clicks: Int = 1) {
    let event = CGEvent(mouseEventSource: nil, mouseType: type, mouseCursorPosition: point, mouseButton: button)
    event?.setIntegerValueField(.mouseEventClickState, value: Int64(clicks))
    event?.post(tap: .cghidEventTap)
}

func click(_ point: CGPoint, right: Bool, times: Int) {
    post(.mouseMoved, point, .left)
    usleep(150_000)
    for n in 1...times {
        if right {
            post(.rightMouseDown, point, .right, clicks: n)
            usleep(60_000)
            post(.rightMouseUp, point, .right, clicks: n)
        } else {
            post(.leftMouseDown, point, .left, clicks: n)
            usleep(60_000)
            post(.leftMouseUp, point, .left, clicks: n)
        }
        usleep(90_000)
    }
}

switch command {
case "tree":
    _ = walk(root) { e, depth in
        let t = texts(e)
        if !t.isEmpty {
            let role = string(e, kAXRoleAttribute) ?? "?"
            let f = frame(e).map { "\(Int($0.minX)),\(Int($0.minY)) \(Int($0.width))x\(Int($0.height))" } ?? "-"
            print(String(repeating: " ", count: min(depth, 30)) + role + " " + t.joined(separator: " | ") + " @ " + f)
        }
        return false
    }
case "has":
    if find(text) != nil {
        print("ax: \"\(text)\" is on screen")
        exit(0)
    }
    print("ax: \"\(text)\" is not on screen")
    exit(1)
case "value":
    var value: String?
    _ = walk(root) { e, _ in
        guard string(e, kAXIdentifierAttribute) == text else { return false }
        value = string(e, kAXValueAttribute) ?? ""
        return true
    }
    guard let v = value else {
        print("ax: nothing with the identifier \(text)")
        exit(1)
    }
    print(v)
case "click", "rclick":
    guard let f = find(text)?.1 else {
        print("ax: no \"\(text)\" on screen")
        exit(1)
    }
    let point = CGPoint(x: f.midX, y: f.midY)
    print("ax: \(command) \"\(text)\" at \(Int(point.x)),\(Int(point.y))" + (count > 1 ? " ×\(count)" : ""))
    click(point, right: command == "rclick", times: count)
default:
    print("ax: unknown command \(command)")
    exit(2)
}
