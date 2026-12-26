// Compiles the protos in ../proto into Rust with prost. protox is a pure
// Rust proto compiler, so protoc does not need to be installed.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let protos = ["camera/v1/frame_metadata.proto"];
    let fds = protox::compile(protos, ["../proto"])?;
    prost_build::compile_fds(fds)?;
    println!("cargo:rerun-if-changed=../proto");
    Ok(())
}
