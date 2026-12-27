use crate::request::HttpServerFixture;
use anyhow::{Context, Result, bail, ensure};
use std::io::{Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

pub struct FixtureHttpServer {
    base_url: String,
    address: SocketAddr,
    requests: Arc<Mutex<Vec<String>>>,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<std::io::Result<()>>>,
}

impl FixtureHttpServer {
    pub fn start(root: &Path, config: &HttpServerFixture) -> Result<Self> {
        validate_config(config)?;
        let root = canonical_root(root)?;
        let (listener, address) = bind_listener()?;
        let (requests, recorded) = request_log();
        let (stop, worker_stop) = stop_flags();
        let worker = spawn_worker(listener, root, config, recorded, worker_stop);
        Ok(Self {
            base_url: format!("http://{address}"),
            address,
            requests,
            stop,
            worker: Some(worker),
        })
    }

    pub fn url(&self, path: &str) -> Result<String> {
        ensure!(
            path.starts_with('/'),
            "fixture URL path must start with '/': {path}"
        );
        Ok(format!("{}{path}", self.base_url))
    }

    pub fn assert_requested(&self, expected: &[String]) -> Result<()> {
        let actual = self.requested_paths()?;
        let missing = missing_requests(expected, &actual);
        if !missing.is_empty() {
            bail!("fixture HTTP requests are missing {missing:?}; received {actual:?}");
        }
        println!("  fixture HTTP requests matched: {expected:?}");
        Ok(())
    }

    pub fn requested_paths(&self) -> Result<Vec<String>> {
        Ok(self
            .requests
            .lock()
            .map_err(|_| anyhow::anyhow!("fixture HTTP request log lock was poisoned"))?
            .clone())
    }
}

fn validate_config(config: &HttpServerFixture) -> Result<()> {
    ensure!(
        config.mount_prefix.starts_with('/') && config.mount_prefix.ends_with('/'),
        "fixture HTTP mount_prefix must start and end with '/': {}",
        config.mount_prefix
    );
    Ok(())
}

fn canonical_root(root: &Path) -> Result<PathBuf> {
    root.canonicalize()
        .with_context(|| format!("fixture HTTP root is unavailable: {}", root.display()))
}

fn bind_listener() -> Result<(TcpListener, SocketAddr)> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    listener.set_nonblocking(true)?;
    let address = listener.local_addr()?;
    Ok((listener, address))
}

fn request_log() -> (Arc<Mutex<Vec<String>>>, Arc<Mutex<Vec<String>>>) {
    let requests = Arc::new(Mutex::new(Vec::new()));
    (Arc::clone(&requests), requests)
}

fn stop_flags() -> (Arc<AtomicBool>, Arc<AtomicBool>) {
    let stop = Arc::new(AtomicBool::new(false));
    (Arc::clone(&stop), stop)
}

fn spawn_worker(
    listener: TcpListener,
    root: PathBuf,
    config: &HttpServerFixture,
    recorded: Arc<Mutex<Vec<String>>>,
    worker_stop: Arc<AtomicBool>,
) -> JoinHandle<std::io::Result<()>> {
    let mount_prefix = config.mount_prefix.clone();
    let redirects = config.redirects.clone();
    let declared_lengths = config.declared_lengths.clone();
    std::thread::spawn(move || {
        serve(
            listener,
            &root,
            &mount_prefix,
            &redirects,
            &declared_lengths,
            &recorded,
            &worker_stop,
        )
    })
}

fn missing_requests(expected: &[String], actual: &[String]) -> Vec<String> {
    expected
        .iter()
        .filter(|path| !actual.contains(path))
        .cloned()
        .collect()
}

impl Drop for FixtureHttpServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        let _ = TcpStream::connect(self.address);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn serve(
    listener: TcpListener,
    root: &Path,
    mount_prefix: &str,
    redirects: &std::collections::HashMap<String, String>,
    declared_lengths: &std::collections::HashMap<String, usize>,
    requests: &Mutex<Vec<String>>,
    stop: &AtomicBool,
) -> std::io::Result<()> {
    while !stop.load(Ordering::Acquire) {
        match listener.accept() {
            Ok((mut stream, _)) => {
                if stop.load(Ordering::Acquire) {
                    break;
                }
                stream.set_nonblocking(false)?;
                handle_connection(
                    &mut stream,
                    root,
                    mount_prefix,
                    redirects,
                    declared_lengths,
                    requests,
                )?;
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(2));
            }
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

fn handle_connection(
    stream: &mut TcpStream,
    root: &Path,
    mount_prefix: &str,
    redirects: &std::collections::HashMap<String, String>,
    declared_lengths: &std::collections::HashMap<String, usize>,
    requests: &Mutex<Vec<String>>,
) -> std::io::Result<()> {
    match serve_request(
        stream,
        root,
        mount_prefix,
        redirects,
        declared_lengths,
        requests,
    ) {
        Ok(()) => Ok(()),
        Err(error) if is_recoverable(&error) => Ok(()),
        Err(error) => Err(error),
    }
}
fn is_recoverable(error: &std::io::Error) -> bool {
    matches!(
        error.kind(),
        std::io::ErrorKind::UnexpectedEof
            | std::io::ErrorKind::InvalidData
            | std::io::ErrorKind::TimedOut
            | std::io::ErrorKind::WouldBlock
            | std::io::ErrorKind::ConnectionReset
            | std::io::ErrorKind::BrokenPipe
    )
}
