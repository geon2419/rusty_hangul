test:
    #!/usr/bin/env bash
    set -euo pipefail
    cargo test --workspace --all-targets
    bun run node:build
    bun test
    (cd wasm && wasm-pack test --node)

bench:
    #!/usr/bin/env bash
    set -euo pipefail
    bun run bench:report
