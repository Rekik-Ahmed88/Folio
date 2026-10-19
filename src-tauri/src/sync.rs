//! P2P, end-to-end encrypted sync over the local network.
//!
//! Pairing is one short code. The hosting device shows an 8-character code
//! (`XXXX-XXXX`); the other device types it in. The code carries no address —
//! the guest finds the host by broadcasting a discovery request on the LAN —
//! it carries only entropy, which both sides turn into the session key:
//!
//! * PSK = Argon2id(normalized code) — a memory-hard KDF, so the short code
//!   still resists offline brute-forcing of a captured handshake.
//! * Both sides run a Noise `NNpsk0` handshake keyed by that PSK, so only a
//!   device entered the same code can connect or read anything on the wire.
//!
//! After the handshake the two devices exchange snapshots over the encrypted
//! channel (if both waited to receive first they would deadlock, so the
//! connector sends first and the host answers). Merging the two snapshots
//! happens in the frontend, which owns the data model; this module is only
//! transport.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use argon2::Argon2;
use snow::{Builder, TransportState};

const HANDSHAKE: &str = "Noise_NNpsk0_25519_ChaChaPoly_BLAKE2s";
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(3);
const IO_TIMEOUT: Duration = Duration::from_secs(10);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(3);
const ACCEPT_POLL: Duration = Duration::from_millis(100);
const CHUNK: usize = 16 * 1024;
const MAX_PAYLOAD: u64 = 64 * 1024 * 1024; // 64 MiB

// Pairing code: Crockford-style base32 (no I, L, O, U) so displayed codes
// can't be misread; input is normalized (`I`/`L` → `1`, `O` → `0`).
const CODE_ALPHABET: &[u8] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ"; // 32 symbols
const CODE_LEN: usize = 8;
const PSK_SALT: &[u8] = b"folio-sync-pairing-v1";

// LAN discovery: the guest broadcasts a request; hosting devices reply
// unicast with their (non-secret) sync port.
const DISCOVERY_PORT: u16 = 47_017;
const DISCOVERY_REQUEST: &[u8] = b"folio-sync-discover-v1";
const DISCOVERY_REPLY_PREFIX: &str = "folio-sync-host-v1:";
const DISCOVERY_WINDOW: Duration = Duration::from_millis(1500);
const DISCOVERY_GRACE: Duration = Duration::from_millis(300);

/// The one pairing session waiting for a peer (single use).
struct HostSession {
    listener: TcpListener,
    psk: [u8; 32],
    stop_discovery: Arc<AtomicBool>,
}

static HOST: Mutex<Option<HostSession>> = Mutex::new(None);
static CANCELLED: AtomicBool = AtomicBool::new(false);

// ── Pairing code ────────────────────────────────────────────────────────────

fn generate_code() -> String {
    let mut bytes = [0u8; CODE_LEN];
    getrandom::fill(&mut bytes).expect("random source unavailable");
    // CODE_ALPHABET.len() is 32, which divides 256 evenly, so this is unbiased.
    bytes
        .iter()
        .map(|&b| CODE_ALPHABET[b as usize % CODE_ALPHABET.len()] as char)
        .collect()
}

/// Canonical form of a pairing code: uppercase, `I`/`L` → `1`, `O` → `0`,
/// everything non-alphanumeric stripped — so `K7M2-QP4X`, `k7m2qp4x` and a
/// wrapped paste all normalize the same. `None` unless the result is exactly
/// [`CODE_LEN`] valid characters.
fn normalize_code(input: &str) -> Option<String> {
    let normalized: String = input
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .map(|c| match c {
            'I' | 'L' => '1',
            'O' => '0',
            c => c,
        })
        .collect();
    if normalized.len() == CODE_LEN && normalized.bytes().all(|b| CODE_ALPHABET.contains(&b)) {
        Some(normalized)
    } else {
        None
    }
}

/// Derives the 32-byte Noise PSK from the normalized code. Argon2id makes
/// each guess memory-hard, which is what keeps an 8-character code safe
/// against offline brute force of a captured handshake.
fn derive_psk(code: &str) -> Result<[u8; 32], String> {
    let mut psk = [0u8; 32];
    Argon2::default()
        .hash_password_into(code.as_bytes(), PSK_SALT, &mut psk)
        .map_err(|e| format!("Key derivation failed: {e}"))?;
    Ok(psk)
}

