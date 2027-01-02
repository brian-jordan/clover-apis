# clover-apis

Protobuf definitions shared between services.

| Path | Contents |
|---|---|
| `proto/camera/v1/` | Camera frame metadata (`FrameMetadata`, `PixelFormat`) |
| `proto/vision/v1/` | Objects found in a frame (`DetectedObjects`, `DetectedObject`, `BoundingBox`) |
| `Cargo.toml` | Rust crate manifest, at the root so the crate contains `proto/` |
| `rust/` | Rust crate sources: generates types from the protos with prost |

## Using from Rust

```toml
[dependencies]
clover-apis = { git = "ssh://git@github.com/brian-jordan/clover-apis.git" }
```

```rust
use clover_apis::camera::v1::{FrameMetadata, PixelFormat};
```

The code is generated at build time by `rust/build.rs`, so nothing generated is
committed and `protoc` is not needed.

## Using from C++

Point `protoc` at `proto/` in a checkout of this repo. visiond does this from
its `CMakeLists.txt`, with the checkout in `CLOVER_APIS_DIR`.

## Development

Requires [buf](https://buf.build/docs/installation) and, for the Rust crate,
cargo. After cloning, turn on the git hooks:

```sh
git config core.hooksPath .githooks
```

| When | Checks |
|---|---|
| pre-commit | `buf lint`, `buf format` |
| pre-push | `buf breaking` against `master`, `cargo test` |
| CI (push to `master`, pull requests) | all of the above |
