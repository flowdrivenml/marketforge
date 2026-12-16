use std::{sync::Arc, time::Duration};

use marketforge_sdk::{Transmission, websocket::WebSocket};
use marketforge_websocket::{Config, Connection, Error as TransportError, InputBoundary, Message};
use serde_json::json;
use tokio::time::{Instant, timeout_at};

use super::{ACK, Channel, Event, Session};
use crate::{Budget, Clock, Credentials, Error, Failure, Scope, Service, reserve, websocket_url};

enum Request {
    Ack,
    Ping,
    #[cfg(feature = "orders")]
    Order,
}

struct Active {
    // Login and subscription are mutually exclusive. A probe and an
    // operation may each overlap either acknowledgment window.
    ack: InputBoundary,
    ping: InputBoundary,
    #[cfg(feature = "orders")]
    operation: InputBoundary,
    socket: Connection,
    _lease: Arc<()>,
}

pub struct Client<'a> {
    #[cfg(feature = "orders")]
    order: Option<(u64, Instant, crate::orders::Prepared<'a>)>,
    #[cfg(feature = "orders")]
    report: Option<crate::orders::Report>,
    #[cfg(feature = "orders")]
    serial: u64,
    state: Session<'a>,
    active: Option<Active>,
    failed: Option<Transmission>,
    received: Message,
    #[cfg(test)]
    peer: Option<std::net::SocketAddr>,
    #[cfg(test)]
    hold_close: bool,
    #[cfg(test)]
    observed_close: bool,
    #[cfg(test)]
    hold_ping: bool,
    #[cfg(all(test, feature = "orders"))]
    hold_order: bool,
    #[cfg(all(test, feature = "orders"))]
    order_completion: Option<tokio::sync::oneshot::Receiver<()>>,
}

fn transport(e: TransportError) -> Error {
    match e {
        TransportError::Timeout(_) => Error::Timeout,
        TransportError::Backpressure => Error::Backpressure,
        TransportError::Closed => Error::Disconnected,
        _ => Error::Transport,
    }
}

impl<'a> Client<'a> {
    pub fn new(scope: Scope<'a>, service: Service) -> Result<Self, Error> {
        websocket_url(scope.environment, service)?;
        let mut state = Session::new(scope);
        state.service = service;
        Ok(Self {
            state,
            #[cfg(feature = "orders")]
            order: None,
            #[cfg(feature = "orders")]
            report: None,
            #[cfg(feature = "orders")]
            serial: 0,
            active: None,
            failed: None,
            received: Message::text(""),
            #[cfg(test)]
            peer: None,
            #[cfg(test)]
            hold_close: false,
            #[cfg(test)]
            observed_close: false,
            #[cfg(test)]
            hold_ping: false,
            #[cfg(all(test, feature = "orders"))]
            hold_order: false,
            #[cfg(all(test, feature = "orders"))]
            order_completion: None,
        })
    }

    pub fn disconnect(&mut self) {
        #[cfg(feature = "orders")]
        {
            self.order = None;
            self.report = None;
        }
        self.active = None;
        self.state.disconnect();
        self.received = Message::text("");
    }

    fn operation_expired(&self) -> bool {
        #[cfg(feature = "orders")]
        if let Some((_, until, _)) = &self.order {
            return Instant::now() >= *until;
        }
        false
    }

    pub fn ready(&self, generation: u64, channel: Channel) -> bool {
        self.active.is_some()
            && self.state.generation == generation
            && self.state.ready(channel)
            && !self.operation_expired()
    }

    pub fn failed_transmission(&self) -> Option<Transmission> {
        self.failed
    }

    /// Start a fresh generation and send the login. Wait for Authenticated
    /// via receive before subscribing. Reconnect is always explicit.
    pub async fn connect(
        &mut self,
        budget: &mut Budget,
        credentials: &Credentials<'_>,
        clock: &Clock,
    ) -> Result<u64, Failure> {
        self.failed = Some(Transmission::NotSent);
        if self.active.is_some() {
            self.check(self.state.generation)?;
            return Err(Error::Pending.into());
        }
        self.disconnect();
        let env = self.state.scope.environment;
        let endpoint = websocket_url(env, self.state.service)?;
        credentials.check(self.state.scope)?;
        clock.timestamp(env)?;
        #[cfg(test)]
        let endpoint = {
            let peer = self.peer.ok_or(Error::Unsupported)?;
            assert!(peer.ip().is_loopback());
            let path = endpoint.split_once(".com").unwrap().1;
            &format!("ws://{peer}{path}")
        };
        if Arc::strong_count(&budget.active) > 30 {
            return Err(Error::Quota.into());
        }
        reserve(&mut budget.connect, Duration::from_secs(1))?;
        let socket = Connection::connect(endpoint, Config::default())
            .await
            .map_err(transport)?;
        let signed_at = Instant::now();
        let ms = clock.timestamp(env)?;
        let login = self.login(credentials, ms)?;
        let generation = self.state.begin_login()?;
        self.state.deadline = Some(signed_at + ACK - Duration::from_millis(clock.uncertainty_ms()));
        let initial = socket.input_boundary();
        self.active = Some(Active {
            ack: initial,
            ping: initial,
            #[cfg(feature = "orders")]
            operation: initial,
            socket,
            _lease: budget.active.clone(),
        });
        self.send(Request::Ack, Message::text(login.to_string()))
            .await?;
        Ok(generation)
    }

