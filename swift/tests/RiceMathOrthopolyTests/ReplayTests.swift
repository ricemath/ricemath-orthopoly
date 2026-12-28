import Foundation
import RiceMathOrthopoly
import XCTest

final class ReplayTests: XCTestCase {
    func testReplayOfTheCoreResults() throws {
        guard let path = ProcessInfo.processInfo.environment["RICEMATH_REPLAY"] else {
            XCTFail("the variable RICEMATH_REPLAY is not set")
            return
        }
        let text = readText(URL(fileURLWithPath: path))
        var bad: [String] = []
        var done = 0
        var seen: Set<String> = []
        for line in text.split(separator: "\n") {
            let f = line.split(separator: "\t", omittingEmptySubsequences: false)
            guard f.count >= 6, f[0] == "CALL" else { continue }
            let single = f[1] == "f32"
            let table = single ? replayF32 : replayF64
            guard let call = table[String(f[2])] else {
                bad.append("no Swift call for \(f[2]) \(f[1])")
                continue
            }
            seen.insert(String(f[2]))
            let status = Int32(f[4]) ?? -1
            do {
                let got = try call(try ReplayArgs(text: String(f[3]), single: single))
                if status != 0 {
                    bad.append("\(line) -> no error")
                } else if got != String(f[5]) {
                    bad.append("\(line) -> \(got)")
                }
            } catch let e as OrthopolyError {
                if e.status != status { bad.append("\(line) -> error \(e.status)") }
            } catch {
                bad.append("\(line) -> \(error)")
            }
            done += 1
        }
        let names = Set(headerFunctionNames().map {
            $0.replacingOccurrences(of: "rm_orthopoly_", with: "")
        })
        let none = names.subtracting(seen).filter { !$0.hasSuffix("_f32") }.sorted()
        print("replay: \(done) calls, \(bad.count) differ")
        print("no replay data (no rows in the core results, not a failure): \(none.count) functions")
        for name in none { print("  no replay data: \(name)") }
        XCTAssertEqual(Array(bad.prefix(8)), [])
        XCTAssertGreaterThan(done, 0, "the replay data had no call")
    }
}
