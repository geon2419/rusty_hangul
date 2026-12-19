import { describe, expect, it } from "bun:test";
import { readFileSync } from "node:fs";

import * as nodeApi from "../node/index.js";
import * as wasmApi from "../wasm/pkg/hangul.js";

type ContractCase = {
	id: string;
	op: string;
	text: string;
	args?: unknown[];
	policy?: string;
	expect?: unknown;
	shape?: "unit" | "match" | "matches" | "groups";
	expectError?: boolean;
};

type Contract = {
	exports: { node: string[]; wasm: string[] };
	policies: string[];
	unitFields: string[];
	matchFields: string[];
	cases: ContractCase[];
	errorCases: ContractCase[];
};

const contract = JSON.parse(
	readFileSync(new URL("./api-contract.json", import.meta.url), "utf8"),
) as Contract;

wasmApi.initSync({
	module: readFileSync(new URL("../wasm/pkg/hangul_bg.wasm", import.meta.url)),
});

function normalizeUnit(value: unknown): unknown {
	if (value == null) return null;
	const unit = value as Record<string, unknown> & { free?: () => void };
	const normalized: Record<string, unknown> = {};
	for (const field of contract.unitFields) {
		expect(field in unit).toBe(true);
		normalized[field] = unit[field] ?? null;
	}
	unit.free?.();
	return normalized;
}

function normalizeMatch(value: unknown): unknown {
	if (value == null) return null;
	const match = value as Record<string, unknown> & { free?: () => void };
	const normalized: Record<string, unknown> = {};
	for (const field of contract.matchFields) {
		expect(field in match).toBe(true);
		normalized[field] = match[field];
	}
	match.free?.();
	return normalized;
}

function normalizeMatches(value: unknown): unknown {
	const matches = Array.from(value as ArrayLike<unknown>);
	return matches.map((match) => normalizeMatch(match));
}

function normalizeResult(testCase: ContractCase, value: unknown): unknown {
	switch (testCase.shape) {
		case "unit":
			return normalizeUnit(value);
		case "match":
			return normalizeMatch(value);
		case "matches":
			return normalizeMatches(value);
		case "groups":
			return JSON.parse(JSON.stringify(value));
		default:
			return value;
	}
}

function callNode(testCase: ContractCase): unknown {
	const { op, text, args = [], policy } = testCase;
	if (op === "assemble") return (nodeApi.assemble as any)(text, policy);
	if (op === "toNfc") return nodeApi.toNfc(text);
	if (op === "toConjoiningJamo") return nodeApi.toConjoiningJamo(text);
	if (op === "toCompatibilityJamo") return nodeApi.toCompatibilityJamo(text);

	const hangul = new nodeApi.Hangul(text);
	switch (op) {
		case "length":
			return hangul.length;
		case "unitAt":
			return normalizeResult(testCase, hangul.get(args[0] as number));
		case "disassemble":
			return hangul.disassemble();
		case "disassembleToGroups":
			return normalizeResult(testCase, hangul.disassembleToGroups());
		case "getChoseong":
			return hangul.getChoseong();
		case "hasBatchim":
			return hangul.hasBatchim();
		case "josa":
			return hangul.josa(args[0] as string);
		case "josaParticle":
			return hangul.josaParticle(args[0] as string);
		case "containsChoseong":
			return hangul.containsChoseong(args[0] as string);
		case "findChoseong":
			return normalizeResult(
				testCase,
				hangul.findChoseong(args[0] as string),
			);
		case "findChoseongAll":
			return normalizeResult(
				testCase,
				hangul.findChoseongAll(args[0] as string),
			);
		default:
			throw new Error(`unknown node op: ${op}`);
	}
}

function callWasm(testCase: ContractCase): unknown {
	const { op, text, args = [], policy } = testCase;
	if (op === "assemble") return (wasmApi.assemble as any)(text, policy);
	if (op === "toNfc") return wasmApi.toNfc(text);
	if (op === "toConjoiningJamo") return wasmApi.toConjoiningJamo(text);
	if (op === "toCompatibilityJamo") return wasmApi.toCompatibilityJamo(text);

	switch (op) {
		case "length":
			return wasmApi.hangulLen(text);
		case "unitAt":
			return normalizeResult(testCase, wasmApi.unitAt(text, args[0] as number));
		case "disassemble":
			return wasmApi.disassemble(text);
		case "disassembleToGroups":
			return normalizeResult(testCase, wasmApi.disassembleToGroups(text));
		case "getChoseong":
			return wasmApi.getChoseong(text);
		case "hasBatchim":
			return wasmApi.hasBatchim(text);
		case "josa":
			return wasmApi.josa(text, args[0] as string);
		case "josaParticle":
			return wasmApi.josaParticle(text, args[0] as string);
		case "containsChoseong":
			return wasmApi.containsChoseong(text, args[0] as string);
		case "findChoseong":
			return normalizeResult(
				testCase,
				wasmApi.findChoseong(text, args[0] as string),
			);
		case "findChoseongAll":
			return normalizeResult(
				testCase,
				wasmApi.findChoseongAll(text, args[0] as string),
			);
		default:
			throw new Error(`unknown wasm op: ${op}`);
	}
}

describe("node/wasm api contract", () => {
	it("exposes the contracted exports", () => {
		for (const name of contract.exports.node) {
			expect((nodeApi as any)[name]).toBeDefined();
		}
		for (const name of contract.exports.wasm) {
			expect((wasmApi as any)[name]).toBeDefined();
		}
	});

	it("keeps assemble policy values in parity", () => {
		const policyValues = Object.getOwnPropertyNames(
			(nodeApi as any).AssemblePolicy,
		)
			.map((key) => (nodeApi as any).AssemblePolicy[key])
			.sort();
		expect(policyValues).toEqual([...contract.policies].sort());
	});

	for (const testCase of contract.cases) {
		it(testCase.id, () => {
			const nodeResult = callNode(testCase);
			const wasmResult = callWasm(testCase);

			expect(nodeResult).toEqual(testCase.expect);
			expect(wasmResult).toEqual(testCase.expect);
			expect(wasmResult).toEqual(nodeResult);
		});
	}

	for (const testCase of contract.errorCases) {
		it(testCase.id, () => {
			expect(() => callNode(testCase)).toThrow();
			expect(() => callWasm(testCase)).toThrow();
		});
	}
});