    fn login(&self, credentials: &Credentials<'_>, ms: u64) -> Result<serde_json::Value, Error> {
        let login = if self.state.okx() {
            let time = (ms / 1000).to_string();
            let sign = credentials.sign(format!("{time}GET/users/self/verify").as_bytes())?;
            json!({"op":"login","args":[{"apiKey":credentials.key_id,"passphrase":credentials.passphrase,"timestamp":time,"sign":sign}]})
        } else {
            let expires = ms + 5_000;
            let sign = credentials.sign(format!("GET/realtime{expires}").as_bytes())?;
            json!({"op":"auth","args":[credentials.key_id,expires,sign]})
        };
        Ok(login)
    }

    /// One outstanding operation per physical owner. Timeout retires this socket.
    #[cfg(feature = "orders")]
    pub async fn order(
        &mut self,
        generation: u64,
        budget: &mut Budget,
        clock: &Clock,
        p: crate::orders::Prepared<'a>,
    ) -> Result<u64, Failure> {
        self.failed = Some(Transmission::NotSent);
        self.check(generation)?;
        if !p.is_socket()
            || p.scope() != self.state.scope
            || self.state.phase != super::Phase::Authenticated
            || match p.scope().environment {
                crate::Environment::BybitDemo => true,
                crate::Environment::BybitTestnet => self.state.service != Service::Trade,
                crate::Environment::OkxDemo => self.state.service != Service::Private,
            }
        {
            return Err(Error::Unsupported.into());
        }
        if self.order.is_some() {
            return Err(Error::Pending.into());
        }
        let n = self.serial.checked_add(1).ok_or(Error::Correlation)?;
        let id = format!("o{n}");
        let args: serde_json::Value =
            serde_json::from_slice(p.bytes()).map_err(|_| Error::InvalidRequest)?;
        let env = p.scope().environment;
        clock.timestamp(env)?;
        if let Some(ping) = self.heartbeat(generation)? {
            self.write(Request::Ping, Message::text(ping))
                .await
                .map_err(|e| e.cause)?;
        }
        let timestamp = clock.timestamp(env)?;
        let frame = if self.state.okx() {
            json!({"id":id,"op":p.endpoint(),"args":args})
        } else {
            json!({"reqId":id,"op":p.endpoint(),"header":{"X-BAPI-TIMESTAMP":timestamp.to_string(),"X-BAPI-RECV-WINDOW":"5000"},"args":[args]})
        };
        let message = Message::text(frame.to_string());
        clock.validate_rest(env, timestamp, 4000)?;
        budget.reserve_order(&p)?;
        self.serial = n;
        self.order = Some((n, Instant::now() + Duration::from_secs(4), p));
        self.send(Request::Order, message).await?;
        Ok(n)
    }

    pub async fn subscribe(&mut self, generation: u64, channel: Channel) -> Result<u64, Failure> {
        self.failed = Some(Transmission::NotSent);
        if let Some(ping) = self.heartbeat(generation)? {
            // A cancelled preflight can retire the socket, but the
            // subscription itself has not entered the transport.
            self.write(Request::Ping, Message::text(ping))
                .await
                .map_err(|e| e.cause)?;
        }
        let request = self.state.begin_subscription(generation, channel)?;
        let message = if self.state.okx() {
            json!({"op":"subscribe","args":[channel.args()],"id":request.to_string()})
        } else {
            json!({"op":"subscribe","args":[channel.name(false)],"req_id":request.to_string()})
        };
        self.send(Request::Ack, Message::text(message.to_string()))
            .await?;
        Ok(request)
    }

    fn check(&mut self, generation: u64) -> Result<(), Error> {
        if self.active.is_none() {
            return Err(Error::Disconnected);
        }
        if generation == self.state.generation && self.operation_expired() {
            self.disconnect();
            return Err(Error::Timeout);
        }
        if let Err(e) = self.state.check(generation) {
            if e != Error::Generation {
                self.disconnect();
            }
            return Err(e);
        }
        Ok(())
    }

