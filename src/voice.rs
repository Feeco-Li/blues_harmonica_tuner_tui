use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Data, Host};
use cpal::{Device, Stream};
use std::fmt;

pub struct Voice {
    pub host: Host,
    pub device: Option<Device>,
    pub stream: Option<Stream>,
}

impl Voice {
    pub fn new() -> Self {
        let host = cpal::default_host();
        let device: Device = host
            .default_input_device()
            .expect("failed to enumerate audio devices");

        Self {
            host,
            device: Some(device),
            stream: None,
        }
    }

    pub fn start_streaming(&mut self) {
        let device = self.device.as_ref().expect("No input device found");
        let mut supported_config_range = device
            .supported_input_configs()
            .expect("Not supported config range");

        let support_config = supported_config_range
            .next()
            .expect("No supported config?!")
            .with_max_sample_rate();

        let stream = device
            .build_input_stream(
                support_config.into(),
                move |data: &[f32], _: &cpal::InputCallbackInfo| {
                    // Read input samples from `data` here.
                    println!("stream buffer");
                },
                move |err| {
                    eprintln!("stream error: {err}");
                },
                None,
            )
            .expect("Failed to build input stream");

        stream.play().expect("failed");
        self.stream = Some(stream);
    }
}
