#!/usr/bin/env bun
/**
 * Drive the published Node native addon (package name "node") as a user would.
 * Run from the repo root via control-hangul so the workspace resolution works.
 *
 * Usage:
 *   bun .agents/skills/verify-rusty-hangul/bin/node-api.ts <op> --text <s> [--query q] [--pair pair] [--policy policy]
 *
 * Ops: disassemble | disassemble-groups | get-choseong | josa | josa-particle |
 *      assemble | contains-choseong | find-choseong | find-choseong-all |
 *      has-batchim | length | unit-at |
 *      to-nfc | to-conjoining-jamo | to-compatibility-jamo
 * Stdout is one JSON object. Diagnostics go to stderr.
 */

import {
	assemble,
	Hangul,
	toCompatibilityJamo,
	toConjoiningJamo,
	toNfc,
} from "../../../../node/index.js";

type Op =
	| "disassemble"
	| "disassemble-groups"
	| "get-choseong"
	| "josa"
	| "josa-particle"
	| "assemble"
	| "contains-choseong"
	| "find-choseong"
	| "find-choseong-all"
	| "has-batchim"
	| "length"
	| "unit-at"
	| "to-nfc"
	| "to-conjoining-jamo"
	| "to-compatibility-jamo";

const OPS: readonly Op[] = [
	"disassemble",
	"disassemble-groups",
	"get-choseong",
	"josa",
	"josa-particle",
	"assemble",
	"contains-choseong",
	"find-choseong",
	"find-choseong-all",
	"has-batchim",
	"length",
	"unit-at",
	"to-nfc",
	"to-conjoining-jamo",
	"to-compatibility-jamo",
];

function fail(message: string, extra: Record<string, unknown> = {}): never {
	console.log(JSON.stringify({ ok: false, error: message, ...extra }));
	process.exit(1);
}

function arg(name: string): string | undefined {
	const flag = `--${name}`;
	const index = process.argv.indexOf(flag);
	if (index === -1) {
		return undefined;
	}
	const value = process.argv[index + 1];
	if (value === undefined || value.startsWith("--")) {
		fail(`flag ${flag} requires a value`);
	}
	return value;
}

function requireArg(name: string): string {
	const value = arg(name);
	if (value === undefined) {
		fail(`missing required --${name}`);
	}
	return value;
}

function printOk(op: Op, result: unknown): void {
	console.log(JSON.stringify({ ok: true, op, result }));
}

const op = process.argv[2] as Op | undefined;
if (!op || op === "--help" || op === "-h") {
	console.error(
		`usage: node-api.ts <${OPS.join("|")}> --text <s> [--query q] [--pair pair] [--policy policy]`,
	);
	process.exit(op ? 0 : 2);
}

if (!OPS.includes(op)) {
	fail(`unknown op "${op}"`, { known: OPS });
}

try {
	switch (op) {
		case "disassemble": {
			printOk(op, new Hangul(requireArg("text")).disassemble());
			break;
		}
		case "disassemble-groups": {
			printOk(op, new Hangul(requireArg("text")).disassembleToGroups());
			break;
		}
		case "get-choseong": {
			printOk(op, new Hangul(requireArg("text")).getChoseong());
			break;
		}
		case "josa": {
			printOk(op, new Hangul(requireArg("text")).josa(requireArg("pair")));
			break;
		}
		case "josa-particle": {
			printOk(op, new Hangul(requireArg("text")).josaParticle(requireArg("pair")));
			break;
		}
		case "assemble": {
			const policy = arg("policy");
			printOk(
				op,
				policy === undefined
					? assemble(requireArg("text"))
					: assemble(requireArg("text"), policy as "next-syllable" | "compound-final"),
			);
			break;
		}
		case "contains-choseong": {
			printOk(
				op,
				new Hangul(requireArg("text")).containsChoseong(requireArg("query")),
			);
			break;
		}
		case "find-choseong": {
			const found = new Hangul(requireArg("text")).findChoseong(requireArg("query"));
			printOk(
				op,
				found === null
					? null
					: {
							unitStart: found.unitStart,
							unitEnd: found.unitEnd,
							utf8CodeUnitStart: found.utf8CodeUnitStart,
							utf8CodeUnitEnd: found.utf8CodeUnitEnd,
							utf16CodeUnitStart: found.utf16CodeUnitStart,
							utf16CodeUnitEnd: found.utf16CodeUnitEnd,
						},
			);
			break;
		}
		case "find-choseong-all": {
			const matches = new Hangul(requireArg("text")).findChoseongAll(requireArg("query"));
			printOk(
				op,
				matches.map((found) => ({
					unitStart: found.unitStart,
					unitEnd: found.unitEnd,
					utf8CodeUnitStart: found.utf8CodeUnitStart,
					utf8CodeUnitEnd: found.utf8CodeUnitEnd,
					utf16CodeUnitStart: found.utf16CodeUnitStart,
					utf16CodeUnitEnd: found.utf16CodeUnitEnd,
				})),
			);
			break;
		}
		case "to-nfc": {
			printOk(op, toNfc(requireArg("text")));
			break;
		}
		case "to-conjoining-jamo": {
			printOk(op, toConjoiningJamo(requireArg("text")));
			break;
		}
		case "to-compatibility-jamo": {
			printOk(op, toCompatibilityJamo(requireArg("text")));
			break;
		}
		case "has-batchim": {
			printOk(op, new Hangul(requireArg("text")).hasBatchim());
			break;
		}
		case "length": {
			printOk(op, new Hangul(requireArg("text")).length);
			break;
		}
		case "unit-at": {
			const indexRaw = requireArg("index");
			const index = Number(indexRaw);
			if (!Number.isInteger(index) || index < 0) {
				fail(`--index must be a non-negative integer, got "${indexRaw}"`);
			}
			const unit = new Hangul(requireArg("text")).get(index);
			printOk(
				op,
				unit === null
					? null
					: {
							original: unit.original,
							isHangul: unit.isHangul,
							choseong: unit.choseong,
							jungseong: unit.jungseong,
							jongseong: unit.jongseong,
							utf8CodeUnitStart: unit.utf8CodeUnitStart,
							utf8CodeUnitEnd: unit.utf8CodeUnitEnd,
							utf16CodeUnitStart: unit.utf16CodeUnitStart,
							utf16CodeUnitEnd: unit.utf16CodeUnitEnd,
						},
			);
			break;
		}
	}
} catch (error) {
	const message = error instanceof Error ? error.message : String(error);
	fail(message, { op });
}