    fn heartbeat(&mut self, generation: u64) -> Result<Option<&'static str>, Error> {
        self.check(generation)?;
        let result = self.state.heartbeat(generation);
        if matches!(result, Err(Error::Timeout | Error::Disconnected)) {
            self.disconnect();
        }
        result
    }

    async fn send(&mut self, request: Request, message: Message) -> Result<(), Failure> {
        self.failed = Some(Transmission::Uncertain);
        let result = self.write(request, message).await;
        self.failed = result.as_ref().err().map(|e| e.transmission);
        result
    }

    async fn write(&mut self, request: Request, message: Message) -> Result<(), Failure> {
        // Cancellation after polling permanently removes the socket. Unsent
        // queued bytes can never be flushed by a subsequent operation.
        let mut active = self.active.take().ok_or(Error::Disconnected)?;
        let deadline = self.state.deadline().ok_or(Error::Disconnected)?;
        #[cfg(feature = "orders")]
        let deadline = self
            .order
            .as_ref()
            .map_or(deadline, |(_, until, _)| deadline.min(*until));
        if Instant::now() >= deadline {
            return Err(Error::Timeout.into());
        }
        #[cfg(test)]
        let hold = self.hold_ping && message.to_text().ok() == Some("ping");
        #[cfg(all(test, feature = "orders"))]
        let hold = hold || self.hold_order && self.order.is_some();
        let boundary = active.socket.input_boundary();
        match request {
            Request::Ack => active.ack = boundary,
            Request::Ping => active.ping = boundary,
            #[cfg(feature = "orders")]
            Request::Order => active.operation = boundary,
        }
        match timeout_at(deadline, active.socket.send(message)).await {
            Ok(Ok(())) if Instant::now() < deadline => {
                // Model cancellation after peer visibility, before local completion.
                #[cfg(test)]
                if hold {
                    std::future::pending::<()>().await;
                }
                #[cfg(all(test, feature = "orders"))]
                if matches!(request, Request::Order)
                    && let Some(release) = self.order_completion.take()
                {
                    release.await.unwrap();
                }
                self.active = Some(active);
                Ok(())
            }
            Ok(Err(e)) => Err(Failure {
                cause: transport(e.source),
                transmission: e.outcome,
            }),
            _ => Err(Failure {
                cause: Error::Timeout,
                transmission: Transmission::Uncertain,
            }),
        }
    }

    /// Drive control and heartbeat traffic. A cancelled read retains deadlines
    /// and frame progress. Cancellation during heartbeat send retires the socket.
    pub async fn receive(&mut self, generation: u64) -> Result<Event<'_>, Error> {
        loop {
            if let Some(ping) = self.heartbeat(generation)? {
                self.send(Request::Ping, Message::text(ping))
                    .await
                    .map_err(|e| e.cause)?;
            }
            let deadline = self.state.deadline().ok_or(Error::Disconnected)?;
            #[cfg(feature = "orders")]
            let deadline = self
                .order
                .as_ref()
                .map_or(deadline, |(_, until, _)| deadline.min(*until));
            let active = self.active.as_mut().ok_or(Error::Disconnected)?;
            let read = active.socket.receive_observed(|control| {
                if control.is_close() {
                    self.state.disconnect();
                }
            });
            let message = match timeout_at(deadline, read).await {
                Err(_) => continue,
                Ok(Err(e)) => {
                    self.check(generation)?;
                    self.disconnect();
                    return Err(transport(e));
                }
                Ok(Ok(message)) => message,
            };
            // Hold completion at the cancellation boundary in the unit test.
            // B01's duplex tests exercise the blocked reply itself.
            #[cfg(test)]
            if message.is_close() && self.hold_close {
                self.observed_close = true;
                std::future::pending::<()>().await;
            }
            self.check(generation)?;
            match message {
                Message::Text(_) => {
                    let active = self.active.as_ref().ok_or(Error::Disconnected)?;
                    self.received = message;
                    let raw = self.received.to_text().map_err(|_| Error::Protocol)?;
                    #[cfg(feature = "orders")]
                    if let Some((n, _, p)) = &self.order {
                        let report = p.classify(raw.as_bytes(), Some(&format!("o{n}")));
                        if report.code.is_some() {
                            if active.socket.received_before(active.operation) {
                                self.active = None;
                                self.state.disconnect();
                                self.order = None;
                                self.report = None;
                                return Err(Error::Correlation);
                            }
                            let request = *n;
                            self.order = None;
                            return Ok(Event::Order {
                                request,
                                report: self.report.insert(report),
                            });
                        }
                    }
                    let event = self.state.accept_received(
                        generation,
                        raw,
                        active.socket.received_before(active.ack),
                        active.socket.received_before(active.ping),
                    );
                    if event.is_err() {
                        #[cfg(feature = "orders")]
                        {
                            self.order = None;
                            self.report = None;
                        }
                        self.active = None;
                    }
                    return event;
                }
                Message::Ping(_) | Message::Pong(_) => continue,
                Message::Close(_) => {
                    self.disconnect();
                    return Err(Error::Disconnected);
                }
                _ => {
                    self.disconnect();
                    return Err(Error::Protocol);
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
