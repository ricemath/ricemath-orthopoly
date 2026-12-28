import RiceMathOrthopoly
import XCTest

final class ErrorTests: XCTestCase {
    func expect(_ kind: ErrorKind, file: StaticString = #filePath, line: UInt = #line,
                _ body: () throws -> Void) {
        do {
            try body()
            XCTFail("no error", file: file, line: line)
        } catch let e as OrthopolyError {
            XCTAssertEqual(e.kind, kind, file: file, line: line)
        } catch {
            XCTFail("wrong error \(error)", file: file, line: line)
        }
    }

    func testInvalidInput() {
        expect(.invalidInput) { _ = try legendreP(3, Double.nan) }
        expect(.invalidInput) { _ = try legendreP(3, Float.nan) }
        expect(.invalidInput) { _ = try legendreP(-1, 0.5) }
    }

    func testOrderTooLarge() {
        expect(.orderTooLarge) { _ = try chebyshevT(maxOrder() + 1, 0.5) }
    }

    func testEmptyAndMismatch() {
        expect(.emptySlice) { _ = try chebyshevSeries([] as [Double], 0.5) }
        expect(.lengthMismatch) { _ = try stieltjes([1.0, 2.0] as [Double], [1.0] as [Double], 1) }
    }

    func testErrorDetail() throws {
        do {
            _ = try legendreP(3, Double.nan)
            XCTFail("no error")
        } catch let e as OrthopolyError {
            XCTAssertEqual(e.name, "x")
            XCTAssertEqual(e.status, 1)
            XCTAssertTrue(e.description.contains("status 1"))
        }
    }

    func testStatusNames() {
        XCTAssertEqual(ErrorKind(status: 99), .unknownError)
        XCTAssertEqual(ErrorKind(status: 12), .unavailable)
        XCTAssertFalse(statusName(1).isEmpty)
        XCTAssertFalse(version().isEmpty)
    }

    func testValues() throws {
        XCTAssertEqual(try legendreP(2, 0.5), -0.125, accuracy: 1e-15)
        XCTAssertEqual(try legendreP(2, Float(0.5)), -0.125, accuracy: 1e-6)
        let d = try chebyshevTWithDerivative(2, 0.5)
        XCTAssertEqual(d.value, -0.5, accuracy: 1e-15)
        XCTAssertEqual(d.derivative, 2, accuracy: 1e-15)
        XCTAssertEqual(try legendrePAll(0.5, count: 3).count, 3)
        let rule = try gaussLegendre(4)
        XCTAssertEqual(rule.weights.reduce(0, +), 2, accuracy: 1e-13)
    }
}
