import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    func wrapperText() -> String {
        let dir = repositoryRoot.appendingPathComponent("swift/Sources/RiceMathOrthopoly")
        let files = (try? FileManager.default.contentsOfDirectory(atPath: dir.path)) ?? []
        return files.filter { $0.hasSuffix(".swift") }.sorted().map {
            readText(dir.appendingPathComponent($0))
        }.joined(separator: "\n")
    }

    func absent() -> [String: String] {
        let url = repositoryRoot.appendingPathComponent("swift/not-in-this-package.tsv")
        var out: [String: String] = [:]
        for line in readText(url).split(separator: "\n") where !line.hasPrefix("#") {
            let parts = line.split(separator: "\t", maxSplits: 1)
            XCTAssertEqual(parts.count, 2, "a line of not-in-this-package.tsv needs a reason")
            if parts.count == 2 { out[String(parts[0])] = String(parts[1]) }
        }
        return out
    }

    func testEveryHeaderFunctionHasACallOrAReason() {
        let names = headerFunctionNames()
        XCTAssertFalse(names.isEmpty, "the headers gave no function name")
        let text = wrapperText()
        let reasons = absent()
        var missing: [String] = []
        for name in names where !text.contains("\(name)(") && reasons[name] == nil {
            missing.append(name)
        }
        XCTAssertEqual(missing, [], "functions with no Swift call and no reason")
        for name in reasons.keys {
            XCTAssertTrue(names.contains(name), "\(name) in the list is not in the headers")
        }
    }
}
