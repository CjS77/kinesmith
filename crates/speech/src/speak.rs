//! The translation layer in front of the speech provider: the rest of kinesmith asks for some text in a voice and gets WAV bytes
//! back. The provider's API, and the command line of the curl that reaches it, stay in here; their failures come out as
//! `SpeechError`s.
//!
//! curl is the copy installed on `PATH`, run like ffmpeg in assembly. It speaks both HTTPS and Unix sockets, so the provider can be
//! reached directly or through a local proxy such as iron-vault.

use std::{
    env, fmt,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

use serde_json::json;

use crate::settings::{Provider, ProviderKind, Voice};

/// What curl is asked to print after the answer's body: its three-digit HTTP status.
const STATUS_WRITE_OUT: &str = "%{http_code}";

/// curl's exit code when it couldn't connect to the server, or to the Unix socket.
const COULDNT_CONNECT: i32 = 7;

/// Why the provider couldn't be asked, or wouldn't speak.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpeechError {
    /// `curl` is not on `PATH`.
    CurlNotFound,
    /// The settings' `key_env` names an environment variable that isn't set.
    KeyNotSet { key_env: String },
    /// The settings' Unix socket can't be connected to.
    SocketUnreachable { socket: PathBuf },
    /// The provider answered with a status other than 2xx; `message` is its body, trimmed.
    Refused { status: u16, message: String },
    /// curl failed some other way; `reason` is the last non-empty line of its stderr.
    CurlFailed { reason: String },
}

impl fmt::Display for SpeechError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CurlNotFound => write!(f, "can't find curl: it is not on PATH"),
            Self::KeyNotSet { key_env } => write!(f, "the speech provider's key is not set: ${key_env} is not in the environment"),
            Self::SocketUnreachable { socket } => {
                write!(
                    f,
                    "can't reach the speech provider through {}; is the proxy running and unlocked?",
                    socket.display()
                )
            }
            Self::Refused { status, message } => write!(f, "the speech provider answered {status}: {message}"),
            Self::CurlFailed { reason } => write!(f, "curl failed: {reason}"),
        }
    }
}

impl std::error::Error for SpeechError {}

/// Speaks `text` in `voice` through `provider`, and returns the WAV bytes.
pub fn speak(provider: &Provider, voice: &Voice, text: &str) -> Result<Vec<u8>, SpeechError> {
    let key = provider.key_env().map(bearer_key).transpose()?;
    speak_with_key(provider, voice, text, key.as_deref())
}

fn bearer_key(key_env: &str) -> Result<String, SpeechError> {
    env::var(key_env).map_err(|_| SpeechError::KeyNotSet {
        key_env: key_env.to_owned(),
    })
}

fn speak_with_key(provider: &Provider, voice: &Voice, text: &str, key: Option<&str>) -> Result<Vec<u8>, SpeechError> {
    match provider.kind() {
        ProviderKind::Venice => post(
            &format!("{}/audio/speech", provider.url()),
            &venice_body(voice, text),
            provider.socket(),
            key,
        ),
    }
}

/// Venice's speech request, asking for WAV. A voice's style goes in as Venice's style `prompt`; models that don't take one ignore it.
fn venice_body(voice: &Voice, text: &str) -> String {
    let mut body = json!({ "model": voice.model, "voice": voice.voice, "input": text, "response_format": "wav" });
    if let Some(style) = &voice.style {
        body["prompt"] = json!(style);
    }
    body.to_string()
}

/// POSTs the JSON `body` to `url` with curl, and returns the answer's body if its status is 2xx.
fn post(url: &str, body: &str, socket: Option<&Path>, key: Option<&str>) -> Result<Vec<u8>, SpeechError> {
    let output = run_curl(curl(url, body, socket), &curl_config(key))?;
    match (output.status.code(), socket) {
        (Some(0), _) => answer(output.stdout),
        (Some(COULDNT_CONNECT), Some(socket)) => Err(SpeechError::SocketUnreachable {
            socket: socket.to_path_buf(),
        }),
        _ => Err(SpeechError::CurlFailed { reason: failure(&output) }),
    }
}

