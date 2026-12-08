use cpal::Data;
use cpal::traits::{DeviceTrait, HostTrait};

pub fn init_voice() {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .expect("no output device available");

    let stream = device.build_output_stream(
        cpal::StreamConfig {
            channels: 1,
            sample_rate: 10,
            buffer_size: cpal::BufferSize::Default,
        },
        move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
            // react to stream events and read or write stream data here.
        },
        move |err| {
            // react to errors here.
        },
        None, // Timeout for stream initialization: None = wait indefinitely,
              // Some(Duration) = time to wait for the backend to initialize the stream.
    );
}
