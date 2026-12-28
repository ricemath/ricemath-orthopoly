import Foundation
import RiceMathOrthopoly
import XCTest

final class ThreadTests: XCTestCase {
    func testFourThreads() throws {
        let want = try legendreP(20, 0.3)
        let group = DispatchGroup()
        let failures = FailureCount()
        for _ in 0..<4 {
            group.enter()
            Thread.detachNewThread {
                for _ in 0..<2000 {
                    if (try? legendreP(20, 0.3)) != want { failures.add() }
                    if (try? legendreP(3, Double.nan)) != nil { failures.add() }
                }
                group.leave()
            }
        }
        group.wait()
        XCTAssertEqual(failures.value, 0)
    }
}

final class FailureCount: @unchecked Sendable {
    private let lock = NSLock()
    private var count = 0
    func add() { lock.lock(); count += 1; lock.unlock() }
    var value: Int { lock.lock(); defer { lock.unlock() }; return count }
}
