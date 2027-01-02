//! Rust types generated from the clover-apis protobuf definitions.

pub mod camera {
    pub mod v1 {
        include!(concat!(env!("OUT_DIR"), "/camera.v1.rs"));
    }
}

pub mod vision {
    pub mod v1 {
        include!(concat!(env!("OUT_DIR"), "/vision.v1.rs"));
    }
}

#[cfg(test)]
mod tests {
    use super::camera::v1::{FrameMetadata, PixelFormat};
    use super::vision::v1::{BoundingBox, DetectedObject, DetectedObjects};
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

    #[test]
    fn detected_objects_round_trips() {
        let objects = DetectedObjects {
            session_id: 1,
            sequence: 2,
            capture_time_ns: 3,
            publish_time_ns: 4,
            publish_wall_time_ns: 5,
            objects: vec![DetectedObject {
                r#box: Some(BoundingBox {
                    x_min: 0.1,
                    y_min: 0.2,
                    x_max: 0.3,
                    y_max: 0.4,
                }),
                class_id: 1,
                class_name: "person".into(),
                score: 0.9,
            }],
        };
        let decoded = DetectedObjects::decode(objects.encode_to_vec().as_slice()).unwrap();
        assert_eq!(objects, decoded);
    }
}