// ── Hosting ─────────────────────────────────────────────────────────────────

/// Opens a hosting session: binds the sync listener, starts LAN discovery,
/// and returns the pairing code to show the peer.
pub fn host_open() -> Result<String, String> {
    // A previous session (if any) is stale — tear it down first so its
    // discovery socket doesn't collide with ours.
    if let Some(old) = HOST.lock().expect("host lock").take() {
        old.stop_discovery.store(true, Ordering::SeqCst);
    }

    let listener = TcpListener::bind(("0.0.0.0", 0)).map_err(net_err)?;
    listener.set_nonblocking(true).map_err(net_err)?;
    let sync_port = listener.local_addr().map_err(net_err)?.port();

    let code = generate_code();
    let psk = derive_psk(&code)?;
    let stop_discovery = Arc::new(AtomicBool::new(false));
    start_discovery(&stop_discovery, sync_port)?;

    CANCELLED.store(false, Ordering::SeqCst);
    *HOST.lock().expect("host lock") = Some(HostSession {
        listener,
        psk,
        stop_discovery,
    });
    Ok(code)
}

/// Waits for one peer to pair, exchanges snapshots, and returns the peer's
/// snapshot JSON. Connections that fail the handshake (a stray probe or a
/// wrong code) do not consume the session — it keeps waiting until the
/// timeout, cancellation, or a successful pairing.
pub fn host_wait(payload: String, timeout_ms: u64) -> Result<String, String> {
    let session = HOST
        .lock()
        .expect("host lock")
        .take()
        .ok_or("Not hosting")?;
    let result = wait_for_peer(&session, &payload, timeout_ms);
    session.stop_discovery.store(true, Ordering::SeqCst);
    result
}

fn wait_for_peer(
    session: &HostSession,
    payload: &str,
    timeout_ms: u64,
) -> Result<String, String> {
    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    loop {
        if CANCELLED.load(Ordering::SeqCst) {
            return Err("cancelled".into());
        }
        if Instant::now() >= deadline {
            return Err("Timed out waiting for a device".into());
        }
        let Some(stream) = accept_one(&session.listener) else {
            continue;
        };
        if let Ok(remote) = respond(stream, &session.psk, payload) {
            return Ok(remote);
        }
    }
}

/// Polls the listener once; sleeps briefly when nothing is ready so the
/// cancel/deadline flags stay responsive without busy-waiting.
fn accept_one(listener: &TcpListener) -> Option<TcpStream> {
    match listener.accept() {
        Ok((stream, _)) => Some(stream),
        Err(_) => {
            std::thread::sleep(ACCEPT_POLL);
            None
        }
    }
}

/// Aborts a hosting session: drops a listener that was never waited on and
/// wakes a `host_wait` that is already running.
pub fn host_cancel() {
    CANCELLED.store(true, Ordering::SeqCst);
    if let Some(session) = HOST.lock().expect("host lock").take() {
        session.stop_discovery.store(true, Ordering::SeqCst);
    }
}

// ── Joining ─────────────────────────────────────────────────────────────────

/// Pairs with a hosting device found on the LAN and returns its snapshot
/// JSON. Each discovered candidate is tried until one completes the
/// handshake with the code-derived key.
pub fn connect(code: &str, payload: String) -> Result<String, String> {
    let code = normalize_code(code).ok_or("Invalid pairing code")?;
    let psk = derive_psk(&code)?;

    let candidates = discover()?;
    let mut last_err = "Couldn't pair with that code".to_string();
    for addr in candidates {
        let stream = match TcpStream::connect_timeout(&addr, CONNECT_TIMEOUT) {
            Ok(stream) => stream,
            Err(e) => {
                last_err = net_err(e);
                continue;
            }
        };
        match initiate(stream, &psk, &payload) {
            Ok(remote) => return Ok(remote),
            Err(e) => last_err = e,
        }
    }
    Err(format!("{last_err} — check the code and try again"))
}

