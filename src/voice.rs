use cpal::Data;
use cpal::traits::{DeviceTrait, HostTrait};

pub fn init_voice() {
    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .expect("no output device available");

    let mut supported_configs_range = device
        .supported_input_configs()
        .expect("error while querying configs");

    let supported_config = supported_configs_range
        .next()
        .expect("no supported config?!")
        .with_max_sample_rate();

    let stream = device.build_output_stream(
        supported_config.config(),
        move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
            // react to stream events and read or write stream data here.
            println!("{:?}", data);
        },
        move |err| {
            // react to errors here.
            println!("{:?}", err);
        },
        None, // Timeout for stream initialization: None = wait indefinitely,
              // Some(Duration) = time to wait for the backend to initialize the stream.
    );
}
