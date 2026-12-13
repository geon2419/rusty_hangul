#!/usr/bin/env bun
/**
 * Drive the published Node native addon (package name "node") as a user would.
 * Run from the repo root via control-hangul so the workspace resolution works.
 *
 * Usage:
 *   bun .agents/skills/verify-rusty-hangul/bin/node-api.ts <op> --text <s> [--query q] [--pair pair] [--policy policy]
 *
 * Ops: disassemble | get-choseong | josa | josa-particle | assemble |
 *      contains-choseong | find-choseong | has-batchim | length
 * Stdout is one JSON object. Diagnostics go to stderr.
 */

import { assemble, Hangul } from "../../../../node/index.js";

type Op =
	| "disassemble"
	| "get-choseong"
	| "josa"
	| "josa-particle"
	| "assemble"
	| "contains-choseong"
	| "find-choseong"
	| "has-batchim"
	| "length";

const OPS: readonly Op[] = [
	"disassemble",
	"get-choseong",
	"josa",
	"josa-particle",
	"assemble",
	"contains-choseong",
	"find-choseong",
	"has-batchim",
	"length",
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
							start: found.start,
							end: found.end,
							byteStart: found.byteStart,
							byteEnd: found.byteEnd,
						},
			);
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
	}
} catch (error) {
	const message = error instanceof Error ? error.message : String(error);
	fail(message, { op });
}