/// Broadcasts a discovery request and collects the hosts that reply with a
/// sync port (usually one — multiple hosting Folios are tried in order).
fn discover() -> Result<Vec<SocketAddr>, String> {
    let socket = UdpSocket::bind(("0.0.0.0", 0)).map_err(net_err)?;
    socket.set_broadcast(true).map_err(net_err)?;
    socket
        .send_to(DISCOVERY_REQUEST, ("255.255.255.255", DISCOVERY_PORT))
        .map_err(net_err)?;
    // Also probe the loopback, so two instances on one machine find each
    // other even if the broadcast doesn't loop back.
    socket
        .send_to(DISCOVERY_REQUEST, ("127.0.0.1", DISCOVERY_PORT))
        .map_err(net_err)?;

    let deadline = Instant::now() + DISCOVERY_WINDOW;
    let mut found: Vec<SocketAddr> = Vec::new();
    loop {
        let now = Instant::now();
        if now >= deadline {
            break;
        }
        let remaining = if found.is_empty() {
            deadline - now
        } else {
            (deadline - now).min(DISCOVERY_GRACE)
        };
        socket.set_read_timeout(Some(remaining)).map_err(net_err)?;
        let mut buf = [0u8; 128];
        match socket.recv_from(&mut buf) {
            Ok((n, src)) => {
                if let Some(port) = parse_discovery_reply(&buf[..n]) {
                    let addr = SocketAddr::new(src.ip(), port);
                    if !found.contains(&addr) {
                        found.push(addr);
                    }
                }
            }
            // Loopback probe with no local host → ICMP unreachable; keep waiting.
            Err(e) if e.kind() == std::io::ErrorKind::ConnectionRefused => continue,
            Err(_) => break, // read timeout (window or grace elapsed)
        }
    }
    if found.is_empty() {
        return Err(
            "No device found — make sure the other device is showing a pairing code".into(),
        );
    }
    Ok(found)
}

fn parse_discovery_reply(bytes: &[u8]) -> Option<u16> {
    let text = std::str::from_utf8(bytes).ok()?;
    text.strip_prefix(DISCOVERY_REPLY_PREFIX)?.parse().ok()
}

// ── Discovery responder ─────────────────────────────────────────────────────

fn start_discovery(stop: &Arc<AtomicBool>, sync_port: u16) -> Result<(), String> {
    let socket = bind_discovery()?;
    socket
        .set_read_timeout(Some(Duration::from_millis(200)))
        .map_err(net_err)?;
    let stop = Arc::clone(stop);
    std::thread::spawn(move || {
        let mut buf = [0u8; 64];
        while !stop.load(Ordering::SeqCst) {
            match socket.recv_from(&mut buf) {
                Ok((n, src)) if &buf[..n] == DISCOVERY_REQUEST => {
                    let reply = format!("{DISCOVERY_REPLY_PREFIX}{sync_port}");
                    let _ = socket.send_to(reply.as_bytes(), src);
                }
                _ => {} // read timeout (poll for stop) or unrelated datagram
            }
        }
    });
    Ok(())
}

