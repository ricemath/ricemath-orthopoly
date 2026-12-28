import RiceMathOrthopoly
import XCTest

final class UncertainTests: XCTestCase {
    func testMeasuredAndPropagateAgree() throws {
        let m = try legendrePU(3, Measured(0.4, stdDev: 0.01))
        let p = try legendrePPropagate(3, values: [0.4], stdDevs: [0.01])
        XCTAssertEqual(m.value, p.values[0])
        XCTAssertEqual(m.stdDev, p.stdDevs[0], accuracy: 1e-15)
        XCTAssertEqual(m.note.kind, 0)
        XCTAssertEqual(p.gradient.count, 1)
    }

    func testBadStdDev() {
        XCTAssertThrowsError(try legendrePU(3, Measured(0.4, stdDev: -1))) {
            XCTAssertEqual(($0 as? OrthopolyError)?.kind, .badStdDev)
        }
    }

    func testPropagateLengths() {
        XCTAssertThrowsError(try legendrePPropagate(3, values: [0.4, 0.5], stdDevs: [0.01])) {
            XCTAssertEqual(($0 as? OrthopolyError)?.kind, .lengthMismatch)
        }
        XCTAssertThrowsError(
            try legendrePPropagate(3, values: [0.4], stdDevs: [0.01], corr: [1, 0])
        ) {
            XCTAssertEqual(($0 as? OrthopolyError)?.kind, .badCorrelation)
        }
    }

    func testFloatForm() throws {
        let m = try legendrePU(3, Measured(Float(0.4), stdDev: Float(0.01)))
        XCTAssertGreaterThan(m.stdDev, 0)
    }
}
