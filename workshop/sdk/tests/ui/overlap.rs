use marketforge_sdk::websocket::WebSocket;

async fn exchange<W: WebSocket>(socket: &mut W, payload: W::Outbound<'_>) {
    let receive = socket.receive();
    let _ = socket.send(payload).await;
    drop(receive);
}

fn main() {}
