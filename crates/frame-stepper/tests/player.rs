//! The player opened in the installed headless Chrome, with fixture pages standing in for the real player.

use std::{env, fs, io::Cursor, process, thread};

use kinesmith_frame_stepper::{FrameStepperError, Player};
use kinesmith_running_order::{Length, VideoTime};
use tiny_http::{Header, Response, Server};

/// A fake player whose `draw(t)` paints the whole stage rgb(20t, 120, 200).
const COLOUR_FROM_T: &str = r#"<!doctype html>
<body style="margin: 0">
<div id="stage" style="width: 100vw; height: 100vh"></div>
<script>
window.kinesmith = {
    ready: Promise.resolve(),
    draw: async (t) => {
        document.getElementById("stage").style.background = `rgb(${20 * t}, 120, 200)`;
    },
};
</script>"#;

/// A fake player whose `ready` rejects.
const READY_REJECTS: &str = r#"<!doctype html>
<script>
window.kinesmith = {
    ready: Promise.reject(new Error("the running order is missing")),
    draw: async () => {},
};
</script>"#;

/// Serves `html` for every request, on a port of its own, and returns the page's URL.
fn serve(html: &'static str) -> String {
    let server = Server::http("127.0.0.1:0").unwrap();
    let url = format!("http://{}/", server.server_addr().to_ip().unwrap());
    let content_type = Header::from_bytes("Content-Type", "text/html").unwrap();
    thread::spawn(move || {
        server.incoming_requests().for_each(|request| {
            let _ = request.respond(Response::from_string(html).with_header(content_type.clone()));
        })
    });
    url
}

/// A PNG's width, height and RGBA pixels.
fn decode_png(bytes: &[u8]) -> (u32, u32, Vec<[u8; 4]>) {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
    let mut reader = decoder.read_info().unwrap();
    let mut buffer = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buffer).unwrap();
    (info.width, info.height, buffer[..info.buffer_size()].as_chunks::<4>().0.to_vec())
}

#[test]
fn a_frame_is_a_3840x2160_png_of_the_stage_drawn_at_its_video_time() {
    let mut player = Player::open(&serve(COLOUR_FROM_T)).unwrap();
    let frame = player.frame_at(VideoTime::try_from(4.5).unwrap()).unwrap();
    let (width, height, pixels) = decode_png(frame.png());
    assert_eq!((width, height), (3840, 2160));
    assert!(
        pixels.iter().all(|&pixel| pixel == [90, 120, 200, 255]),
        "not every pixel is rgb(90, 120, 200)"
    );
}

#[test]
fn a_player_whose_ready_rejects_gives_a_page_error_with_its_message() {
    let error = Player::open(&serve(READY_REJECTS)).err().unwrap();
    assert_eq!(
        error,
        FrameStepperError::PageError {
            message: "Error: the running order is missing".to_owned()
        }
    );
}

#[test]
fn a_print_of_a_tenth_of_a_second_is_written_as_three_numbered_pngs() {
    let folder = env::temp_dir().join(format!("kinesmith-frame-stepper-test-{}", process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    let mut reported = Vec::new();
    let mut player = Player::open(&serve(COLOUR_FROM_T)).unwrap();
    player
        .write_frames(Length::try_from(0.1).unwrap(), None, &folder, |done, total| {
            reported.push((done, total))
        })
        .unwrap();
    let mut written: Vec<String> = fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    written.sort();
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!(written, ["000000.png", "000001.png", "000002.png"]);
    assert_eq!(reported, [(1, 3), (2, 3), (3, 3)]);
}
