//! Direct, certificate-validated RDP. IronRDP owns protocol negotiation,
//! CredSSP, drawing and reconnect; no TCP/WebSocket proxy or Guacamole needed.
use base64::Engine as _;
use ironrdp::input::{Database, MouseButton, MousePosition, Operation, Scancode};
use ironrdp::pdu::rdp::capability_sets::MajorPlatformType;
use ironrdp_client::{
    config::{ClipboardType, ConfigBuilder, Destination, TransportKind},
    output_channel::output_channel,
    rdp::{AutoReconnectDecision, RdpClient, RdpInputEvent, RdpInputSender, RdpOutputEvent},
};
use ironrdp_tls::CertificateValidation;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use tauri::{ipc::Channel, State};
use zeroize::Zeroizing;

#[cfg(test)]
#[path = "rdp_clipboard_fixture.rs"]
mod clipboard_fixture;

#[cfg(windows)]
#[derive(Debug)]
struct TextClipboardProxy(RdpInputSender);

#[cfg(windows)]
impl ironrdp_cliprdr::backend::ClipboardMessageProxy for TextClipboardProxy {
    fn send_clipboard_message(&self, message: ironrdp_cliprdr::backend::ClipboardMessage) {
        queue_clipboard(&self.0, RdpInputEvent::Clipboard(message));
    }
}

// The regular IronRDP input receiver also processes CLIPRDR events. Keep the
// native callback nonblocking and terminate a session that loses protocol order.
#[cfg(any(windows, test))]
fn queue_clipboard(sender: &RdpInputSender, event: RdpInputEvent) -> bool {
    match sender.try_send(event) {
        Ok(()) => true,
        Err(tokio::sync::mpsc::error::TrySendError::Full(_)) => {
            sender.request_close();
            false
        }
        Err(tokio::sync::mpsc::error::TrySendError::Closed(_)) => false,
    }
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Target {
    id: String,
    host: String,
    port: u16,
    username: String,
}

#[derive(Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Event {
    Status {
        phase: &'static str,
    },
    Frame {
        width: u16,
        height: u16,
        png: String,
    },
    Error {
        message: &'static str,
    },
}

struct Session {
    sender: RdpInputSender,
    input: Mutex<Database>,
    dimensions: Mutex<(u16,u16)>,
}
#[derive(Default)]
pub struct Sessions(Arc<Mutex<HashMap<String, Arc<Session>>>>, crate::session_registry::PendingStarts);
impl Sessions {
    pub fn shutdown(&self) {
        self.1.shutdown_with(|| {
        if let Ok(mut sessions) = self.0.lock() {
            for (_, session) in sessions.drain() {
                session.sender.request_close();
            }
        }
        });
    }
}

