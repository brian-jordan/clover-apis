//! Rust types generated from the clover-apis protobuf definitions.

pub mod camera {
    pub mod v1 {
        include!(concat!(env!("OUT_DIR"), "/camera.v1.rs"));
    }
}

#[cfg(test)]
mod tests {
    use super::camera::v1::{FrameMetadata, PixelFormat};
    use prost::Message;

    #[test]
    fn frame_metadata_round_trips() {
        let metadata = FrameMetadata {
            session_id: 1,
            sequence: 2,
            width: 640,
            height: 480,
            format: PixelFormat::Nv12 as i32,
            stride: 640,
            capture_time_ns: 3,
            publish_time_ns: 4,
            publish_wall_time_ns: 5,
            frame_rate: 30,
        };
        let decoded = FrameMetadata::decode(metadata.encode_to_vec().as_slice()).unwrap();
        assert_eq!(metadata, decoded);
    }
}
