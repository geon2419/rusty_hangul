#!/usr/bin/env bun
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
const errors: string[] = [];

function read(path: string): string {
	return readFileSync(join(root, path), "utf8");
}

function fail(message: string): void {
	errors.push(message);
}

function cargoPackageVersion(path: string): string {
	const match = /^\s*version\s*=\s*"([^"]+)"/m.exec(read(path));
	if (!match) {
		fail(`${path}: missing package version`);
		return "";
	}
	return match[1];
}

const version = cargoPackageVersion("core/Cargo.toml");

const workspaceToml = read("Cargo.toml");
const membersMatch = /members\s*=\s*\[([^\]]+)\]/.exec(workspaceToml);
if (!membersMatch) {
	fail("Cargo.toml: missing workspace members");
}
const members = [...(membersMatch?.[1] ?? "").matchAll(/"([^"]+)"/g)].map(
	(match) => match[1],
);

for (const member of members) {
	const memberVersion = cargoPackageVersion(`${member}/Cargo.toml`);
	if (memberVersion !== version) {
		fail(`${member}/Cargo.toml: version ${memberVersion || "<missing>"} != ${version}`);
	}
}

for (const path of [
	"package.json",
	"node/package.json",
	"wasm/package.json",
	"benchmark/package.json",
]) {
	const pkg = JSON.parse(read(path)) as { version?: string };
	if (pkg.version !== version) {
		fail(`${path}: version ${pkg.version ?? "<missing>"} != ${version}`);
	}
}

for (const path of ["README.md", "README.ko.md", "llms.txt"]) {
	if (!read(path).includes(version)) {
		fail(`${path}: does not mention ${version}`);
	}
}

if (errors.length > 0) {
	console.error("version consistency check failed:");
	for (const error of errors) {
		console.error(`- ${error}`);
	}
	process.exit(1);
}

console.log(`version ${version} is consistent`);
