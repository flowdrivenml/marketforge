use marketforge_sdk::websocket::WebSocket;

async fn exchange<W: WebSocket>(socket: &mut W, payload: W::Outbound<'_>) {
    let receive = socket.receive();
    drop(receive);
    let _ = socket.send(payload).await;
}

fn main() {}
