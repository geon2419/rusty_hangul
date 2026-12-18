import { describe, expect, it } from "bun:test";
import { assemble, Hangul } from "../index";

describe("node bindings", () => {
	it("exposes Hangul methods", () => {
		const hangul = new Hangul("가A값!");

		expect(hangul.length).toBe(4);
		expect(hangul.disassemble()).toBe("ㄱㅏAㄱㅏㅂㅅ!");
		expect(hangul.getChoseong()).toBe("ㄱAㄱ!");
		expect(hangul.hasBatchim()).toBe(true);
		expect(hangul.josa("을/를")).toBe("가A값을!");
		expect(hangul.josaParticle("을/를")).toBe("을");
		expect(hangul.containsChoseong("ㄱA")).toBe(true);
		expect(hangul.findChoseong("ㄱA")?.unitEnd).toBe(2);
		expect(hangul.get(0)?.isHangul).toBe(true);
		expect(hangul.get(0)?.original).toBe("가");
		expect(hangul.get(1)?.original).toBe("A");
		expect(hangul.get(4)).toBeNull();
		expect(hangul.disassembleToGroups()).toEqual([
			["ㄱ", "ㅏ"],
			["A"],
			["ㄱ", "ㅏ", "ㅂ", "ㅅ"],
			["!"],
		]);
		expect(() => new Hangul("사과").josa("을")).toThrow();
	});

	it("returns UTF-16 ranges usable with JavaScript string slice", () => {
		const text = "🙂 한글";
		const match = new Hangul(text).findChoseong("ㅎㄱ");
		if (!match) {
			throw new Error("expected a choseong match");
		}

		expect(match.byteStart).toBe(5);
		expect(match.byteEnd).toBe(11);
		expect(match.utf16Start).toBe(3);
		expect(match.utf16End).toBe(5);
		expect(text.slice(match.utf16Start, match.utf16End)).toBe("한글");

		const unit = new Hangul("🙂가").get(0);
		expect(unit?.byteStart).toBe(0);
		expect(unit?.byteEnd).toBe(4);
		expect(unit?.utf16Start).toBe(0);
		expect(unit?.utf16End).toBe(2);
	});

	it("returns the full NFD syllable as unit original", () => {
		const nfd = new Hangul("\u{1100}\u{1161}\u{11AB}");

		expect(nfd.length).toBe(1);
		expect(nfd.get(0)?.original).toBe("\u{1100}\u{1161}\u{11AB}");
		expect(nfd.get(0)?.isHangul).toBe(true);
	});

	it("assembles jamo through the free function", () => {
		expect(assemble("ㄱㅏㅂㅅ")).toBe("값");
		expect(assemble("ㄱㅏㄱㅅㅏ")).toBe("각사");
		expect(assemble("ㄱㅏㄱㅅㅏ", "compound-final")).toBe("갃ㅏ");
		expect(() => assemble("ㄱㅏ", "unknown" as "next-syllable")).toThrow();
	});
});
