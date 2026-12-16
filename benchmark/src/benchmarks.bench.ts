import { test } from "vitest";

import { benchmarks, verifyLanes } from "./lanes";

const benchOption = {
	iterations: 10000,
	time: 0,
};

verifyLanes();

for (const benchmark of benchmarks) {
	test(benchmark.label, async ({ bench }) => {
		if (benchmark.lanes.length === 1) {
			const [lane] = benchmark.lanes;
			await bench(lane.name, () => lane.run()).run(benchOption);
			return;
		}

		await bench.compare(
			...benchmark.lanes.map((lane) => bench(lane.name, () => lane.run())),
			benchOption,
		);
	});
}
