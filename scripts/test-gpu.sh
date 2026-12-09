#!/bin/sh
# test-gpu.sh: the GPU golden tests (cat-render feature gpu-tests): offscreen renders against
# crates/cat-render/tests/golden/*.png. macOS with a GPU only. UPDATE_GOLDEN=1 rewrites the PNGs.
exec env FEATURES=cat-render/gpu-tests "$(dirname "$0")/test-rust.sh" golden "$@"
