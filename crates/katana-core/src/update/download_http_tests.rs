use super::UpdateDownloadOps;

const REQUEST_BUFFER_SIZE: usize = 1024;

#[test]
fn test_download_update() {
    let proxy_env = crate::update::proxy_env_test::ProxyEnvGuard::capture();
    proxy_env.clear_proxy_env();
    let (url, server) = start_mock_update_server();
    let temp_dir = tempfile::tempdir().unwrap();
    let dest = temp_dir.path().join("update.zip");
    UpdateDownloadOps::download_update(&url, &dest, |_| {}).unwrap();
    server.join().expect("HTTP worker").expect("HTTP response");
    assert!(dest.exists());
    assert_eq!(std::fs::read(&dest).unwrap(), b"mock zip payload");
}

fn start_mock_update_server() -> (String, std::thread::JoinHandle<std::io::Result<()>>) {
    use std::io::Write;
    use std::net::TcpListener;
    use std::thread;

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!(
        "http://127.0.0.1:{}/update.zip",
        listener.local_addr().unwrap().port()
    );
    let server = thread::spawn(move || {
        use std::io::Read;
        let (mut stream, _) = listener.accept()?;
        let mut buf = [0; REQUEST_BUFFER_SIZE];
        let _request_size = stream.read(&mut buf)?;
        let body = b"mock zip payload";
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        stream.write_all(response.as_bytes())?;
        stream.write_all(body)
    });
    (url, server)
}