/// Binds the fixed discovery port, briefly retrying so a just-cancelled
/// session's responder (which polls its stop flag every 200ms) can release it.
fn bind_discovery() -> Result<UdpSocket, String> {
    let mut attempts = 0;
    loop {
        match UdpSocket::bind(("0.0.0.0", DISCOVERY_PORT)) {
            Ok(socket) => return Ok(socket),
            Err(_) if attempts < 12 => {
                attempts += 1;
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(e) => {
                return Err(format!(
                    "Could not start pairing (is another sync session active on this device?): {e}"
                ))
            }
        }
    }
}

// ── Handshake (Noise NNpsk0) ────────────────────────────────────────────────

fn initiate(
    mut stream: TcpStream,
    psk: &[u8; 32],
    payload: &str,
) -> Result<String, String> {
    tune(&mut stream, HANDSHAKE_TIMEOUT)?;
    let params = HANDSHAKE.parse().map_err(handshake_err)?;
    let mut hs = Builder::new(params)
        .psk(0, psk)
        .map_err(handshake_err)?
        .build_initiator()
        .map_err(handshake_err)?;
    let mut buf = [0u8; 65535];
    let len = hs.write_message(&[], &mut buf).map_err(handshake_err)?;
    write_frame(&mut stream, &buf[..len])?;
    let reply = read_frame(&mut stream)?;
    hs.read_message(&reply, &mut buf).map_err(handshake_err)?;
    let mut transport = hs.into_transport_mode().map_err(handshake_err)?;
    stream.set_read_timeout(Some(IO_TIMEOUT)).map_err(net_err)?;

    // Connector sends first, then receives.
    send_payload(&mut stream, &mut transport, payload.as_bytes())?;
    recv_payload(&mut stream, &mut transport)
}

fn respond(
    mut stream: TcpStream,
    psk: &[u8; 32],
    payload: &str,
) -> Result<String, String> {
    tune(&mut stream, HANDSHAKE_TIMEOUT)?;
    let params = HANDSHAKE.parse().map_err(handshake_err)?;
    let mut hs = Builder::new(params)
        .psk(0, psk)
        .map_err(handshake_err)?
        .build_responder()
        .map_err(handshake_err)?;
    let mut buf = [0u8; 65535];
    let msg = read_frame(&mut stream)?;
    hs.read_message(&msg, &mut buf).map_err(handshake_err)?;
    let len = hs.write_message(&[], &mut buf).map_err(handshake_err)?;
    write_frame(&mut stream, &buf[..len])?;
    let mut transport = hs.into_transport_mode().map_err(handshake_err)?;
    stream.set_read_timeout(Some(IO_TIMEOUT)).map_err(net_err)?;

    // Host receives first, then answers.
    let remote = recv_payload(&mut stream, &mut transport)?;
    send_payload(&mut stream, &mut transport, payload.as_bytes())?;
    Ok(remote)
}

fn handshake_err<E: std::fmt::Display>(e: E) -> String {
    format!("Secure handshake failed: {e}")
}

fn tune(stream: &mut TcpStream, read_timeout: Duration) -> Result<(), String> {
    stream.set_read_timeout(Some(read_timeout)).map_err(net_err)?;
    stream.set_write_timeout(Some(IO_TIMEOUT)).map_err(net_err)?;
    stream.set_nodelay(true).ok();
    Ok(())
}

// ── Framing: [u16 length][bytes] on the wire ────────────────────────────────

fn write_frame(stream: &mut TcpStream, data: &[u8]) -> Result<(), String> {
    let len = u16::try_from(data.len()).map_err(|_| "Frame too large".to_string())?;
    stream.write_all(&len.to_le_bytes()).map_err(net_err)?;
    stream.write_all(data).map_err(net_err)
}

fn read_frame(stream: &mut TcpStream) -> Result<Vec<u8>, String> {
    let mut len = [0u8; 2];
    stream.read_exact(&mut len).map_err(net_err)?;
    let mut data = vec![0u8; u16::from_le_bytes(len) as usize];
    stream.read_exact(&mut data).map_err(net_err)?;
    Ok(data)
}

// ── Payload exchange over the encrypted transport ───────────────────────────
// One payload = an 8-byte total-length message followed by chunk messages.

fn send_payload(
    stream: &mut TcpStream,
    transport: &mut TransportState,
    data: &[u8],
) -> Result<(), String> {
    let mut header = [0u8; 8];
    header.copy_from_slice(&(data.len() as u64).to_le_bytes());
    seal_and_send(stream, transport, &header)?;
    for chunk in data.chunks(CHUNK) {
        seal_and_send(stream, transport, chunk)?;
    }
    Ok(())
}

fn recv_payload(
    stream: &mut TcpStream,
    transport: &mut TransportState,
) -> Result<String, String> {
    let header = open_frame(stream, transport)?;
    let header: [u8; 8] = header.try_into().map_err(|_| "Bad sync payload".to_string())?;
    let total = u64::from_le_bytes(header);
    if total > MAX_PAYLOAD {
        return Err("Sync payload too large".into());
    }
    let mut buf = Vec::with_capacity(total as usize);
    while (buf.len() as u64) < total {
        let part = open_frame(stream, transport)?;
        if part.is_empty() {
            return Err("Truncated sync payload".into());
        }
        buf.extend_from_slice(&part);
    }
    String::from_utf8(buf).map_err(|_| "Invalid sync payload".into())
}

fn seal_and_send(
    stream: &mut TcpStream,
    transport: &mut TransportState,
    plain: &[u8],
) -> Result<(), String> {
    let mut out = vec![0u8; plain.len() + 64];
    let n = transport
        .write_message(plain, &mut out)
        .map_err(|_| "Encryption failed".to_string())?;
    write_frame(stream, &out[..n])
}

fn open_frame(stream: &mut TcpStream, transport: &mut TransportState) -> Result<Vec<u8>, String> {
    let cipher = read_frame(stream)?;
    let mut out = vec![0u8; cipher.len()];
    let n = transport
        .read_message(&cipher, &mut out)
        .map_err(|_| "Decryption failed".to_string())?;
    out.truncate(n);
    Ok(out)
}

fn net_err<E: std::fmt::Display>(e: E) -> String {
    format!("Network error: {e}")
}

// ── Tauri commands ──────────────────────────────────────────────────────────

#[tauri::command]
pub fn sync_host_open() -> Result<String, String> {
    host_open()
}

#[tauri::command]
pub async fn sync_host_wait(payload: String, timeout: u64) -> Result<String, String> {
    match tauri::async_runtime::spawn_blocking(move || host_wait(payload, timeout)).await {
        Ok(result) => result,
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
pub fn sync_host_cancel() {
    host_cancel();
}

#[tauri::command]
pub async fn sync_connect(code: String, payload: String) -> Result<String, String> {
    match tauri::async_runtime::spawn_blocking(move || connect(&code, payload)).await {
        Ok(result) => result,
        Err(e) => Err(e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flip_code(code: &str) -> String {
        let mut chars: Vec<char> = code.chars().collect();
        chars[0] = if chars[0] == 'A' { 'B' } else { 'A' };
        chars.into_iter().collect()
    }

    #[test]
    fn host_code_is_eight_valid_characters() {
        let code = host_open().expect("host open");
        assert_eq!(code.len(), CODE_LEN);
        assert!(code.bytes().all(|b| CODE_ALPHABET.contains(&b)));
        host_cancel();
    }

    #[test]
    fn round_trip_over_discovery() {
        let code = host_open().expect("host open");

        let guest = {
            let code = code.clone();
            std::thread::spawn(move || connect(&code, r#"{"from":"guest","tx":3}"#.into()))
        };
        let from_guest =
            host_wait(r#"{"from":"host","tx":7}"#.into(), 20_000).expect("host_wait");
        let from_host = guest.join().expect("guest thread").expect("connect");

        assert_eq!(from_guest, r#"{"from":"guest","tx":3}"#);
        assert_eq!(from_host, r#"{"from":"host","tx":7}"#);
    }

    #[test]
    fn wrong_code_does_not_consume_the_session() {
        let code = host_open().expect("host open");
        let wrong = flip_code(&code);

        let waiter = std::thread::spawn(move || host_wait("host payload".into(), 30_000));

        // A wrong-but-well-formed code is rejected…
        let failed = connect(&wrong, "bad guest".into());
        assert!(failed.is_err(), "wrong code must not pair");

        // …and the hosting session still pairs the right code afterwards.
        let ok = connect(&code, "good guest".into());
        assert!(ok.is_ok(), "right code must still pair: {ok:?}");
        // The guest receives what the host sent, and vice versa.
        assert_eq!(ok.expect("host payload"), "host payload");

        let received = waiter.join().expect("waiter thread").expect("host_wait");
        assert_eq!(received, "good guest");
    }

    #[test]
    fn rejects_malformed_codes() {
        assert!(normalize_code("").is_none());
        assert!(normalize_code("SHORT").is_none()); // too short
        assert!(normalize_code("ABCD-EFG").is_none()); // 7 chars
        assert!(normalize_code("ABCD-EFGH-U").is_none()); // 9 chars
        assert!(normalize_code("ABCD-EFGU").is_none()); // U not in the alphabet
        // Forgiving input: case, dashes, and confused letters all normalize.
        assert_eq!(normalize_code("k7m2-qp4x").as_deref(), Some("K7M2QP4X"));
        assert_eq!(normalize_code(" K7M2QP4X ").as_deref(), Some("K7M2QP4X"));
        assert_eq!(normalize_code("K7M2-QP4I").as_deref(), Some("K7M2QP41"));
        assert_eq!(normalize_code("K7M2-QP4O").as_deref(), Some("K7M2QP40"));
    }

    #[test]
    fn psk_derivation_is_deterministic_and_sized() {
        let a = derive_psk("K7M2QP4X").expect("derive");
        let b = derive_psk("K7M2QP4X").expect("derive");
        let c = derive_psk("K7M2QP4Y").expect("derive");
        assert_eq!(a, b);
        assert_ne!(a, c);
    }
}