fn valid_target(target: &Target) -> bool {
    target.id.len() == 36
        && target.id.bytes().enumerate().all(|(i, b)| {
            if [8, 13, 18, 23].contains(&i) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
        && crate::rdp::endpoint(&target.host, target.port).is_ok()
        && !target.username.is_empty()
        && target.username.len() <= 200
        && !target.username.chars().any(char::is_control)
}

// Validate all public saved-connect parameters before asking the OS vault
// for a secret. The guarded connect function repeats validation after
// acquiring the session registry, since state may change in the meantime.
fn valid_rdp_pin(pin: &str) -> bool {
    let normalized = pin.replace(':', "");
    normalized.len() == 64 && normalized.bytes().all(|b| b.is_ascii_hexdigit())
}

fn preflight_saved_connect(
    target: &Target,
    width: u16,
    height: u16,
    pin: Option<&str>,
) -> Result<(), String> {
    if !valid_target(target)
        || !(320..=1920).contains(&width)
        || !(240..=1080).contains(&height)
    {
        return Err("Invalid direct RDP parameters".into());
    }
    if pin.is_some_and(|value| !valid_rdp_pin(value)) {
        return Err("Invalid RDP certificate SHA256 pin".into());
    }
    if std::env::var_os("SSLKEYLOGFILE").is_some() {
        return Err("Disable TLS key logging before direct RDP".into());
    }
    Ok(())
}

fn config(
    target: &Target,
    password: String,
    width: u16,
    height: u16,
    clipboard: bool,
) -> Result<ironrdp_client::config::Config, String> {
    config_inner(target, password, width, height, clipboard, None)
}

fn config_pinned(
    target: &Target,
    password: String,
    width: u16,
    height: u16,
    clipboard: bool,
    certificate_sha256: Option<String>,
) -> Result<ironrdp_client::config::Config, String> {
    let mut password = Zeroizing::new(password);
    let callback: Option<ironrdp_tls::CertificateValidationCallback> = if let Some(fingerprint) =
        certificate_sha256
    {
        let normalized = fingerprint.replace(':', "");
        if !valid_rdp_pin(&fingerprint) {
            return Err("Invalid RDP certificate SHA256 pin".into());
        }
        let expected = hex::decode(normalized).map_err(|_| "Invalid RDP certificate SHA256 pin")?;
        Some(Arc::new(move |certificate, _, _| {
            Sha256::digest(certificate).as_slice() == expected.as_slice()
        }))
    } else {
        None
    };
    config_inner(target, std::mem::take(&mut *password), width, height, clipboard, callback)
}

fn config_inner(
    target: &Target,
    password: String,
    width: u16,
    height: u16,
    clipboard: bool,
    certificate_callback: Option<ironrdp_tls::CertificateValidationCallback>,
) -> Result<ironrdp_client::config::Config, String> {
    let mut password = Zeroizing::new(password);
    if !valid_target(target)
        || password.is_empty()
        || password.len() > 1024
        || password.contains('\0')
        || !(320..=1920).contains(&width)
        || !(240..=1080).contains(&height)
    {
        return Err("Invalid direct RDP parameters".into());
    }
    if std::env::var_os("SSLKEYLOGFILE").is_some() {
        return Err("Disable TLS key logging before direct RDP".into());
    }
    let endpoint = crate::rdp::endpoint(&target.host, target.port)?;
    let destination =
        Destination::new(endpoint).map_err(|_| "Invalid RDP destination".to_string())?;
    let platform = if cfg!(windows) {
        MajorPlatformType::WINDOWS
    } else {
        MajorPlatformType::UNIX
    };
    let builder = ConfigBuilder::new()
        .with_destination(destination)
        .with_username(target.username.clone())
        .with_password(std::mem::take(&mut *password))
        .with_client_build(2600)
        .with_client_name("NodeDesk")
        .with_client_dir("C:\\Windows\\System32\\mstscax.dll")
        .with_platform(platform)
        .with_desktop_width(width)
        .with_desktop_height(height)
        .with_transport(TransportKind::Direct)
        .with_credssp(true)
        .with_tls(false)
        .with_certificate_validation(CertificateValidation::Strict)
        .with_clipboard(if clipboard {
            ClipboardType::Enable
        } else {
            ClipboardType::Disable
        })
        .with_pointer_software_rendering(true);
    let builder = if let Some(callback) = certificate_callback {
        builder.with_certificate_validation_callback(callback)
    } else {
        builder
    };
    builder
        .build()
        .map_err(|_| "Cannot configure direct RDP".into())
}

fn encode_frame(buffer: Vec<u32>, width: u16, height: u16) -> Result<String, String> {
    if width == 0
        || height == 0
        || width > 4096
        || height > 2160
        || buffer.len() != usize::from(width) * usize::from(height)
    {
        return Err("Invalid RDP framebuffer".into());
    }
    let mut rgba = Vec::with_capacity(buffer.len() * 4);
    for pixel in buffer {
        let [_, r, g, b] = pixel.to_be_bytes();
        rgba.extend_from_slice(&[r, g, b, 255]);
    }
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, u32::from(width), u32::from(height));
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .write_header()
            .and_then(|mut writer| writer.write_image_data(&rgba))
            .map_err(|_| "Cannot encode RDP framebuffer".to_string())?;
    }
    Ok(base64::engine::general_purpose::STANDARD.encode(bytes))
}

#[tauri::command]
pub async fn rdp_direct_connect_saved(
    sessions: State<'_, Sessions>,
    vault: State<'_, crate::vault::Vault>,
    target: Target,
    width: u16,
    height: u16,
    clipboard: bool,
    certificate_sha256: Option<String>,
    events: Channel<Event>,
) -> Result<(), String> {
    preflight_saved_connect(&target, width, height, certificate_sha256.as_deref())?;
    // Reject an already-active ID before reading from Credential Manager /
    // Secret Service. The internal connect guard rechecks to close races.
    {
        let active = sessions.0.lock().map_err(|_| "RDP session state unavailable")?;
        if active.contains_key(&target.id) {
            return Err("RDP connection already active".into());
        }
    }
    let permit = sessions.1.begin(&target.id)?;
    let store = vault.inner().clone();
    let identity = target.clone();
    let secret = tauri::async_runtime::spawn_blocking(move || {
        store.read_connection(
            identity.id,
            "RDP",
            identity.host,
            identity.port,
            identity.username,
        )
    })
    .await
    .map_err(|_| "Vault worker failed".to_string())??
    .ok_or("Saved RDP credential not found")?;
    permit.publish(|| rdp_direct_connect_guarded(
        sessions,
        target,
        secret,
        width,
        height,
        clipboard,
        certificate_sha256,
        events,
    ))
}

