import Foundation

/// Hybrid Logical Clock (HLC) for distributed systems.
/// Generates monotonic timestamps that are close to physical time.
/// Mirror of the Web TypeScript implementation.
public class HLC {
    public static let shared = HLC()
    
    // 48 bits for physical time (milliseconds), 16 bits for logical counter
    private var lastPhysicalTime: Int64 = 0
    private var logicalCounter: Int16 = 0
    
    private let logicalMask: Int64 = 0xFFFF
    private let physicalShift: Int = 16
    
    private let lock = NSLock()
    
    private init() {
        // Initialize with current time
        self.lastPhysicalTime = Int64(Date().timeIntervalSince1970 * 1000)
    }
    
    /// Generates a new unique HLC timestamp
    public func now() -> Int64 {
        lock.lock()
        defer { lock.unlock() }
        
        let physicalTime = Int64(Date().timeIntervalSince1970 * 1000)
        
        if physicalTime > lastPhysicalTime {
            // Clock moved forward, reset logical counter
            lastPhysicalTime = physicalTime
            logicalCounter = 0
        } else {
            // Clock is same or backward, increment logical counter
            logicalCounter += 1
            // If logical counter overflows (extremely unlikely in practice for 16 bits in 1ms),
            // we could force push physical time, but sticking to simple increment for now.
            // 65535 ops per ms is a lot.
        }
        
        return (lastPhysicalTime << physicalShift) | Int64(logicalCounter)
    }
    
    /// Updates the local clock based on a received remote timestamp
    /// Returns the updated local timestamp (which is > remote and > old local)
    @discardableResult
    public func update(with remoteTimestamp: Int64) -> Int64 {
        lock.lock()
        defer { lock.unlock() }
        
        let physicalTime = Int64(Date().timeIntervalSince1970 * 1000)
        
        let remotePhysical = remoteTimestamp >> physicalShift
        let remoteLogical = Int16(remoteTimestamp & logicalMask)
        
        if physicalTime > lastPhysicalTime && physicalTime > remotePhysical {
            // Local physical time is ahead of both
            lastPhysicalTime = physicalTime
            logicalCounter = 0
        } else if lastPhysicalTime > physicalTime && lastPhysicalTime > remotePhysical {
            // Local logical time is ahead (and > remote physical)
            logicalCounter += 1
        } else if remotePhysical > lastPhysicalTime && remotePhysical > physicalTime {
            // Remote physical is ahead
            lastPhysicalTime = remotePhysical
            logicalCounter = remoteLogical + 1
        } else {
            // Physical times match (roughly), take max logical?
            // Actually standard HLC algorithm:
            // l' = max(l_old, l_remote) + 1 if pt_old == pt_remote == pt_now
            // Here we simplified branches.
            // Let's stick to simple property: Ensure strictly greater than max(local, remote)
            
            let maxPhysical = max(max(lastPhysicalTime, physicalTime), remotePhysical)
            
            if maxPhysical > lastPhysicalTime {
                lastPhysicalTime = maxPhysical
                logicalCounter = 0
                if maxPhysical == remotePhysical {
                     logicalCounter = remoteLogical + 1
                }
            } else {
                // lastPhysical == maxPhysical
                logicalCounter = max(logicalCounter, remoteLogical) + 1
            }
        }
        
        return (lastPhysicalTime << physicalShift) | Int64(logicalCounter)
    }
    
    /// Decodes an HLC timestamp into a readable Date (approximate)
    public func date(from timestamp: Int64) -> Date {
        let physical = timestamp >> physicalShift
        return Date(timeIntervalSince1970: TimeInterval(physical) / 1000.0)
    }
}
