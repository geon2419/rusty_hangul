test: check-version
    #!/usr/bin/env bash
    set -euo pipefail
    cargo test --workspace --all-targets
    cargo test --workspace --doc
    bun run node:build
    bun run wasm:build
    bun test
    (cd wasm && wasm-pack test --node)

check-version:
    #!/usr/bin/env bash
    set -euo pipefail
    bun scripts/check-version.ts

bench:
    #!/usr/bin/env bash
    set -euo pipefail
    bun run bench:report
