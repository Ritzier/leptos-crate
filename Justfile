# Justfile for the use_* Leptos hooks workspace
#
# Mirrors the `.github/workflows/wasm-test.yml` workflow locally:
#   - `just lint`          runs Clippy for `wasm32` across the workspace
#   - `just test`          runs headless-Chrome WASM tests for every crate
#   - `just test <name>`   runs headless-Chrome WASM tests for one crate
#   - `just test-all`      runs all crates in parallel (PARALLEL=N to override)
#   - `just ci`            runs `fmt-check`, `lint`, then `test-all`
#   - `just setup`         installs toolchain + wasm-pack prerequisites

# List available recipes
default:
    @just --list

# Crates under crates/ (discovered once at parse time)
crates := `for d in crates/*/; do [ -f "${d}Cargo.toml" ] && basename "$d"; done`

# Default parallelism for `test-all` (override with `PARALLEL=N just test-all`,
# or `PARALLEL=0` for one job per CPU core)
default_jobs := "16"

# Install prerequisites (run once after cloning)
setup:
    rustup target add wasm32-unknown-unknown
    cargo binstall wasm-pack --locked

# Format the workspace
fmt:
    cargo fmt --all

# Check formatting without rewriting
fmt-check:
    cargo fmt --all --check

# Run Clippy for `wasm32` across the workspace
lint:
    cargo clippy --locked --workspace --target wasm32-unknown-unknown \
        --lib -- -D warnings

# Run headless-Chrome WASM tests for one crate, or all crates if no name given
test crate="":
    #!/usr/bin/env bash
    set -euo pipefail

    run_one() {
        local crate="$1"
        local log rc
        log=$(mktemp)
        if (cd "crates/$crate" && \
            wasm-pack test --headless --chrome -- --locked) >"$log" 2>&1; then
            rc=0
        else
            rc=$?
        fi
        echo "::group::wasm-pack test $crate"
        cat "$log"
        echo "::endgroup::"
        rm -f "$log"
        return "$rc"
    }

    if [[ -z "{{ crate }}" ]]; then
        mapfile -t all_crates <<< "{{ crates }}"
        if (( ${#all_crates[@]} == 0 )); then
            echo "error: no crates found under crates/" >&2
            exit 1
        fi
        for c in "${all_crates[@]}"; do
            run_one "$c"
        done
    else
        if [[ ! "{{ crate }}" =~ ^[A-Za-z0-9_-]+$ ]]; then
            echo "error: invalid crate name '{{ crate }}'" >&2
            exit 1
        fi
        if [[ ! -f "crates/{{ crate }}/Cargo.toml" ]]; then
            echo "error: unknown crate '{{ crate }}'" >&2
            exit 1
        fi
        run_one "{{ crate }}"
    fi

# Run all crates concurrently, capturing per-crate logs
test-all:
    #!/usr/bin/env bash
    set -euo pipefail

    mapfile -t all_crates <<< "{{ crates }}"
    (( ${#all_crates[@]} )) || { echo "error: no crates found under crates/" >&2; exit 1; }

    jobs=${PARALLEL:-{{ default_jobs }}}
    echo "Testing ${#all_crates[@]} crates, up to $jobs in parallel"

    printf '%s\n' "${all_crates[@]}" | xargs -P "$jobs" -I{} bash -c '
        set -uo pipefail
        crate="$1"
        log=$(mktemp)
        if (cd "crates/$crate" && \
            wasm-pack test --headless --chrome -- --locked) >"$log" 2>&1; then
            rc=0
        else
            rc=$?
        fi
        {
            printf "::group::wasm-pack test %s\n" "$crate"
            cat "$log"
            printf "::endgroup::\n"
        }
        rm -f "$log"
        exit $rc
    ' _ {}

# What CI does
ci: fmt-check lint test-all