/// curl, set to read its config from stdin and print the answer's body followed by its status.
fn curl(url: &str, body: &str, socket: Option<&Path>) -> Command {
    let mut command = Command::new("curl");
    command.args([
        "--silent",
        "--show-error",
        "--config",
        "-",
        "--header",
        "Content-Type: application/json",
    ]);
    command.args(["--data-raw", body, "--write-out", STATUS_WRITE_OUT, url]);
    if let Some(socket) = socket {
        command.arg("--unix-socket").arg(socket);
    }
    command
}

/// The config curl reads on stdin: the authorization header, if there is a key, so the key never shows in the process list.
fn curl_config(key: Option<&str>) -> String {
    key.map(|key| {
        format!(
            "header = \"Authorization: Bearer {}\"\n",
            key.replace('\\', "\\\\").replace('"', "\\\"")
        )
    })
    .unwrap_or_default()
}

/// Runs `command`, writing `config` to its stdin, and waits for it to finish.
fn run_curl(mut command: Command, config: &str) -> Result<Output, SpeechError> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| match e.kind() {
            ErrorKind::NotFound => SpeechError::CurlNotFound,
            _ => SpeechError::CurlFailed {
                reason: format!("can't start curl: {e}"),
            },
        })?;
    // Dropping stdin after writing closes it, so curl sees the end of its config.
    let written = child.stdin.take().expect("stdin is piped").write_all(config.as_bytes());
    let output = child
        .wait_with_output()
        .map_err(|e| SpeechError::CurlFailed { reason: e.to_string() })?;
    written.map(|()| output).map_err(|e| SpeechError::CurlFailed {
        reason: format!("can't write curl's config: {e}"),
    })
}

/// Splits curl's stdout into the body and the status after it, and keeps the body if the status is 2xx.
fn answer(mut stdout: Vec<u8>) -> Result<Vec<u8>, SpeechError> {
    let status = stdout.split_off(stdout.len().saturating_sub(3));
    let status = String::from_utf8_lossy(&status).parse().unwrap_or(0);
    match status {
        200..=299 => Ok(stdout),
        _ => Err(SpeechError::Refused {
            status,
            message: String::from_utf8_lossy(&stdout).trim().to_owned(),
        }),
    }
}

/// The last non-empty line of curl's stderr, or how it exited if it printed nothing.
fn failure(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr)
        .lines()
        .map(str::trim)
        .rfind(|line| !line.is_empty())
        .map_or_else(|| output.status.to_string(), str::to_owned)
}

#[cfg(test)]
mod tests {
    use std::{process, thread, thread::JoinHandle};

    use serde_json::Value;
    use tiny_http::{Response, Server};

    use super::*;

    /// What the fake provider was sent.
    #[derive(Debug)]
    struct Sent {
        method: String,
        path: String,
        authorization: Option<String>,
        body: Value,
    }

    /// Answers one request on `server` with `status` and `answer`, and returns what was sent.
    fn answer_once(server: Server, status: u16, answer: &'static [u8]) -> JoinHandle<Sent> {
        thread::spawn(move || {
            let mut request = server.recv().expect("a request arrives");
            let mut body = String::new();
            request.as_reader().read_to_string(&mut body).expect("the body is read");
            let sent = Sent {
                method: request.method().to_string(),
                path: request.url().to_owned(),
                authorization: request
                    .headers()
                    .iter()
                    .find(|header| header.field.equiv("Authorization"))
                    .map(|header| header.value.to_string()),
                body: serde_json::from_str(&body).expect("the body is JSON"),
            };
            request
                .respond(Response::from_data(answer).with_status_code(status))
                .expect("the answer is sent");
            sent
        })
    }

    fn provider(settings: &str) -> Provider {
        toml::from_str(settings).expect("provider parses")
    }

    fn narrator() -> Voice {
        Voice {
            provider: ProviderKind::Venice,
            model: "tts-kokoro".into(),
            voice: "bm_george".into(),
            style: None,
        }
    }

    fn sent_body(voice: &Voice) -> serde_json::Value {
        serde_json::from_str(&venice_body(voice, "Hello.")).expect("the body is JSON")
    }

