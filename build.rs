fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_prost_build::configure().compile_protos(
        &[
            "proto/social_types.proto",
            "proto/follows.proto",
            "proto/comments.proto",
        ],
        &["proto"],
    )?;
    Ok(())
}