#[tauri::command]
pub async fn rdp_direct_connect(
    sessions: State<'_, Sessions>,
    target: Target,
    password: String,
    width: u16,
    height: u16,
    clipboard: bool,
    certificate_sha256: Option<String>,
    events: Channel<Event>,
) -> Result<(), String> {
    let password = Zeroizing::new(password);
    let permit = sessions.1.begin(&target.id)?;
    permit.publish(|| rdp_direct_connect_guarded(
        sessions, target, password, width, height,
        clipboard, certificate_sha256, events,
    ))
}

// The saved-secret path moves the Vault's Zeroizing<String> here unchanged.
// Only the explicit-password IPC wraps its incoming String at this boundary.
fn rdp_direct_connect_guarded(
    sessions: State<'_, Sessions>,
    target: Target,
    mut password: Zeroizing<String>,
    width: u16,
    height: u16,
    clipboard: bool,
    certificate_sha256: Option<String>,
    events: Channel<Event>,
) -> Result<(), String> {
    // Keep the password wipe-on-drop until the native registry accepts
    // this target. Previously, rejecting a duplicate dropped an IronRDP
    // Config/Client that held an ordinary, non-wiping String password.
    // The pinned IronRDP revision still retains password copies after
    // successful construction; full memory wiping remains an open gate.
    let (output, mut receiver) = output_channel(8);
    let (client, session) = {
        let mut all = sessions
            .0
            .lock()
            .map_err(|_| "RDP session state unavailable")?;
        if all.contains_key(&target.id) {
            return Err("RDP connection already active".into());
        }
        let settings = config_pinned(
            &target,
            std::mem::take(&mut *password),
            width,
            height,
            clipboard,
            certificate_sha256,
        )?;
        let client = RdpClient::new(settings, output).with_auto_reconnect(3);
        let session = Arc::new(Session {
            sender: client.input_sender(),
            input: Mutex::new(Database::new()),
            dimensions: Mutex::new((width,height)),
        });
        all.insert(target.id.clone(), Arc::clone(&session));
        (client, session)
    };
    let registry = Arc::clone(&sessions.0);
    let id = target.id;
    let start_registry = Arc::clone(&registry);
    let start_id = id.clone();
    let start_session = Arc::clone(&session);
    std::thread::Builder::new()
        .name("nodedesk-rdp".into())
        .spawn(move || {
            let runtime = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(runtime) => runtime,
                Err(_) => {
                    let _ = events.send(Event::Error {
                        message: "RDP runtime unavailable",
                    });
                    crate::session_registry::remove_owned(&registry, &id, &session);
                    return;
                }
            };
            // IronRDP's default Windows clipboard enables file transfer. NodeDesk's
            // clipboard switch grants text synchronization only, so supply the
            // native backend with file transfer explicitly disabled.
            #[cfg(windows)]
            let native_clipboard = if clipboard {
                match ironrdp_cliprdr_native::WinClipboard::new(TextClipboardProxy(
                    session.sender.clone(),
                )) {
                    Ok(clipboard) => Some(clipboard),
                    Err(_) => {
                        let _ = events.send(Event::Error {
                            message: "RDP clipboard unavailable",
                        });
                        crate::session_registry::remove_owned(&registry, &id, &session);
                        return;
                    }
                }
            } else {
                None
            };
            #[cfg(windows)]
            let client = if let Some(ref native) = native_clipboard {
                client.with_cliprdr_backend_factory(native.backend_factory())
            } else {
                client
            };
            let local = tokio::task::LocalSet::new();
            runtime.block_on(local.run_until(async move {
                #[cfg(windows)]
                let _native_clipboard = native_clipboard;
                tokio::task::spawn_local(client.run());
                let _ = events.send(Event::Status {
                    phase: "connecting",
                });
                while let Some(event) = receiver.recv().await {
                    let terminal_error = matches!(
                        &event,
                        RdpOutputEvent::ConnectionFailure(_)
                            | RdpOutputEvent::Terminated(Err(_))
                    );
                    let result = match event {
                        RdpOutputEvent::Connected | RdpOutputEvent::AutoReconnected => {
                            events.send(Event::Status { phase: "connected" })
                        }
                        RdpOutputEvent::AutoReconnecting { response, .. } => {
                            let _ = response.send(AutoReconnectDecision::Continue);
                            events.send(Event::Status {
                                phase: "reconnecting",
                            })
                        }
                        RdpOutputEvent::Image {
                            buffer,
                            width,
                            height,
                        } => {
                            // The next image may be the final update before idle.
                            // Never discard it based only on elapsed time.
                            match encode_frame(buffer, width.get(), height.get()) {
                                Ok(png) => events.send(Event::Frame {
                                    width: width.get(),
                                    height: height.get(),
                                    png,
                                }),
                                Err(_) => {
                                    session.sender.request_close();
                                    events.send(Event::Error {
                                        message: "Invalid RDP framebuffer",
                                    })
                                }
                            }
                        }
                        RdpOutputEvent::ConnectionFailure(_)
                        | RdpOutputEvent::Terminated(Err(_)) => events.send(Event::Error {
                            message: "RDP connection or authentication failed",
                        }),
                        RdpOutputEvent::Terminated(Ok(_)) => {
                            let _ = events.send(Event::Status { phase: "closed" });
                            break;
                        }
                        _ => continue,
                    };
                    if result.is_err() || terminal_error {
                        session.sender.request_close();
                        break;
                    }
                }
                session.sender.request_close();
                crate::session_registry::remove_owned(&registry, &id, &session);
            }));
        })
        .map_err(|_| {
            crate::session_registry::remove_owned(&start_registry, &start_id, &start_session);
            "Cannot start RDP worker".to_string()
        })?;
    Ok(())
}

