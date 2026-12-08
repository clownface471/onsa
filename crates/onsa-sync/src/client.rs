//! The phone's side of the connection.

use std::io::{Read, Write};
use std::path::Path;
use std::time::Duration;

use crate::sign;
use crate::{Error, Result};

/// Talks to one laptop, signing every request with the pairing key.
pub struct Client {
    http: reqwest::blocking::Client,
    base: String,
    device: String,
    key: Vec<u8>,
}

/// How long a small request may take.
const SHORT: Duration = Duration::from_secs(60);
/// How long one file may take. shortcut: a whole-request limit, not a
/// stall detector; a video-sized file on slow Wi-Fi may need it raised.
const LONG: Duration = Duration::from_secs(30 * 60);

fn http() -> Result<reqwest::blocking::Client> {
    Ok(reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .build()?)
}

/// `http://host:port` from what the listener typed or what was found:
/// `192.168.1.5`, `192.168.1.5:52741` or a full address.
pub fn base_address(address: &str) -> String {
    let address = address.trim().trim_end_matches('/');
    let address = address
        .strip_prefix("http://")
        .unwrap_or(address)
        .to_string();
    let has_port = address
        .rsplit_once(':')
        .is_some_and(|(_, port)| port.parse::<u16>().is_ok());
    if has_port {
        format!("http://{address}")
    } else {
        format!("http://{address}:{}", crate::PORT)
    }
}

/// Sends an unsigned request, for pairing (the only one a stranger may
/// make). Answers the body of a 200.
pub fn post_unsigned(address: &str, path: &str, body: Vec<u8>) -> Result<Vec<u8>> {
    let response = http()?
        .post(format!("{}{path}", base_address(address)))
        .timeout(SHORT)
        .body(body)
        .send()?;
    let status = response.status().as_u16();
    if status != 200 {
        return Err(Error::Status(status));
    }
    Ok(response.bytes()?.to_vec())
}

impl Client {
    /// A client for the laptop at `address`, as this device, with the key
    /// from pairing.
    pub fn new(address: &str, device: &str, key: Vec<u8>) -> Result<Self> {
        Ok(Self {
            http: http()?,
            base: base_address(address),
            device: device.to_string(),
            key,
        })
    }

    fn request(
        &self,
        method: reqwest::Method,
        path: &str,
        body: Vec<u8>,
    ) -> reqwest::blocking::RequestBuilder {
        let time = sign::now();
        let signature = sign::signature(&self.key, method.as_str(), path, time, &body);
        self.http
            .request(method, format!("{}{path}", self.base))
            .header(sign::DEVICE, &self.device)
            .header(sign::TIME, time.to_string())
            .header(sign::SIGNATURE, signature)
            .body(body)
    }

    /// A signed request with a body; answers the body of a 200.
    pub fn post(&self, path: &str, body: Vec<u8>) -> Result<Vec<u8>> {
        let response = self
            .request(reqwest::Method::POST, path, body)
            .timeout(SHORT)
            .send()?;
        let status = response.status().as_u16();
        if status != 200 {
            return Err(Error::Status(status));
        }
        Ok(response.bytes()?.to_vec())
    }

    /// Downloads a file into `part`, carrying on from whatever `part`
    /// already holds. `ask` is the request body naming the file; the
    /// laptop answers 409 when the file is no longer what the list said.
    /// `progress` hears the bytes written so far. Succeeds only once
    /// `part` holds exactly `size` bytes; the caller moves it into place.
    pub fn download(
        &self,
        ask: Vec<u8>,
        part: &Path,
        size: u64,
        mut progress: impl FnMut(u64),
    ) -> Result<()> {
        let mut have = std::fs::metadata(part).map_or(0, |meta| meta.len());
        if have > size {
            have = 0;
        }
        if have == size && size > 0 {
            return Ok(());
        }
        let mut response = self
            .request(reqwest::Method::POST, "/file", ask)
            .header("range", format!("bytes={have}-"))
            .timeout(LONG)
            .send()?;
        let status = response.status().as_u16();
        let mut file = match status {
            206 => std::fs::OpenOptions::new().append(true).open(part)?,
            200 => {
                have = 0;
                std::fs::File::create(part)?
            }
            409 => return Err(Error::Changed),
            other => return Err(Error::Status(other)),
        };
        let mut buffer = vec![0u8; 256 * 1024];
        loop {
            let read = response.read(&mut buffer).map_err(Error::Io)?;
            if read == 0 {
                break;
            }
            file.write_all(&buffer[..read])?;
            have += read as u64;
            progress(have);
            if have > size {
                break;
            }
        }
        file.sync_all()?;
        if have != size {
            if have > size {
                drop(file);
                std::fs::remove_file(part)?;
            }
            return Err(Error::Short);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::{serve, Body, Request, Response};
    use std::net::TcpListener;
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;

    #[test]
    fn addresses_get_the_default_port() {
        assert_eq!(base_address("192.168.1.5"), "http://192.168.1.5:52741");
        assert_eq!(base_address(" 10.0.2.2:8000/ "), "http://10.0.2.2:8000");
        assert_eq!(
            base_address("http://laptop.local"),
            "http://laptop.local:52741"
        );
    }

    /// A server that hands out one file to a signed request, and only the
    /// first `cut` bytes of it the first time.
    fn server(file: std::path::PathBuf, key: Vec<u8>) -> (String, Arc<AtomicBool>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        listener.set_nonblocking(true).unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let handler = move |request: Request| -> Response {
            if sign::check(&request, |_| Some(key.clone())).is_none() {
                return Response::status(401);
            }
            if request.body == b"changed" {
                return Response::status(409);
            }
            Response {
                status: 200,
                body: Body::File {
                    path: file.clone(),
                    from: request.range_start(),
                },
            }
        };
        let flag = stop.clone();
        std::thread::spawn(move || serve(listener, Arc::new(handler), flag));
        (address, stop)
    }

    #[test]
    fn downloads_carry_on_where_they_stopped() {
        let dir = std::env::temp_dir().join(format!("onsa-sync-client-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let song: Vec<u8> = (0..300_000u32).map(|i| (i % 251) as u8).collect();
        let source = dir.join("source.flac");
        std::fs::write(&source, &song).unwrap();
        let key = b"pairing key".to_vec();
        let (address, stop) = server(source, key.clone());

        // A download that stopped a third of the way.
        let part = dir.join("song.flac.part");
        std::fs::write(&part, &song[..100_000]).unwrap();
        let client = Client::new(&address, "phone", key).unwrap();
        let mut last = 0;
        client
            .download(b"song".to_vec(), &part, song.len() as u64, |n| last = n)
            .unwrap();
        assert_eq!(last, song.len() as u64);
        assert_eq!(std::fs::read(&part).unwrap(), song);

        // A file that changed on the laptop is not appended to.
        std::fs::write(&part, &song[..10]).unwrap();
        assert!(matches!(
            client.download(b"changed".to_vec(), &part, song.len() as u64, |_| {}),
            Err(Error::Changed)
        ));

        // A stranger's key is refused.
        let stranger = Client::new(&address, "phone", b"wrong".to_vec()).unwrap();
        assert!(matches!(
            stranger.post("/manifest", Vec::new()),
            Err(Error::Status(401))
        ));
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