    fn tcp_server() -> (Server, String) {
        let server = Server::http("127.0.0.1:0").expect("the fake provider listens");
        let url = format!("http://{}/api/v1", server.server_addr().to_ip().expect("a TCP address"));
        (server, url)
    }

    const WAV: &[u8] = b"RIFF\x24\0\0\0WAVEfmt ";

    #[test]
    fn the_request_is_venices_and_the_wav_comes_back() {
        let (server, url) = tcp_server();
        let sent = answer_once(server, 200, WAV);
        let spoken = speak_with_key(&provider(&format!("url = {url:?}")), &narrator(), "Hello.", Some("k\"ey"));
        assert_eq!(spoken, Ok(WAV.to_vec()));
        let sent = sent.join().expect("the fake provider answers");
        assert_eq!((sent.method.as_str(), sent.path.as_str()), ("POST", "/api/v1/audio/speech"));
        assert_eq!(sent.authorization.as_deref(), Some("Bearer k\"ey"));
        assert_eq!(
            sent.body,
            json!({ "model": "tts-kokoro", "voice": "bm_george", "input": "Hello.", "response_format": "wav" })
        );
    }

    #[test]
    fn a_style_is_sent_as_the_prompt() {
        let styled = Voice {
            style: Some("Bright and warm.".into()),
            ..narrator()
        };
        assert_eq!(sent_body(&styled)["prompt"], "Bright and warm.");
    }

    #[test]
    fn no_style_sends_no_prompt() {
        assert_eq!(sent_body(&narrator()).get("prompt"), None);
    }

    #[test]
    fn no_key_sends_no_authorization() {
        let (server, url) = tcp_server();
        let sent = answer_once(server, 200, WAV);
        assert_eq!(speak(&provider(&format!("url = {url:?}")), &narrator(), "Hello."), Ok(WAV.to_vec()));
        assert_eq!(sent.join().expect("the fake provider answers").authorization, None);
    }

    #[test]
    fn a_refusal_carries_the_providers_message() {
        let (server, url) = tcp_server();
        let sent = answer_once(server, 400, b"  {\"error\": \"voice not found\"}\n");
        let refused = speak(&provider(&format!("url = {url:?}")), &narrator(), "Hello.");
        assert_eq!(
            refused,
            Err(SpeechError::Refused {
                status: 400,
                message: "{\"error\": \"voice not found\"}".into()
            })
        );
        sent.join().expect("the fake provider answers");
    }

    fn socket_path(name: &str) -> PathBuf {
        let path = env::temp_dir().join(format!("kinesmith-speak-{name}-{}.sock", process::id()));
        let _ = std::fs::remove_file(&path);
        path
    }

    #[test]
    fn the_request_goes_through_the_unix_socket() {
        let socket = socket_path("served");
        let sent = answer_once(Server::http_unix(&socket).expect("the fake proxy listens"), 200, WAV);
        let settings = format!("url = \"http://local/venice/api/v1\"\nsocket = {:?}", socket.display().to_string());
        let spoken = speak_with_key(&provider(&settings), &narrator(), "Hello.", Some("key"));
        assert_eq!(spoken, Ok(WAV.to_vec()));
        let sent = sent.join().expect("the fake proxy answers");
        assert_eq!(sent.path, "/venice/api/v1/audio/speech");
        assert_eq!(sent.authorization.as_deref(), Some("Bearer key"));
        let _ = std::fs::remove_file(&socket);
    }

    #[test]
    fn a_socket_nobody_listens_on_is_named() {
        let socket = socket_path("absent");
        let settings = format!("url = \"http://local/venice/api/v1\"\nsocket = {:?}", socket.display().to_string());
        assert_eq!(
            speak(&provider(&settings), &narrator(), "Hello."),
            Err(SpeechError::SocketUnreachable { socket })
        );
    }

    #[test]
    fn an_unset_key_variable_is_named() {
        let settings = "key_env = \"KINESMITH_TEST_KEY_THAT_IS_NEVER_SET\"";
        assert_eq!(
            speak(&provider(settings), &narrator(), "Hello."),
            Err(SpeechError::KeyNotSet {
                key_env: "KINESMITH_TEST_KEY_THAT_IS_NEVER_SET".into()
            })
        );
    }
}