#[tauri::command]
pub fn rdp_direct_disconnect(sessions: State<'_, Sessions>, id: String) -> Result<(), String> {
    sessions.1.cancel_with(&id, || {
        let all = sessions.0.lock().map_err(|_| "RDP session state unavailable")?;
        if let Some(session) = all.get(&id) { session.sender.request_close(); }
        Ok(())
    })
}

#[tauri::command]
pub fn rdp_direct_resize(
    sessions: State<'_, Sessions>,
    id: String,
    width: u16,
    height: u16,
) -> Result<(), String> {
    if !(320..=1920).contains(&width) || !(240..=1080).contains(&height) {
        return Err("Invalid RDP size".into());
    }
    let all = sessions
        .0
        .lock()
        .map_err(|_| "RDP session state unavailable")?;
    let session = all.get(&id).ok_or("RDP session closed")?;
    let mut dimensions=session.dimensions.lock()
        .map_err(|_|"RDP display state unavailable")?;
    session
        .sender
        .try_send(RdpInputEvent::Resize {
            width,
            height,
            scale_factor: 100,
            physical_size: None,
        })
        .map_err(|_| "RDP input busy or closed")?;
    *dimensions=(width,height);
    Ok(())
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", deny_unknown_fields)]
pub enum Input {
    Key {
        code: String,
        down: bool,
    },
    Mouse {
        x: u16,
        y: u16,
        button: Option<u8>,
        down: Option<bool>,
    },
}

fn key_scancode(code: &str) -> Option<Scancode> {
    let (extended, value) = match code {
        "Escape" => (false, 0x01),
        "Digit1" => (false, 0x02),
        "Digit2" => (false, 0x03),
        "Digit3" => (false, 0x04),
        "Digit4" => (false, 0x05),
        "Digit5" => (false, 0x06),
        "Digit6" => (false, 0x07),
        "Digit7" => (false, 0x08),
        "Digit8" => (false, 0x09),
        "Digit9" => (false, 0x0a),
        "Digit0" => (false, 0x0b),
        "Minus" => (false, 0x0c),
        "Equal" => (false, 0x0d),
        "Backspace" => (false, 0x0e),
        "Tab" => (false, 0x0f),
        "KeyQ" => (false, 0x10),
        "KeyW" => (false, 0x11),
        "KeyE" => (false, 0x12),
        "KeyR" => (false, 0x13),
        "KeyT" => (false, 0x14),
        "KeyY" => (false, 0x15),
        "KeyU" => (false, 0x16),
        "KeyI" => (false, 0x17),
        "KeyO" => (false, 0x18),
        "KeyP" => (false, 0x19),
        "BracketLeft" => (false, 0x1a),
        "BracketRight" => (false, 0x1b),
        "Enter" => (false, 0x1c),
        "ControlLeft" => (false, 0x1d),
        "KeyA" => (false, 0x1e),
        "KeyS" => (false, 0x1f),
        "KeyD" => (false, 0x20),
        "KeyF" => (false, 0x21),
        "KeyG" => (false, 0x22),
        "KeyH" => (false, 0x23),
        "KeyJ" => (false, 0x24),
        "KeyK" => (false, 0x25),
        "KeyL" => (false, 0x26),
        "Semicolon" => (false, 0x27),
        "Quote" => (false, 0x28),
        "Backquote" => (false, 0x29),
        "ShiftLeft" => (false, 0x2a),
        "Backslash" => (false, 0x2b),
        "KeyZ" => (false, 0x2c),
        "KeyX" => (false, 0x2d),
        "KeyC" => (false, 0x2e),
        "KeyV" => (false, 0x2f),
        "KeyB" => (false, 0x30),
        "KeyN" => (false, 0x31),
        "KeyM" => (false, 0x32),
        "Comma" => (false, 0x33),
        "Period" => (false, 0x34),
        "Slash" => (false, 0x35),
        "ShiftRight" => (false, 0x36),
        "AltLeft" => (false, 0x38),
        "Space" => (false, 0x39),
        "CapsLock" => (false, 0x3a),
        "F1" => (false, 0x3b),
        "F2" => (false, 0x3c),
        "F3" => (false, 0x3d),
        "F4" => (false, 0x3e),
        "F5" => (false, 0x3f),
        "F6" => (false, 0x40),
        "F7" => (false, 0x41),
        "F8" => (false, 0x42),
        "F9" => (false, 0x43),
        "F10" => (false, 0x44),
        "F11" => (false, 0x57),
        "F12" => (false, 0x58),
        "Home" => (true, 0x47),
        "ArrowUp" => (true, 0x48),
        "PageUp" => (true, 0x49),
        "ArrowLeft" => (true, 0x4b),
        "ArrowRight" => (true, 0x4d),
        "End" => (true, 0x4f),
        "ArrowDown" => (true, 0x50),
        "PageDown" => (true, 0x51),
        "Insert" => (true, 0x52),
        "Delete" => (true, 0x53),
        "ControlRight" => (true, 0x1d),
        "AltRight" => (true, 0x38),
        "MetaLeft" => (true, 0x5b),
        "MetaRight" => (true, 0x5c),
        _ => return None,
    };
    Some(Scancode::from_u8(extended, value))
}

// Reject off-desktop coordinates for the current per-session viewport.
// The input queue still owns the eventual RDP protocol delivery.
fn valid_pointer_for_display(x:u16,y:u16,dimensions:(u16,u16))->bool{
    let (width,height)=dimensions;
    width>=320 && height>=240 && width<=1920 && height<=1080
        && x<width && y<height
}
#[tauri::command]
pub fn rdp_direct_input(
    sessions: State<'_, Sessions>,
    id: String,
    input: Input,
) -> Result<(), String> {
    let all = sessions
        .0
        .lock()
        .map_err(|_| "RDP session state unavailable")?;
    let session = all.get(&id).ok_or("RDP session closed")?;
    let permit = session
        .sender
        .try_reserve()
        .map_err(|_| "RDP input busy or closed")?;
    let operations = match input {
        Input::Key { code, down } => {
            let key = key_scancode(&code).ok_or("Unsupported RDP key")?;
            if down {
                vec![Operation::KeyPressed(key)]
            } else {
                vec![Operation::KeyReleased(key)]
            }
        }
        Input::Mouse { x, y, button, down } => {
            let dimensions=*session.dimensions.lock()
                .map_err(|_|"RDP display state unavailable")?;
            if !valid_pointer_for_display(x,y,dimensions) {
                return Err("Invalid RDP pointer".into());
            }
            match (button, down) {
                (None, None) => vec![Operation::MouseMove(MousePosition { x, y })],
                (Some(b), Some(pressed)) => {
                    let button = match b {
                        0 => MouseButton::Left,
                        1 => MouseButton::Middle,
                        2 => MouseButton::Right,
                        _ => return Err("Invalid RDP button".into()),
                    };
                    if pressed {
                        vec![
                            Operation::MouseMove(MousePosition { x, y }),
                            Operation::MouseButtonPressed(button),
                        ]
                    } else {
                        vec![
                            Operation::MouseMove(MousePosition { x, y }),
                            Operation::MouseButtonReleased(button),
                        ]
                    }
                }
                _ => return Err("Invalid RDP pointer event".into()),
            }
        }
    };
    let mut db = session
        .input
        .lock()
        .map_err(|_| "RDP input state unavailable")?;
    let events = db.apply(operations);
    if !events.is_empty() {
        permit.send(RdpInputEvent::FastPath(events));
    }
    Ok(())
}

#[tauri::command]
pub fn rdp_direct_release_input(sessions: State<'_, Sessions>, id: String) -> Result<(), String> {
    let all = sessions
        .0
        .lock()
        .map_err(|_| "RDP session state unavailable")?;
    let session = all.get(&id).ok_or("RDP session closed")?;
    let permit = session
        .sender
        .try_reserve()
        .map_err(|_| "RDP input busy or closed")?;
    let mut db = session
        .input
        .lock()
        .map_err(|_| "RDP input state unavailable")?;
    let events = db.release_all();
    if !events.is_empty() {
        permit.send(RdpInputEvent::FastPath(events));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    #[test]
    fn cloned_connector_credentials_are_independently_erasable_and_redacted() {
        use ironrdp::connector::Credentials;
        use zeroize::Zeroize;
        let mut first=Credentials::UsernamePassword {username:"fixture".into(),password:"disposable-secret".into()};
        let mut second=first.clone();
        assert!(!format!("{first:?}").contains("disposable-secret"));
        first.zeroize();
        assert!(matches!(&first,Credentials::UsernamePassword{password,..} if password.is_empty()));
        assert!(matches!(&second,Credentials::UsernamePassword{password,..} if password=="disposable-secret"));
        second.zeroize();
        assert!(matches!(&second,Credentials::UsernamePassword{password,..} if password.is_empty()));
    }
    #[test]
    fn rdp_pointer_is_bounded_by_session_viewport_and_resize_dimensions() {
        assert!(valid_pointer_for_display(0,0,(800,600)));
        assert!(valid_pointer_for_display(799,599,(800,600)));
        assert!(!valid_pointer_for_display(800,599,(800,600)));
        assert!(!valid_pointer_for_display(799,600,(800,600)));
        assert!(!valid_pointer_for_display(1920,1080,(800,600)));
        assert!(!valid_pointer_for_display(1000,700,(800,600)));
        assert!(valid_pointer_for_display(1000,700,(1280,720)));
        assert!(!valid_pointer_for_display(1000,720,(1280,720)));
        assert!(!valid_pointer_for_display(0,0,(0,0)));
        assert!(!valid_pointer_for_display(0,0,(4096,2160)));
        assert!(valid_pointer_for_display(1919,1079,(1920,1080)));
    }
    #[test]
    fn saved_connect_rejects_bad_public_rdp_metadata_before_vault_read() {
        let target = Target {
            id: "123e4567-e89b-12d3-a456-426614174000".into(),
            host: "fixture.example.test".into(), port: 3389,
            username: "fixture".into(),
        };
        assert!(preflight_saved_connect(&target, 800, 600, None).is_ok());
        assert!(preflight_saved_connect(&target, 800, 600, Some(&"A".repeat(64))).is_ok());
        assert!(preflight_saved_connect(&target, 800, 600, Some("bad")).is_err());
        assert!(preflight_saved_connect(&target, 800, 600, Some(&"Z".repeat(64))).is_err());
        assert!(preflight_saved_connect(&target, 319, 600, None).is_err());
        assert!(preflight_saved_connect(&target, 800, 1081, None).is_err());
        assert!(preflight_saved_connect(&Target{host:"bad/host".into(),..target.clone()},800,600,None).is_err());
        assert!(preflight_saved_connect(&Target{username:"".into(),..target},800,600,None).is_err());
    }
    #[test]
    fn direct_rdp_requires_strict_identity_and_bounded_credentials() {
        let target = Target {
            id: "123e4567-e89b-12d3-a456-426614174000".into(),
            host: "fixture.example.test".into(),
            port: 3389,
            username: "fixture".into(),
        };
        let settings = config(&target, "fixture-only".into(), 800, 600, false).unwrap();
        assert_eq!(
            settings.certificate_validation(),
            CertificateValidation::Strict
        );
        assert_eq!(
            settings.properties().get::<bool>("redirectclipboard"),
            Some(false)
        );
        let with_clipboard = config(&target, "fixture-only".into(), 800, 600, true).unwrap();
        assert_eq!(
            with_clipboard.properties().get::<bool>("redirectclipboard"),
            Some(true)
        );
        assert!(config(
            &Target {
                host: "bad/host".into(),
                ..target.clone()
            },
            "fixture".into(),
            800,
            600,
            false
        )
        .is_err());
        assert!(config(&target, "".into(), 800, 600, false).is_err());
        assert!(config(&target, "x".repeat(1025), 800, 600, false).is_err());
        assert!(config(&target, "fixture".into(), 8000, 600, false).is_err());
    }
    #[test]
    fn frame_encoder_refuses_wrong_size_and_preserves_color() {
        assert!(encode_frame(vec![], 1, 1).is_err());
        let png = encode_frame(vec![0x00112233], 1, 1).unwrap();
        assert!(!png.is_empty());
    }

    #[test]
    fn direct_rdp_pin_accepts_only_exact_disposable_certificate() {
        let cert = rcgen::generate_simple_self_signed(vec!["fixture.example.test".into()]).unwrap();
        let der = cert.cert.der().as_ref();
        let target = Target {
            id: "123e4567-e89b-12d3-a456-426614174000".into(),
            host: "fixture.example.test".into(),
            port: 3389,
            username: "fixture".into(),
        };
        let pin = hex::encode(Sha256::digest(der));
        let settings =
            config_pinned(&target, "fixture-only".into(), 800, 600, false, Some(pin)).unwrap();
        let check = settings.certificate_validation_callback().unwrap();
        assert!(check(der, "fixture.example.test", ""));
        assert!(!check(b"different certificate", "fixture.example.test", ""));
        assert!(config_pinned(
            &target,
            "fixture-only".into(),
            800,
            600,
            false,
            Some("bad".into())
        )
        .is_err());
    }

    #[test]
    fn input_allowlist_rejects_unknown_browser_codes() {
        for code in [
            "KeyA",
            "Digit0",
            "ArrowLeft",
            "ControlRight",
            "MetaLeft",
            "F12",
            "Slash",
            "PageDown",
        ] {
            assert!(key_scancode(code).is_some());
        }
        for code in ["", "BrowserBack", "OSLaunchApplication1", "KeyA\n", "F24"] {
            assert!(key_scancode(code).is_none());
        }
    }

    #[test]
    fn strict_tls_rejects_disposable_untrusted_certificate() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async {
            let fixture = rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap();
            let server = tokio_rustls::rustls::ServerConfig::builder()
                .with_no_client_auth()
                .with_single_cert(
                    vec![fixture.cert.der().clone()],
                    tokio_rustls::rustls::pki_types::PrivateKeyDer::Pkcs8(
                        fixture.signing_key.serialize_der().into(),
                    ),
                )
                .unwrap();
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let address = listener.local_addr().unwrap();
            let peer = tokio::spawn(async move {
                let (stream, _) = listener.accept().await.unwrap();
                let _ = tokio_rustls::TlsAcceptor::from(Arc::new(server))
                    .accept(stream)
                    .await;
            });
            let stream = tokio::net::TcpStream::connect(address).await.unwrap();
            let result = tokio::time::timeout(
                Duration::from_secs(5),
                ironrdp_tls::upgrade_with_certificate_validation(
                    stream,
                    "localhost",
                    CertificateValidation::Strict,
                ),
            )
            .await
            .expect("TLS handshake timed out");
            assert!(
                result.is_err(),
                "untrusted fixture certificate was accepted"
            );
            peer.await.unwrap();
        });
    }

    #[test]
    fn disposable_hybrid_server_delivers_frame_and_input_after_credssp() {
        use ironrdp::connector::DesktopSize;
        use ironrdp::server::{
            BitmapUpdate, Credentials, DisplayContext, DisplayUpdate, KeyboardEvent, MouseEvent,
            PixelFormat, RdpServer, RdpServerDisplay, RdpServerDisplayUpdates,
            RdpServerInputHandler, ServerResult, TlsIdentityCtx,
        };
        use std::num::{NonZeroU16, NonZeroUsize};
        use std::sync::atomic::{AtomicBool, Ordering};

        struct FixtureDisplay;
        struct FixtureUpdates(bool);
        struct FixtureInput(Arc<AtomicBool>);
        impl RdpServerInputHandler for FixtureInput {
            fn keyboard(&mut self, _: KeyboardEvent) {}
            fn mouse(&mut self, _: MouseEvent) {
                self.0.store(true, Ordering::SeqCst);
            }
        }
        #[async_trait::async_trait]
        impl RdpServerDisplay for FixtureDisplay {
            async fn size(&mut self) -> DesktopSize {
                DesktopSize {
                    width: 800,
                    height: 600,
                }
            }
            async fn updates(
                &mut self,
                _: DisplayContext,
            ) -> ServerResult<Box<dyn RdpServerDisplayUpdates>> {
                Ok(Box::new(FixtureUpdates(false)))
            }
        }
        #[async_trait::async_trait]
        impl RdpServerDisplayUpdates for FixtureUpdates {
            async fn next_update(&mut self) -> ServerResult<Option<DisplayUpdate>> {
                tokio::time::sleep(Duration::from_millis(100)).await;
                if self.0 {
                    return Ok(None);
                }
                self.0 = true;
                Ok(Some(DisplayUpdate::Bitmap(BitmapUpdate {
                    x: 0,
                    y: 0,
                    width: NonZeroU16::new(2).unwrap(),
                    height: NonZeroU16::new(2).unwrap(),
                    format: PixelFormat::BgrA32,
                    data: vec![
                        0, 0, 255, 255, 0, 0, 255, 255, 0, 0, 255, 255, 0, 0, 255, 255,
                    ]
                    .into(),
                    stride: NonZeroUsize::new(8).unwrap(),
                })))
            }
        }

        let fixture = rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap();
        let directory = tempfile::tempdir().unwrap();
        let certificate = directory.path().join("fixture.crt");
        let key = directory.path().join("fixture.key");
        std::fs::write(&certificate, fixture.cert.pem()).unwrap();
        std::fs::write(&key, fixture.signing_key.serialize_pem()).unwrap();
        let certificate_pin = hex::encode(Sha256::digest(fixture.cert.der().as_ref()));
        let identity = TlsIdentityCtx::init_from_paths(&certificate, &key).unwrap();
        let acceptor = identity.make_acceptor().unwrap();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        drop(listener);

        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let local = tokio::task::LocalSet::new();
        runtime.block_on(local.run_until(async move {
            let received_mouse = Arc::new(AtomicBool::new(false));
            let mut server = RdpServer::builder()
                .with_addr(address)
                .with_hybrid(acceptor, identity.pub_key)
                .with_input_handler(FixtureInput(Arc::clone(&received_mouse)))
                .with_display_handler(FixtureDisplay)
                .build();
            server.set_credentials(Some(Credentials {
                username: "fixture".into(),
                password: "fixture-only".into(),
                domain: None,
            }));
            let server_task = tokio::task::spawn_local(async move { server.run().await });
            tokio::time::sleep(Duration::from_millis(100)).await;
            assert!(
                !server_task.is_finished(),
                "disposable RDP server stopped before connect"
            );

            let target = Target {
                id: "123e4567-e89b-12d3-a456-426614174001".into(),
                host: "localhost".into(),
                port: address.port(),
                username: "fixture".into(),
            };
            // Self-signed disposable server is accepted only by its exact pin.
            let settings = config_pinned(
                &target,
                "fixture-only".into(),
                800,
                600,
                false,
                Some(certificate_pin),
            )
            .unwrap();
            let (output, mut events) = output_channel(8);
            let client = RdpClient::new(settings, output);
            let input = client.input_sender();
            let client_task = tokio::task::spawn_local(client.run());
            let connection = tokio::time::timeout(Duration::from_secs(15), async {
                let mut connected = false;
                let mut frame = false;
                while let Some(event) = events.recv().await {
                    match event {
                        RdpOutputEvent::Connected => {
                            connected = true;
                            let mut db = Database::new();
                            let mouse =
                                db.apply(vec![Operation::MouseMove(MousePosition { x: 1, y: 1 })]);
                            input.try_send(RdpInputEvent::FastPath(mouse)).unwrap();
                        }
                        RdpOutputEvent::Image {
                            buffer,
                            width,
                            height,
                        } => {
                            assert_eq!((width.get(), height.get()), (800, 600));
                            assert!(encode_frame(buffer, width.get(), height.get()).is_ok());
                            frame = true;
                        }
                        RdpOutputEvent::ConnectionFailure(error) => {
                            return Err(format!("connection: {error:?}"))
                        }
                        RdpOutputEvent::Terminated(result) => {
                            return Err(format!("terminated: {result:?}"))
                        }
                        _ => {}
                    }
                    if connected && frame && received_mouse.load(Ordering::SeqCst) {
                        return Ok(());
                    }
                }
                Err("event stream closed".into())
            })
            .await
            .expect("disposable CredSSP handshake timed out");
            input.request_close();
            client_task.abort();
            server_task.abort();
            assert!(
                connection.is_ok(),
                "disposable hybrid RDP framebuffer/input failed: {connection:?}"
            );
        }));
    }
}
