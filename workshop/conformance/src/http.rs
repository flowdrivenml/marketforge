use ::http::{Request, Response};
use marketforge_sdk::http::HttpTransport;
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};
pub fn get(uri: &str) -> Request<Vec<u8>> {
    Request::get(uri).body(Vec::new()).unwrap()
}
pub async fn peer() -> (TcpListener, String) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let uri = format!(
        "http://{}/a/../b%2Fc?x=2&x=%31",
        listener.local_addr().unwrap()
    );
    (listener, uri)
}

pub async fn head(stream: &mut (impl AsyncRead + Unpin)) -> String {
    let mut bytes = vec![];
    while !bytes.ends_with(b"\r\n\r\n") {
        assert!(bytes.len() < 4096);
        bytes.push(stream.read_u8().await.unwrap());
    }
    String::from_utf8(bytes).unwrap()
}

/// Shared case for implementations exposing the same HTTP request/response types.
pub async fn round_trip<T>(client: &mut T)
where
    T: HttpTransport<Request = Request<Vec<u8>>, Response = Response<Vec<u8>>>,
    T::Error: std::fmt::Debug,
{
    let (listener, uri) = peer().await;
    let server = async {
        let (mut stream, _) = listener.accept().await.unwrap();
        let request = head(&mut stream).await;
        assert!(request.starts_with("POST /a/../b%2Fc?x=2&x=%31 HTTP/1.1\r\n"));
        assert!(request.contains("x-client: Value\r\n"));
        assert!(request.contains(&format!("host: {}\r\n", listener.local_addr().unwrap())));
        assert!(!request.contains("accept-encoding"));
        let mut bytes = [0; 3];
        stream.read_exact(&mut bytes).await.unwrap();
        assert_eq!(bytes, [0, 0xff, 1]);
        stream.write_all(b"HTTP/1.1 307 Temporary Redirect\r\nLocation: /wrong\r\nContent-Encoding: gzip\r\nContent-Length: 3\r\nX-A: 1\r\nX-A: 2\r\n\r\n\x1f\x8b\x00").await.unwrap();
        assert!(
            head(&mut stream)
                .await
                .starts_with("GET /a/../b%2Fc?x=2&x=%31 HTTP/1.1")
        );
        stream.write_all(b"HTTP/1.1 503 Busy\r\nTransfer-Encoding: chunked\r\n\r\n2\r\nno\r\n1\r\n!\r\n0\r\n\r\n").await.unwrap();
    };
    let requests = async {
        let req = Request::post(&uri)
            .header("x-client", "Value")
            .body(vec![0, 255, 1])
            .unwrap();
        let first = client.execute(req).await.unwrap();
        assert_eq!(first.status(), 307);
        assert_eq!(first.headers()["content-encoding"], "gzip");
        assert_eq!(first.headers()["location"], "/wrong");
        assert_eq!(first.headers().get_all("x-a").iter().count(), 2);
        assert_eq!(first.body(), &[0x1f, 0x8b, 0x00]);
        let second = client.execute(get(&uri)).await.unwrap();
        assert_eq!(second.status(), 503);
        assert_eq!(second.body(), b"no!");
        assert_eq!(client.failed_transmission(), None);
    };
    tokio::join!(server, requests);
}
