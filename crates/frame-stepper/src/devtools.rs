//! The translation layer in front of the Chrome DevTools Protocol, and the only place in kinesmith that speaks it.
//!
//! The rest of the frame stepper opens a tab, sends it to a page, awaits a script and takes a picture; the protocol's commands,
//! sessions and replies stay in here, and its failures come out as `FrameStepperError`s.

use std::net::TcpStream;

use data_encoding::BASE64;
use serde_json::{Value, json};
use tungstenite::{Message, WebSocket, client::connect_with_config, protocol::WebSocketConfig, stream::MaybeTlsStream};

use crate::FrameStepperError;

/// The viewport, in CSS pixels: the player's stage.
const VIEWPORT: (u32, u32) = (1920, 1080);

/// Device pixels per CSS pixel, so a frame is 3840x2160.
const DEVICE_SCALE_FACTOR: u32 = 2;

/// A tab in Chrome at the viewport and scale of a frame, reached through Chrome's DevTools socket.
pub(crate) struct Tab {
    connection: Connection,
    session: String,
}

impl Tab {
    /// Opens a blank tab in the Chrome whose DevTools socket is at `devtools_url`.
    pub(crate) fn open(devtools_url: &str) -> Result<Self, FrameStepperError> {
        let mut connection = Connection::open(devtools_url)?;
        let target = connection.send(None, "Target.createTarget", json!({ "url": "about:blank" }))?;
        let attached = connection.send(
            None,
            "Target.attachToTarget",
            json!({ "targetId": target["targetId"], "flatten": true }),
        )?;
        let session = text_field(&attached, "sessionId")?;
        let mut tab = Self { connection, session };
        let (width, height) = VIEWPORT;
        let metrics = json!({ "width": width, "height": height, "deviceScaleFactor": DEVICE_SCALE_FACTOR, "mobile": false });
        tab.send("Emulation.setDeviceMetricsOverride", metrics)?;
        Ok(tab)
    }

    /// Sends the tab to `url`. A page that can't be fetched is a page error naming the URL.
    pub(crate) fn navigate(&mut self, url: &str) -> Result<(), FrameStepperError> {
        let navigated = self.send("Page.navigate", json!({ "url": url }))?;
        match navigated["errorText"].as_str() {
            Some(error) if !error.is_empty() => Err(FrameStepperError::PageError {
                message: format!("can't open {url}: {error}"),
            }),
            _ => Ok(()),
        }
    }

    /// Runs `script` in the page and waits for it to settle. A throw or a rejection is a page error with the page's own message.
    pub(crate) fn await_script(&mut self, script: &str) -> Result<(), FrameStepperError> {
        let evaluated = self.send("Runtime.evaluate", json!({ "expression": script, "awaitPromise": true }))?;
        match evaluated.get("exceptionDetails") {
            Some(details) => Err(FrameStepperError::PageError {
                message: thrown_message(details),
            }),
            None => Ok(()),
        }
    }

    /// Takes a picture of the viewport as a PNG.
    pub(crate) fn capture_png(&mut self) -> Result<Vec<u8>, FrameStepperError> {
        let captured = self.send("Page.captureScreenshot", json!({ "format": "png" }))?;
        BASE64
            .decode(text_field(&captured, "data")?.as_bytes())
            .map_err(|e| chrome_failed(format!("the PNG is not base64: {e}")))
    }

    /// Asks Chrome to close: all of it, not only this tab.
    pub(crate) fn close_chrome(&mut self) -> Result<(), FrameStepperError> {
        self.connection.send(None, "Browser.close", json!({})).map(drop)
    }

    fn send(&mut self, method: &str, params: Value) -> Result<Value, FrameStepperError> {
        self.connection.send(Some(&self.session), method, params)
    }
}

/// Chrome's DevTools socket, with the id of the last command sent on it.
struct Connection {
    socket: WebSocket<MaybeTlsStream<TcpStream>>,
    last_id: u64,
}

impl Connection {
    fn open(devtools_url: &str) -> Result<Self, FrameStepperError> {
        // A 4K frame's PNG, in base64, can be bigger than tungstenite's default limits on a message.
        let config = WebSocketConfig::default().max_message_size(None).max_frame_size(None);
        let (socket, _) = connect_with_config(devtools_url, Some(config), 0)
            .map_err(|e| chrome_failed(format!("can't connect to Chrome's DevTools socket: {e}")))?;
        Ok(Self { socket, last_id: 0 })
    }

    /// Sends a command, to the tab of `session` or else to Chrome itself, and waits for its result.
    fn send(&mut self, session: Option<&str>, method: &str, params: Value) -> Result<Value, FrameStepperError> {
        self.last_id += 1;
        let mut command = json!({ "id": self.last_id, "method": method, "params": params });
        if let Some(session) = session {
            command["sessionId"] = json!(session);
        }
        self.socket.send(Message::text(command.to_string())).map_err(|e| lost_socket(&e))?;
        self.reply_to(self.last_id)
    }

    /// Reads messages until the reply to command `id`, skipping events and replies to anything else.
    fn reply_to(&mut self, id: u64) -> Result<Value, FrameStepperError> {
        loop {
            let message = self.socket.read().map_err(|e| lost_socket(&e))?;
            if let Some(reply) = message
                .to_text()
                .ok()
                .and_then(|text| serde_json::from_str::<Value>(text).ok())
                .filter(|reply| reply["id"] == id)
            {
                return command_result(reply);
            }
        }
    }
}

/// A reply's `result`, or its `error`'s message.
fn command_result(mut reply: Value) -> Result<Value, FrameStepperError> {
    match reply.get("error") {
        Some(error) => Err(chrome_failed(format!(
            "Chrome refused a command: {}",
            error["message"].as_str().unwrap_or("no reason given")
        ))),
        None => Ok(reply["result"].take()),
    }
}

/// What the page threw or rejected with: an error's first line, such as `Error: no running order`, else the value thrown.
fn thrown_message(details: &Value) -> String {
    let exception = &details["exception"];
    exception["description"]
        .as_str()
        .and_then(|description| description.lines().next())
        .or_else(|| exception["value"].as_str())
        .or_else(|| details["text"].as_str())
        .unwrap_or("the page threw something without a message")
        .to_owned()
}

fn text_field(result: &Value, field: &str) -> Result<String, FrameStepperError> {
    result[field]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| chrome_failed(format!("Chrome's reply has no {field}")))
}

fn lost_socket(error: &tungstenite::Error) -> FrameStepperError {
    chrome_failed(format!("lost Chrome's DevTools socket: {error}"))
}

fn chrome_failed(reason: String) -> FrameStepperError {
    FrameStepperError::ChromeFailed { reason }
}
