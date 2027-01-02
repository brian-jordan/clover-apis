// Compiles the protos in proto/ into Rust with prost. protox is a pure Rust
// proto compiler, so protoc does not need to be installed. Paths are relative
// to the crate root, where Cargo runs build scripts.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let protos = [
        "camera/v1/frame_metadata.proto",
        "vision/v1/detected_objects.proto",
    ];
    let fds = protox::compile(protos, ["proto"])?;
    prost_build::compile_fds(fds)?;
    println!("cargo:rerun-if-changed=proto");
    Ok(())
}
