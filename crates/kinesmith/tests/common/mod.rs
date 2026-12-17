//! The fake speech provider the render tests point their settings at: it answers every request with the same WAV.

use std::{
    iter,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
};

use tiny_http::{Response, Server};

/// A second of 24 kHz, mono, 16-bit silence.
fn one_second_wav() -> Vec<u8> {
    let data_bytes = 48_000u32;
    let header = [
        b"RIFF".as_slice(),
        &(36 + data_bytes).to_le_bytes(),
        b"WAVE",
        b"fmt ",
        &16u32.to_le_bytes(),
        &1u16.to_le_bytes(),
        &1u16.to_le_bytes(),
        &24_000u32.to_le_bytes(),
        &48_000u32.to_le_bytes(),
        &2u16.to_le_bytes(),
        &16u16.to_le_bytes(),
        b"data",
        &data_bytes.to_le_bytes(),
    ]
    .concat();
    header.into_iter().chain(iter::repeat_n(0, data_bytes as usize)).collect()
}

/// Starts a fake provider that answers every request with [`one_second_wav`], and gives its URL and how many requests it has had.
pub fn fake_provider() -> (String, Arc<AtomicUsize>) {
    let server = Server::http("127.0.0.1:0").expect("the fake provider listens");
    let url = format!("http://{}/api/v1", server.server_addr().to_ip().expect("a TCP address"));
    let requests = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&requests);
    thread::spawn(move || {
        server.incoming_requests().for_each(|request| {
            counted.fetch_add(1, Ordering::SeqCst);
            let _ = request.respond(Response::from_data(one_second_wav()));
        })
    });
    (url, requests)
}
